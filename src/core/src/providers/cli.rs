use super::{wire::*, *};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf, process::Stdio};
use tokio::{io::AsyncReadExt, process::Command, sync::Mutex};
const MISSING: ProviderError =
    ProviderError::auth("agy_missing", "请指定 Antigravity CLI 的绝对路径");
const LOGIN: ProviderError = ProviderError::auth("agy_auth", "请在服务设置中登录 Antigravity");
static SLOT: Mutex<()> = Mutex::const_new(());

#[derive(Clone)]
pub struct Agy {
    pub path: Option<PathBuf>,
}

impl Agy {
    pub fn locate(&self) -> Option<PathBuf> {
        process::executable(
            self.path.clone(),
            &["agy.exe", "agy.cmd", "agy"],
            r"agy\bin",
        )
    }

    async fn run(self, args: &'static [&'static str]) -> Data<Vec<u8>> {
        let _slot = SLOT.lock().await;
        let mut tool = tokio::task::spawn_blocking(move || {
            let mut cmd = Command::new(self.locate().ok_or(MISSING)?);
            cmd.args(args)
                .env_remove("GEMINI_API_KEY")
                .env_remove("GOOGLE_API_KEY")
                .stdin(Stdio::null())
                .stdout(Stdio::piped());
            process::Tool::start(cmd, MISSING)
        })
        .await
        .map_err(|_| MISSING)??;
        let child = &mut tool.child;
        let mut stdout = child
            .stdout
            .take()
            .ok_or(INVALID)?
            .take(MAX_RESPONSE_BYTES as u64 + 1);
        let mut output = vec![];
        if stdout.read_to_end(&mut output).await.map_err(|_| INVALID)? > MAX_RESPONSE_BYTES {
            return Err(INVALID);
        }
        match child.wait().await {
            Ok(status) if status.success() => Ok(output),
            _ => Err(LOGIN),
        }
    }

    pub async fn connect(&self, login: bool) -> std::result::Result<(), ProviderError> {
        let args: &[&str] = if login {
            &["login"]
        } else {
            &["login", "--status"]
        };
        self.clone().run(args).await?;
        if login {
            self.clone().run(&["login", "--status"]).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl QuotaProvider for Agy {
    fn source(&self) -> Source {
        Source::Agy
    }

    async fn fetch(&self) -> Fetch {
        let bytes = tokio::time::timeout(PROVIDER_TIMEOUT, self.clone().run(&["usage", "--json"]))
            .await
            .map_err(|_| TIMEOUT)??;
        let root: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
        let usage = root.pointer("/command/data").unwrap_or(&root);
        let mut pools = BTreeMap::new();
        visit(&mut pools, usage, self.source().name(), FIVE_HOURS)?;
        let plans = ["plan", "plan_type", "tier", "subscription_tier"];
        subscription(
            self.source(),
            field(usage, &plans).or_else(|| field(&root, &plans)),
            pools.into_values().collect(),
        )
    }
}

fn duration(key: &str) -> Option<u64> {
    let key = key.to_ascii_lowercase().replace(['_', '-', ' '], "");
    match key.as_str() {
        "7d" | "7days" | "weekly" | "weeklywindow" | "weeklylimit" | "weeklyquota" | "week"
        | "secondary" | "secondarywindow" | "sevenday" => Some(WEEK),
        "5h" | "5hours" | "fivehour" | "fivehours" | "fivehourwindow" | "5hwindow" | "window5h"
        | "primary" | "primarywindow" | "rolling" => Some(FIVE_HOURS),
        _ => None,
    }
}

fn visit(
    pools: &mut BTreeMap<String, ModelBucketQuota>,
    node: &Value,
    parent: &str,
    period: u64,
) -> Data<()> {
    if let Some(array) = node.as_array() {
        for item in array {
            visit(pools, item, parent, period)?
        }
        return Ok(());
    }
    let Some(obj) = node.as_object() else {
        return Ok(());
    };
    let label = field(
        node,
        &[
            "display_name",
            "displayName",
            "modelId",
            "model_id",
            "model_name",
            "modelName",
            "model",
            "pool_name",
            "pool",
            "bucket_name",
            "bucket",
            "name",
        ],
    )
    // A window's id distinguishes limits within a group; both belong to one model pool.
    .or_else(|| {
        if node.get("window").is_none() {
            field(node, &["id"])
        } else {
            None
        }
    })
    .unwrap_or(parent);
    if label.len() > MAX_LABEL_BYTES {
        return Err(INVALID);
    }
    let span = match node["window_seconds"].as_u64() {
        Some(n @ (FIVE_HOURS | WEEK)) => n,
        _ => [
            "window_type",
            "windowType",
            "quota_type",
            "window",
            "period",
            "type",
            "label",
            "duration",
        ]
        .iter()
        .find_map(|k| duration(node[k].as_str()?))
        .unwrap_or(period),
    };
    if let Some(quota) = track(node, span) {
        let bucket = pools
            .entry(label.into())
            .or_insert_with(|| ModelBucketQuota {
                name: label.into(),
                ..Default::default()
            });
        let slot = if span == WEEK {
            &mut bucket.secondary_window
        } else {
            &mut bucket.primary_window
        };
        if slot
            .as_ref()
            .is_none_or(|old| old.available() > quota.available())
        {
            *slot = Some(quota)
        }
        if pools.len() > MAX_BUCKETS {
            return Err(INVALID);
        }
    }
    for (key, value) in obj.iter().filter(|(_, v)| v.is_object() || v.is_array()) {
        let next = duration(key);
        let container = matches!(
            key.as_str(),
            "data"
                | "groups"
                | "usage"
                | "buckets"
                | "model_buckets"
                | "modelBuckets"
                | "models"
                | "pools"
                | "model_pools"
                | "quota_pools"
                | "quotas"
                | "quota"
                | "windows"
                | "limits"
                | "rate_limit"
                | "quotaInfo"
        );
        let name = if next.is_some() || container {
            label
        } else {
            key
        };
        visit(pools, value, name, next.unwrap_or(span))?;
    }
    Ok(())
}
