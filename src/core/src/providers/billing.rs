use super::{wire::*, *};
use crate::{
    config::{ApiAuthPreference, CredentialSource},
    vault::env_value,
};
use chrono::{Datelike, NaiveTime, Utc};
use std::collections::HashSet;
const ADMIN: ProviderError = ProviderError::auth(
    "openai_auth",
    "请提供具有 Billing/Usage 读取权限的 Organization Admin API Key",
);
const WALLET: ProviderError = ProviderError::auth("deepseek_auth", "请配置 DeepSeek API Key");
const WALLET_ENV: ProviderError = ProviderError::auth(
    "deepseek_env_missing",
    "请在 Windows 环境变量中设置 DeepSeek API 密钥，核对变量名后刷新",
);
const ADMIN_ENV: ProviderError = ProviderError::auth(
    "openai_env_missing",
    "请在 Windows 环境变量中设置 OpenAI 组织管理员密钥，核对变量名后刷新",
);
const PAGE_LIMIT: usize = 31;
const CURSOR_LIMIT: usize = 4096;

pub struct OpenAi {
    pub client: Client,
    pub vault: Arc<dyn SecretVault>,
    pub auth: ApiAuthPreference,
    pub env: Arc<dyn EnvReader>,
    pub endpoint: String,
    pub budget: Option<f64>,
}

pub struct DeepSeek {
    pub client: Client,
    pub vault: Arc<dyn SecretVault>,
    pub auth: ApiAuthPreference,
    pub env: Arc<dyn EnvReader>,
    pub endpoint: String,
    pub warning: f64,
    pub critical: f64,
}

async fn key(
    auth: ApiAuthPreference,
    env: Arc<dyn EnvReader>,
    vault: Arc<dyn SecretVault>,
    id: &'static str,
    missing: ProviderError,
    env_missing: ProviderError,
) -> Data<String> {
    tokio::task::spawn_blocking(move || match auth.source {
        CredentialSource::Env => env_value(env.as_ref(), &auth).ok_or(env_missing),
        CredentialSource::Vault => vault
            .read(id)
            .map_err(ProviderError::failure)?
            .filter(|v| !v.is_empty())
            .ok_or(missing),
    })
    .await
    .map_err(|_| ProviderError::failure("无法读取 API 凭据"))?
}

fn balance(id: Source, plan: &str, status: HealthStatus, data: ApiBalanceQuota) -> Fetch {
    let mut row = ProviderSnapshot::new(id, status);
    row.plan_badge = Some(plan.into());
    row.api_balance = Some(data);
    Ok(row)
}

#[async_trait]
impl QuotaProvider for DeepSeek {
    fn source(&self) -> Source {
        Source::Deepseek
    }

    async fn fetch(&self) -> Fetch {
        let token = key(
            self.auth.clone(),
            self.env.clone(),
            self.vault.clone(),
            DEEPSEEK_KEY,
            WALLET,
            WALLET_ENV,
        )
        .await?;
        let data = json(self.client.get(&self.endpoint).bearer_auth(token), WALLET).await?;
        let is_available = data["is_available"].as_bool().ok_or(INVALID)?;
        let wallets = data["balance_infos"].as_array().ok_or(INVALID)?;
        let (wallet, currency, amount) = wallets
            .iter()
            .filter_map(|v| {
                let unit = field(v, &["currency"]).filter(|s| matches!(*s, "USD" | "CNY"))?;
                Some((v, unit, number(&v["total_balance"])?))
            })
            .min_by_key(|(_, _, amount)| *amount <= 0.)
            .ok_or(INVALID)?;
        let status = match amount {
            _ if !is_available || amount <= self.critical => HealthStatus::Critical,
            _ if amount <= self.warning => HealthStatus::Caution,
            _ => HealthStatus::Healthy,
        };
        let mut breakdowns = vec![];
        for (k, title) in [("topped_up_balance", "充值"), ("granted_balance", "赠送")] {
            if let Some(value) = number(&wallet[k]) {
                breakdowns.push((title.into(), value))
            }
        }
        balance(
            self.source(),
            "Prepaid",
            status,
            ApiBalanceQuota {
                mode: BalanceMode::PrepaidWallet,
                currency: currency.into(),
                is_available,
                primary_amount: amount,
                breakdowns,
                today_delta: None,
                used_percent: None,
                budget_limit: None,
                budget_remaining: None,
            },
        )
    }
}

#[derive(Default)]
struct Bill {
    month: f64,
    today: f64,
}

impl Bill {
    fn append(&mut self, page: &serde_json::Value, first: i64, today: i64) -> Data<()> {
        for day in page["data"].as_array().ok_or(INVALID)? {
            let timestamp = day["start_time"].as_i64().ok_or(INVALID)?;
            if !(first..=today).contains(&timestamp) {
                continue;
            }
            for item in day["results"].as_array().ok_or(INVALID)? {
                let amount = &item["amount"];
                if field(amount, &["currency"]).is_some_and(|s| !s.eq_ignore_ascii_case("usd")) {
                    return Err(INVALID);
                }
                let cost = number(&amount["value"]).ok_or(INVALID)?;
                self.month += cost;
                if timestamp == today {
                    self.today += cost
                }
            }
        }
        if !self.month.is_finite() || !self.today.is_finite() {
            return Err(INVALID);
        }
        Ok(())
    }

    fn snapshot(self, budget: Option<f64>) -> Fetch {
        let used = budget.map(|n| self.month / n * FULL);
        let left = budget.map(|n| (n - self.month).max(0.));
        if used.into_iter().chain(left).any(|v| !v.is_finite()) {
            return Err(INVALID);
        }
        let status = HealthStatus::from_remaining(FULL - used.unwrap_or_default());
        balance(
            Source::OpenaiApi,
            "Admin Costs",
            status,
            ApiBalanceQuota {
                mode: BalanceMode::SpendVsBudget,
                currency: "USD".into(),
                primary_amount: self.month,
                budget_limit: budget,
                budget_remaining: left,
                used_percent: used,
                today_delta: Some(self.today),
                breakdowns: vec![],
                is_available: true,
            },
        )
    }
}

#[async_trait]
impl QuotaProvider for OpenAi {
    fn source(&self) -> Source {
        Source::OpenaiApi
    }

    async fn fetch(&self) -> Fetch {
        let token = key(
            self.auth.clone(),
            self.env.clone(),
            self.vault.clone(),
            OPENAI_KEY,
            ADMIN,
            ADMIN_ENV,
        )
        .await?;
        let day = Utc::now().date_naive();
        let today = day.and_time(NaiveTime::MIN).and_utc().timestamp();
        let first = day
            .with_day(1)
            .ok_or(INVALID)?
            .and_time(NaiveTime::MIN)
            .and_utc()
            .timestamp();
        let mut cursors = HashSet::new();
        let mut cursor: Option<String> = None;
        let mut bill = Bill::default();
        for _ in 0..PAGE_LIMIT {
            let mut query = self.client.get(&self.endpoint).bearer_auth(&token).query(&[
                ("start_time", first.to_string()),
                ("bucket_width", "1d".into()),
            ]);
            if let Some(page) = cursor.take() {
                query = query.query(&[("page", page)])
            }
            let data = json(query, ADMIN).await?;
            bill.append(&data, first, today)?;
            if data["has_more"] != true {
                return bill.snapshot(self.budget);
            }
            let next = field(&data, &["next_page"])
                .filter(|k| k.len() <= CURSOR_LIMIT)
                .ok_or(INVALID)?;
            if !cursors.insert(next.to_owned()) {
                return Err(INVALID);
            }
            cursor = Some(next.to_owned());
        }
        Err(INVALID)
    }
}
