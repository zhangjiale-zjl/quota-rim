//! The desktop tests never consult the machine's secret store, CLI, or provider endpoints.
use crate::Reply;
use parking_lot::Mutex;
use quota_rim_core::{
    config::{CodexAccount, Config},
    constants::PROVIDER_TIMEOUT,
    providers::{self, Agy, Codex, Endpoints, QuotaProvider},
    vault::{EnvReader, SecretVault},
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::AppHandle;

pub struct KeyringVault;
pub struct SystemEnv;
static KEYS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
static STARTUP: AtomicBool = AtomicBool::new(false);

impl SecretVault for KeyringVault {
    fn read(&self, name: &str) -> Reply<Option<String>> {
        Ok(KEYS.lock().get(name).cloned())
    }

    fn write(&self, name: &str, value: &str) -> Reply<()> {
        let mut keys = KEYS.lock();
        if value.is_empty() {
            keys.remove(name);
        } else {
            keys.insert(name.into(), value.into());
        }
        Ok(())
    }
}

impl EnvReader for SystemEnv {
    fn read(&self, name: &str) -> Option<String> {
        (name == "QUOTARIM_TEST_KEY").then(|| "fixture-environment".into())
    }
}

pub fn launch_enabled(_: &AppHandle) -> Reply<bool> {
    Ok(STARTUP.load(Ordering::Relaxed))
}

pub fn set_launch(_: &AppHandle, enabled: bool) -> Reply<()> {
    STARTUP.store(enabled, Ordering::Relaxed);
    Ok(())
}

// Always pass an explicit path. An empty path fails closed in native tests without a runner.
fn fixture(name: &str) -> PathBuf {
    std::env::var_os("QUOTARIM_E2E_ROOT")
        .map(|root| PathBuf::from(root).join(name))
        .unwrap_or_default()
}

pub fn codex(account: CodexAccount) -> Codex {
    Codex {
        executable: Some(fixture("codex.cmd")),
        profile_root: Some(fixture("preferences")),
        account,
    }
}

pub fn open_official_page(url: &str) -> bool {
    match url {
        "https://learn.chatgpt.com/docs/cli"
        | "https://antigravity.google/docs/getting-started/?tab=cli" => {
            std::fs::write(fixture("install-page"), url).is_ok()
        }
        "https://auth.openai.com/quotarim-fixture" => {
            std::fs::write(fixture("browser-requested"), []).is_ok()
        }
        _ => false,
    }
}

pub fn agy(path: Option<PathBuf>) -> Reply<Agy> {
    let cli = fixture("agy.cmd");
    if path.as_ref().is_some_and(|value| value != &cli) {
        return Err("agy_missing");
    }
    Ok(Agy { path: Some(cli) })
}

fn fixture_port() -> u16 {
    std::env::var("QUOTARIM_E2E_HTTP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_default()
}

pub fn providers(config: &Config) -> Reply<Vec<Arc<dyn QuotaProvider>>> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(PROVIDER_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Test client")?;
    let port = fixture_port();
    let base = format!("http://127.0.0.1:{port}");
    let isolated = Config {
        codex_path: Some(fixture("login.json")),
        agy_path: Some(fixture("agy.cmd")),
        ..config.clone()
    };
    Ok(providers::enabled_at(
        &isolated,
        client,
        Arc::new(KeyringVault),
        Arc::new(SystemEnv),
        Endpoints {
            codex: (config.codex_path.is_none() && fixture("codex.cmd").is_file())
                .then(|| codex(config.codex_account)),
            gpt: &format!("{base}/usage"),
            deepseek: &format!("{base}/balance"),
            openai: &format!("{base}/costs"),
        },
    ))
}
