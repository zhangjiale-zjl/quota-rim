use crate::constants::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Gpt,
    Agy,
    Deepseek,
    OpenaiApi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    Subscription,
    ApiCredit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BalanceMode {
    PrepaidWallet,
    SpendVsBudget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HealthStatus {
    Healthy,
    Caution,
    Critical,
    AuthRequired,
    Error,
    Pending,
}

impl Source {
    pub const ALL: &[Self] = &[Self::Gpt, Self::Agy, Self::Deepseek, Self::OpenaiApi];
    pub fn descriptor(self) -> (&'static str, &'static str, ProviderKind) {
        use ProviderKind::*;
        match self {
            Self::Gpt => ("gpt", "GPT / Codex", Subscription),
            Self::Agy => ("agy", "Antigravity", Subscription),
            Self::OpenaiApi => (OPENAI_KEY, "OpenAI API", ApiCredit),
            Self::Deepseek => (DEEPSEEK_KEY, "DeepSeek API", ApiCredit),
        }
    }

    pub fn name(self) -> &'static str {
        self.descriptor().1
    }

    pub fn kind(self) -> ProviderKind {
        self.descriptor().2
    }

    pub fn is_api(self) -> bool {
        self.kind() == ProviderKind::ApiCredit
    }
}

impl HealthStatus {
    pub fn from_remaining(n: f64) -> Self {
        match n {
            _ if n <= CRITICAL => Self::Critical,
            _ if n <= CAUTION => Self::Caution,
            _ => Self::Healthy,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeWindowQuota {
    pub label: String,
    pub window_seconds: u64,
    pub used_percent: f64,
    pub remaining_percent: f64,
    pub reset_at: Option<i64>,
    pub limit_reached: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ModelBucketQuota {
    pub name: String,
    pub primary_window: Option<TimeWindowQuota>,
    pub secondary_window: Option<TimeWindowQuota>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiBalanceQuota {
    pub currency: String,
    pub mode: BalanceMode,
    pub primary_amount: f64,
    pub budget_limit: Option<f64>,
    pub budget_remaining: Option<f64>,
    pub used_percent: Option<f64>,
    pub today_delta: Option<f64>,
    pub breakdowns: Vec<(String, f64)>,
    pub is_available: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSnapshot {
    pub id: Source,
    pub display_name: String,
    pub kind: ProviderKind,
    pub plan_badge: Option<String>,
    pub status: HealthStatus,
    pub primary_window: Option<TimeWindowQuota>,
    pub secondary_window: Option<TimeWindowQuota>,
    pub model_buckets: Vec<ModelBucketQuota>,
    pub api_balance: Option<ApiBalanceQuota>,
    pub credits: Option<f64>,
    pub fetched_at: i64,
    pub error_hint: Option<String>,
    pub error_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub providers: Vec<ProviderSnapshot>,
    pub updated_at: Option<i64>,
}

impl TimeWindowQuota {
    pub fn new(window_seconds: u64, percent: f64, reset_at: Option<i64>, blocked: bool) -> Self {
        let used_percent = percent.clamp(0., FULL);
        let label = match window_seconds {
            DAY => "日配额",
            WEEK => "7d 周限",
            _ => "5h 窗口",
        };
        Self {
            label: label.into(),
            window_seconds,
            used_percent,
            reset_at,
            remaining_percent: FULL - used_percent,
            limit_reached: blocked || used_percent == FULL,
        }
    }

    pub fn available(&self) -> f64 {
        if self.limit_reached {
            0.
        } else {
            self.remaining_percent
        }
    }
}

impl ModelBucketQuota {
    pub fn remaining(&self) -> f64 {
        [&self.primary_window, &self.secondary_window]
            .into_iter()
            .flatten()
            .map(TimeWindowQuota::available)
            .reduce(f64::min)
            .unwrap_or(FULL)
    }
}

impl ProviderSnapshot {
    pub fn new(id: Source, status: HealthStatus) -> Self {
        let (_, display, kind) = id.descriptor();
        Self {
            id,
            status,
            kind,
            display_name: display.into(),
            fetched_at: chrono::Utc::now().timestamp(),
            primary_window: None,
            secondary_window: None,
            model_buckets: vec![],
            plan_badge: None,
            credits: None,
            api_balance: None,
            error_hint: None,
            error_code: None,
        }
    }

    pub fn short_window(&self) -> Option<&TimeWindowQuota> {
        self.model_buckets
            .iter()
            .filter_map(|pool| pool.primary_window.as_ref())
            .chain(self.primary_window.as_ref())
            .filter(|track| track.window_seconds == FIVE_HOURS)
            .min_by(|a, b| a.available().total_cmp(&b.available()))
    }

    pub fn urgency(&self) -> (u8, u8) {
        const CRITICAL_RANK: u8 = 4;
        const CAUTION_RANK: u8 = 3;
        const ERROR_RANK: u8 = 2;
        let rank = match self.status {
            HealthStatus::Critical => CRITICAL_RANK,
            HealthStatus::Caution => CAUTION_RANK,
            HealthStatus::AuthRequired | HealthStatus::Error => ERROR_RANK,
            HealthStatus::Healthy => 1,
            HealthStatus::Pending => 0,
        };
        let usage = self
            .secondary_window
            .as_ref()
            .filter(|w| w.limit_reached)
            .or(self.primary_window.as_ref())
            .or(self.secondary_window.as_ref())
            .map(|w| FULL - w.available())
            .or_else(|| self.api_balance.as_ref()?.used_percent)
            .unwrap_or_default();
        (rank, usage.clamp(0., FULL) as u8)
    }
}
