use super::{wire::*, *};
use serde_json::Value;
use std::path::PathBuf;

const CODEX: ProviderError = ProviderError::auth("gpt_auth", "请在服务设置中连接 ChatGPT 账号");
pub struct Gpt {
    pub endpoint: String,
    pub path: Option<PathBuf>,
    pub client: Client,
}

pub(super) async fn codex_file(path: &Option<PathBuf>) -> Data<Value> {
    let auth = local(path, ".codex/auth.json", CODEX).await?;
    for key in ["access_token", "account_id"] {
        codex_token(&auth, key)?;
    }
    Ok(auth)
}

fn codex_token<'a>(auth: &'a Value, key: &str) -> Data<&'a str> {
    field(&auth["tokens"], &[key])
        .or_else(|| field(auth, &[key]))
        .ok_or(CODEX)
}

#[async_trait]
impl QuotaProvider for Gpt {
    fn source(&self) -> Source {
        Source::Gpt
    }

    async fn fetch(&self) -> Fetch {
        let auth = codex_file(&self.path).await?;
        let query = self
            .client
            .get(&self.endpoint)
            .bearer_auth(codex_token(&auth, "access_token")?)
            .header("ChatGPT-Account-Id", codex_token(&auth, "account_id")?);
        let data = json(query, CODEX).await?;
        let rate = &data["rate_limit"];
        let mut pool = ModelBucketQuota {
            name: "GPT".into(),
            ..Default::default()
        };
        for (key, fallback) in [("primary_window", FIVE_HOURS), ("secondary_window", WEEK)] {
            let item = &rate[key];
            let span = item["limit_window_seconds"].as_u64().unwrap_or(fallback);
            let Some(q) = track(item, span) else { continue };
            if span == WEEK {
                pool.secondary_window = Some(q)
            } else {
                pool.primary_window = Some(q)
            }
        }
        let tight = [&mut pool.primary_window, &mut pool.secondary_window]
            .into_iter()
            .flatten()
            .min_by(|a, b| a.available().total_cmp(&b.available()))
            .ok_or(INVALID)?;
        tight.limit_reached |= rate["limit_reached"] == true || data["limit_reached"] == true;
        let plan = field(&data, &["plan_type"]).map(|s| {
            let mut chars = s.chars();
            let prefix = chars
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default();
            prefix + chars.as_str()
        });
        let mut row = subscription(self.source(), plan.as_deref(), vec![pool])?;
        row.credits = number(&data["credits"]["balance"]);
        Ok(row)
    }
}
