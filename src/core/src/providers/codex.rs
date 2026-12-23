//! ChatGPT sign-in and quota reads over the official Codex app-server stdio protocol.
use super::{process::Tool, wire::*, *};
use crate::config::{self, CodexAccount};
use serde_json::{Value, json};
use std::{path::PathBuf, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Take},
    process::{ChildStdin, ChildStdout, Command},
    sync::Mutex,
};

const MISSING: ProviderError =
    ProviderError::auth("codex_missing", "未找到 Codex，请安装官方客户端");
const AUTH: ProviderError = ProviderError::auth("gpt_auth", "请在服务设置中连接 ChatGPT 账号");
const START: ProviderError = ProviderError::error("codex_start", "无法启动 Codex 账号服务");
const BROWSER: ProviderError = ProviderError::error("login_browser", "无法打开官方登录页面");
const LOGIN: ProviderError = ProviderError::error("login_failed", "登录未完成，请重试");
const SECONDS_PER_MINUTE: u64 = 60;
const MAX_MESSAGES: usize = 128;
static POLL: Mutex<()> = Mutex::const_new(());

#[derive(Clone)]
pub struct Codex {
    pub executable: Option<PathBuf>,
    pub profile_root: Option<PathBuf>,
    pub account: CodexAccount,
}

impl Codex {
    pub fn new(account: CodexAccount) -> Self {
        Self {
            executable: None,
            profile_root: None,
            account,
        }
    }

    fn launch(self) -> Data<Tool> {
        let executable = process::executable(
            self.executable,
            &["codex.exe", "codex.cmd", "codex"],
            r"Programs\OpenAI\Codex\bin",
        )
        .ok_or(MISSING)?;
        let mut command = Command::new(&executable);
        command
            .args(["app-server", "--listen", "stdio://"])
            .current_dir(executable.parent().ok_or(START)?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .env_remove("CODEX_ACCESS_TOKEN")
            .env_remove("CODEX_API_KEY")
            .env_remove("OPENAI_API_KEY");
        if self.account == CodexAccount::Separate {
            let base = match self.profile_root {
                Some(root) => root,
                None => config::directory().map_err(|_| START)?,
            };
            let home = base.join("codex");
            if !home.is_absolute() {
                return Err(START);
            }
            std::fs::create_dir_all(&home).map_err(|_| START)?;
            command.env("CODEX_HOME", home);
        }
        Tool::start(command, START).map_err(|_| START)
    }

    async fn server(&self) -> Data<Server> {
        let cli = self.clone();
        let mut tool = tokio::task::spawn_blocking(move || cli.launch())
            .await
            .map_err(|_| START)??;
        let input = tool.child.stdin.take().ok_or(START)?;
        let output = tool.child.stdout.take().ok_or(START)?;
        let mut server = Server {
            input,
            output: BufReader::new(output.take(MAX_RESPONSE_BYTES as u64)),
            id: 0,
            _tool: tool,
        };
        server.request("initialize", json!({
            "clientInfo": { "name": "quota_rim", "title": "QuotaRim", "version": env!("CARGO_PKG_VERSION") }
        })).await?;
        server.send(json!({"method":"initialized"})).await?;
        Ok(server)
    }

    // Only an explicit action on the separate profile can launch a browser.
    pub async fn connect(
        &self,
        open: Option<fn(&str) -> bool>,
    ) -> std::result::Result<Option<String>, ProviderError> {
        if open.is_some() && self.account != CodexAccount::Separate {
            return Err(LOGIN);
        }
        let mut server = match self.server().await {
            Err(err)
                if err.code == MISSING.code
                    && self.account == CodexAccount::Local
                    && self.executable.is_none() =>
            {
                return super::accounts::codex_file(&None)
                    .await
                    .map(|_| None)
                    .map_err(|_| MISSING);
            }
            other => other?,
        };
        if let Some(open) = open {
            let reply = server
                .request("account/login/start", json!({"type":"chatgpt"}))
                .await?;
            let id = field(&reply, &["loginId"]).ok_or(LOGIN)?;
            let url = field(&reply, &["authUrl"])
                .filter(|u| official_login_url(u))
                .ok_or(BROWSER)?;
            if !open(url) {
                return Err(BROWSER);
            }
            server.wait_for_login(id).await?;
        }
        let account = server.account().await?;
        Ok(field(&account, &["email"]).and_then(masked_email))
    }

    async fn quota(&self) -> Fetch {
        let _slot = POLL.lock().await;
        let mut server = self.server().await?;
        let account = server.account().await?;
        let result = server
            .request("account/rateLimits/read", Value::Null)
            .await?;
        let limits = result["rateLimitsByLimitId"]
            .get("codex")
            .filter(|v| v.is_object())
            .unwrap_or(&result["rateLimits"]);
        let mut pool = ModelBucketQuota {
            name: "GPT".into(),
            ..Default::default()
        };
        for (key, fallback) in [("primary", FIVE_HOURS), ("secondary", WEEK)] {
            let row = &limits[key];
            let seconds = row["windowDurationMins"]
                .as_u64()
                .and_then(|n| n.checked_mul(SECONDS_PER_MINUTE))
                .filter(|s| *s > 0)
                .unwrap_or(fallback);
            if let Some(q) = track(row, seconds) {
                if seconds == WEEK || key == "secondary" {
                    pool.secondary_window = Some(q);
                } else {
                    pool.primary_window = Some(q);
                }
            }
        }
        if pool.primary_window.is_none() && pool.secondary_window.is_none() {
            return Err(INVALID);
        }
        let plan = field(limits, &["planType"]).or_else(|| field(&account, &["planType"]));
        let mut snapshot = subscription(Source::Gpt, plan, vec![pool])?;
        snapshot.credits = number(&limits["credits"]["balance"]);
        Ok(snapshot)
    }
}

fn official_login_url(raw: &str) -> bool {
    !raw.contains(['\\', '\0', '\n', '\r'])
        && reqwest::Url::parse(raw).is_ok_and(|url| {
            url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && matches!(url.host_str(), Some("auth.openai.com" | "chatgpt.com"))
        })
}

fn masked_email(email: &str) -> Option<String> {
    let (name, host) = email.split_once('@')?;
    if host.is_empty() || host.len() > MAX_LABEL_BYTES || host.contains('@') {
        return None;
    }
    Some(format!("{}•••@{}", name.chars().next()?, host))
}

struct Server {
    input: ChildStdin,
    output: BufReader<Take<ChildStdout>>,
    id: u32,
    _tool: Tool,
}

impl Server {
    async fn send(&mut self, message: Value) -> Data<()> {
        let mut bytes = serde_json::to_vec(&message).map_err(|_| INVALID)?;
        bytes.push(b'\n');
        self.input.write_all(&bytes).await.map_err(|_| START)?;
        self.input.flush().await.map_err(|_| START)
    }

    async fn read(&mut self) -> Data<Value> {
        let mut bytes = vec![];
        if self
            .output
            .read_until(b'\n', &mut bytes)
            .await
            .map_err(|_| START)?
            == 0
        {
            return Err(START);
        }
        serde_json::from_slice(&bytes).map_err(|_| INVALID)
    }

    async fn request(&mut self, method: &str, params: Value) -> Data<Value> {
        self.id += 1;
        let mut message = json!({"id":self.id,"method":method});
        if !params.is_null() {
            message["params"] = params;
        }
        self.send(message).await?;
        for _ in 0..MAX_MESSAGES {
            let response = self.read().await?;
            if response["id"] != self.id || response.get("method").is_some() {
                continue;
            }
            if response.get("error").is_some() {
                return Err(match method {
                    "account/login/start" => LOGIN,
                    "account/rateLimits/read" => UNREACHABLE,
                    "account/read" => AUTH,
                    _ => START,
                });
            }
            return response.get("result").cloned().ok_or(INVALID);
        }
        Err(INVALID)
    }

    async fn account(&mut self) -> Data<Value> {
        let mut response = self
            .request("account/read", json!({"refreshToken":false}))
            .await?;
        let account = response["account"].take();
        if account["type"] != "chatgpt" {
            return Err(AUTH);
        }
        Ok(account)
    }

    async fn wait_for_login(&mut self, id: &str) -> Data<()> {
        for _ in 0..MAX_MESSAGES {
            let message = self.read().await?;
            let params = &message["params"];
            if message["method"] == "account/login/completed" && params["loginId"] == id {
                return (params["success"] == true).then_some(()).ok_or(LOGIN);
            }
        }
        Err(LOGIN)
    }
}

pub(super) struct Subscription {
    pub app: Codex,
    pub file: Gpt,
}

#[async_trait]
impl QuotaProvider for Subscription {
    fn source(&self) -> Source {
        Source::Gpt
    }

    async fn fetch(&self) -> Fetch {
        match tokio::time::timeout(PROVIDER_TIMEOUT, self.app.quota())
            .await
            .map_err(|_| TIMEOUT)?
        {
            Err(err) if err.code == MISSING.code && self.app.account == CodexAccount::Local => {
                self.file.fetch().await
            }
            result => result,
        }
    }
}
