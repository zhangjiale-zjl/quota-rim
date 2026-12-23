mod accounts;
mod billing;
mod cli;
mod codex;
#[cfg(windows)]
mod job;
mod process;
mod wire;

use crate::{
    config::Config,
    constants::*,
    model::*,
    vault::{EnvReader, SecretVault},
};
pub use accounts::Gpt;
use async_trait::async_trait;
pub use billing::{DeepSeek, OpenAi};
pub use cli::Agy;
pub use codex::Codex;
use reqwest::Client;
use std::sync::Arc;

pub type Fetch = Result<ProviderSnapshot, ProviderError>;
type Data<T> = Result<T, ProviderError>;
#[derive(Clone, Copy, Debug)]
pub struct ProviderError {
    pub status: HealthStatus,
    pub code: &'static str,
    pub hint: &'static str,
}

impl ProviderError {
    const fn auth(code: &'static str, hint: &'static str) -> Self {
        Self {
            status: HealthStatus::AuthRequired,
            code,
            hint,
        }
    }

    const fn error(code: &'static str, hint: &'static str) -> Self {
        Self {
            status: HealthStatus::Error,
            code,
            hint,
        }
    }

    pub const fn failure(hint: &'static str) -> Self {
        Self::error("provider_error", hint)
    }
    pub(crate) fn snapshot(self, id: Source) -> ProviderSnapshot {
        let mut row = ProviderSnapshot::new(id, self.status);
        row.error_hint = Some(self.hint.into());
        row.error_code = Some(self.code.into());
        row
    }
}

pub const TIMEOUT: ProviderError = ProviderError::error("timeout", "数据源请求超时");
const INVALID: ProviderError = ProviderError::error("invalid_response", "响应格式或大小无效");
const UNREACHABLE: ProviderError =
    ProviderError::error("network_error", "连接失败，请检查网络或代理");
#[async_trait]
pub trait QuotaProvider: Send + Sync {
    fn source(&self) -> Source;
    async fn fetch(&self) -> Fetch;
}

pub struct Endpoints<'a> {
    pub codex: Option<Codex>,
    pub deepseek: &'a str,
    pub openai: &'a str,
    pub gpt: &'a str,
}

pub fn enabled(
    c: &Config,
    http: Client,
    vault: Arc<dyn SecretVault>,
    env: Arc<dyn EnvReader>,
) -> Vec<Arc<dyn QuotaProvider>> {
    enabled_at(
        c,
        http,
        vault,
        env,
        Endpoints {
            codex: c.codex_path.is_none().then(|| Codex::new(c.codex_account)),
            deepseek: "https://api.deepseek.com/user/balance",
            openai: "https://api.openai.com/v1/organization/costs",
            gpt: "https://chatgpt.com/backend-api/wham/usage",
        },
    )
}

pub fn enabled_at(
    c: &Config,
    http: Client,
    vault: Arc<dyn SecretVault>,
    env: Arc<dyn EnvReader>,
    endpoints: Endpoints<'_>,
) -> Vec<Arc<dyn QuotaProvider>> {
    let mut list: Vec<Arc<dyn QuotaProvider>> = Vec::new();
    for id in c.ordered_enabled() {
        let client = http.clone();
        let vault = vault.clone();
        match id {
            Source::Deepseek => list.push(Arc::new(DeepSeek {
                client,
                vault,
                auth: c.api_auth_for(id),
                env: env.clone(),
                warning: c.deepseek_warning,
                critical: c.deepseek_critical,
                endpoint: endpoints.deepseek.into(),
            })),
            Source::OpenaiApi => list.push(Arc::new(OpenAi {
                client,
                vault,
                auth: c.api_auth_for(id),
                env: env.clone(),
                budget: c.openai_monthly_budget_usd,
                endpoint: endpoints.openai.into(),
            })),
            Source::Agy => list.push(Arc::new(Agy {
                path: c.agy_path.clone(),
            })),
            Source::Gpt => {
                let file = Gpt {
                    client,
                    path: c.codex_path.clone(),
                    endpoint: endpoints.gpt.into(),
                };
                if let Some(app) = endpoints.codex.clone() {
                    list.push(Arc::new(codex::Subscription { app, file }));
                } else {
                    list.push(Arc::new(file));
                }
            }
        }
    }
    list
}

fn subscription(id: Source, plan: Option<&str>, mut pools: Vec<ModelBucketQuota>) -> Fetch {
    if plan.is_some_and(|s| s.len() > MAX_LABEL_BYTES)
        || pools.len() > MAX_BUCKETS
        || pools.iter().any(|b| b.name.len() > MAX_LABEL_BYTES)
    {
        return Err(INVALID);
    }
    let worst = pools
        .iter()
        .min_by(|x, y| x.remaining().total_cmp(&y.remaining()))
        .ok_or(INVALID)?;
    let mut row = ProviderSnapshot::new(id, HealthStatus::from_remaining(worst.remaining()));
    row.plan_badge = plan.map(String::from);
    row.primary_window = worst.primary_window.clone();
    row.secondary_window = worst.secondary_window.clone();
    if id == Source::Gpt {
        pools.clear()
    }
    row.model_buckets = pools;
    Ok(row)
}
