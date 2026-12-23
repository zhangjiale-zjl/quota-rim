mod support;

use chrono::{Datelike, NaiveTime, Utc};
use quota_rim_core::{
    config::{ApiAuthPreference, Config, CredentialSource},
    constants::*,
    model::*,
    providers::*,
    vault::{self, EnvReader, SecretVault, SystemEnv},
};
use reqwest::StatusCode;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use support::*;
use tempfile::tempdir;

const GPT: &str = include_str!("../../../tests/fixtures/gpt.json");
const AGY: &str = include_str!("../../../tests/fixtures/agy.json");
const DEEPSEEK: &str = include_str!("../../../tests/fixtures/deepseek.json");
const OPENAI: &str = include_str!("../../../tests/fixtures/openai.json");
const TEST_CREDENTIAL: &str = "fixture-only-suffix";
const DEEPSEEK_ENV: &str = "DEEPSEEK_API_KEY";
const OPENAI_ENV: &str = "OPENAI_ADMIN_KEY";
const RESET: i64 = 1_893_456_000;
const WEEK_RESET: i64 = 1_900_604_800;
const POOL_COUNT: usize = 2;
const GPT_REMAINING: f64 = 78.;
const CREDITS: f64 = 9.5;
const TIGHT_WEEKLY: f64 = 5.;
const TOTAL: f64 = 84.20;
const GRANT: f64 = 4.20;
const BUDGET: f64 = 10.;
const SPENT: f64 = 3.;
const TODAY: f64 = 2.;
const USED_PERCENT: f64 = 30.;

fn fixture(input: &str) -> Value {
    serde_json::from_str(input).unwrap()
}

fn credentials(dir: &Path, value: Value) -> Option<PathBuf> {
    let path = dir.join("test.json");
    fs::write(&path, value.to_string()).unwrap();
    Some(path)
}

fn wallet() -> Arc<FakeVault> {
    let vault = Arc::new(FakeVault::default());
    vault.write(DEEPSEEK_KEY, TEST_CREDENTIAL).unwrap();
    vault.write(OPENAI_KEY, TEST_CREDENTIAL).unwrap();
    vault
}

struct FakeEnv(Option<&'static str>, Option<&'static str>);

impl EnvReader for FakeEnv {
    fn read(&self, name: &str) -> Option<String> {
        match name {
            DEEPSEEK_ENV => self.0,
            OPENAI_ENV => self.1,
            _ => None,
        }
        .map(str::to_owned)
    }
}

struct UnusedVault;

impl SecretVault for UnusedVault {
    fn read(&self, _: &str) -> quota_rim_core::Result<Option<String>> {
        panic!("unexpected vault read")
    }
    fn write(&self, _: &str, _: &str) -> quota_rim_core::Result<()> {
        panic!("unexpected vault write")
    }
}

fn env_auth(name: &str) -> ApiAuthPreference {
    ApiAuthPreference {
        source: CredentialSource::Env,
        env_var: Some(name.into()),
    }
}

fn env_config() -> Config {
    Config {
        enabled: vec![Source::Deepseek, Source::OpenaiApi],
        api_auth: [
            (Source::Deepseek, env_auth(DEEPSEEK_ENV)),
            (Source::OpenaiApi, env_auth(OPENAI_ENV)),
        ]
        .into(),
        ..Config::default()
    }
}

#[tokio::test]
async fn codex_headers_dual_tracks_week_only_and_expired_login() {
    let dir = tempdir().unwrap();
    let mut weekly = fixture(GPT);
    weekly["rate_limit"]["primary_window"] = Value::Null;
    weekly["rate_limit"]["limit_reached"] = true.into();
    let (endpoint, requests) = server(vec![
        ok(fixture(GPT)),
        ok(weekly),
        (StatusCode::UNAUTHORIZED, json!({})),
    ])
    .await;
    let auth = json!({"access_token":TEST_CREDENTIAL,"account_id":"account"});
    let mut provider = Gpt {
        client: client(),
        endpoint,
        path: credentials(dir.path(), json!({"tokens":auth})),
    };
    let snapshot = provider.fetch().await.unwrap();
    assert_eq!(snapshot.status, HealthStatus::Caution);
    assert_eq!(snapshot.plan_badge.as_deref(), Some("Plus"));
    assert_eq!(snapshot.credits, Some(CREDITS));
    assert_eq!(
        snapshot.primary_window.unwrap().remaining_percent,
        GPT_REMAINING
    );
    assert_eq!(
        snapshot.secondary_window.unwrap().reset_at,
        Some(WEEK_RESET)
    );
    provider.path = credentials(dir.path(), auth);
    let weekly = provider.fetch().await.unwrap();
    assert!(weekly.primary_window.is_none());
    assert!(weekly.secondary_window.unwrap().limit_reached);
    assert_eq!(weekly.status, HealthStatus::Critical);
    let error = provider.fetch().await.unwrap_err();
    assert_eq!(error.status, HealthStatus::AuthRequired);
    assert_eq!(error.code, "gpt_auth");
    for request in requests.await.unwrap() {
        assert!(request.starts_with("get / "));
        assert!(request.contains("chatgpt-account-id: account"));
        assert!(request.contains("accept: application/json"));
        assert!(request.contains(&format!("authorization: bearer {TEST_CREDENTIAL}")));
    }
}

#[tokio::test]
async fn missing_local_credentials_never_contact_remote_services() {
    let dir = tempdir().unwrap();
    let path = Some(dir.path().join("absent"));
    let gpt = Gpt {
        client: client(),
        endpoint: String::new(),
        path: path.clone(),
    };
    let agy = Agy { path };
    for error in [gpt.fetch().await, agy.fetch().await] {
        assert_eq!(error.unwrap_err().status, HealthStatus::AuthRequired);
    }
}

#[tokio::test]
async fn oversized_credential_file_short_circuits_before_network_access() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("auth.json");
    let mut auth = json!({"access_token":TEST_CREDENTIAL,"account_id":"account"}).to_string();
    auth.push_str(&" ".repeat(MAX_CREDENTIAL_BYTES));
    fs::write(&path, auth).unwrap();
    let gpt = Gpt {
        client: client(),
        endpoint: String::new(),
        path: Some(path),
    };
    assert_eq!(gpt.fetch().await.unwrap_err().code, "gpt_auth");
}

#[tokio::test]
async fn oversized_http_body_is_rejected_with_or_without_length_header() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    const REQUEST_BUFFER: usize = 4096;
    for known_length in [true, false] {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; REQUEST_BUFFER];
            assert!(socket.read(&mut request).await.unwrap() > 0);
            let body = format!("{DEEPSEEK}{}", " ".repeat(MAX_RESPONSE_BYTES));
            let length = if known_length {
                format!("Content-Length: {}\r\n", body.len())
            } else {
                String::new()
            };
            let headers = format!("HTTP/1.1 200 OK\r\n{length}Connection: close\r\n\r\n");
            socket.write_all(headers.as_bytes()).await.unwrap();
            let _ = socket.write_all(body.as_bytes()).await;
        });
        let provider = DeepSeek {
            client: client(),
            auth: ApiAuthPreference::default(),
            env: Arc::new(SystemEnv),
            vault: wallet(),
            endpoint,
            warning: TOTAL,
            critical: GRANT,
        };
        assert_eq!(provider.fetch().await.unwrap_err().code, "invalid_response");
        task.await.unwrap();
    }
}

#[cfg(windows)]
#[tokio::test]
async fn cancelling_agy_stops_the_wrapper_and_its_child() {
    use std::time::Duration;
    const CHECK: Duration = Duration::from_millis(25);
    const CHILD_DELAY: Duration = Duration::from_secs(3);
    let dir = tempdir().unwrap();
    let script = dir.path().join("agy.cmd");
    let marker = dir.path().join("running");
    let finished = dir.path().join("finished");
    fs::write(
        &script,
        "@echo off\r\ncmd.exe /d /c call \"%~dp0child.cmd\"\r\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("child.cmd"),
        concat!(
            "@echo off\r\n",
            "echo ready > \"%~dp0running\"\r\n",
            "ping.exe -n 3 127.0.0.1 > nul\r\n",
            "echo done > \"%~dp0finished\"\r\n"
        ),
    )
    .unwrap();
    let task = tokio::spawn(async move { Agy { path: Some(script) }.fetch().await });
    tokio::time::timeout(PROVIDER_TIMEOUT, async {
        while !marker.exists() && !task.is_finished() {
            tokio::time::sleep(CHECK).await;
        }
    })
    .await
    .unwrap();
    assert!(marker.exists());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    tokio::time::sleep(CHILD_DELAY).await;
    assert!(!finished.exists());
}

#[cfg(windows)]
#[tokio::test]
async fn agy_rejects_excessive_output_and_cannot_launch_the_host() {
    let host = Agy {
        path: Some(std::env::current_exe().unwrap()),
    };
    assert_eq!(host.fetch().await.unwrap_err().code, "agy_missing");
    let dir = tempdir().unwrap();
    let script = dir.path().join("agy.cmd");
    let payload = dir.path().join("quota.json");
    fs::write(&payload, format!("{AGY}{}", " ".repeat(MAX_RESPONSE_BYTES))).unwrap();
    fs::write(&script, "@echo off\r\ntype \"%~dp0quota.json\"\r\n").unwrap();
    let agy = Agy { path: Some(script) };
    assert_eq!(agy.fetch().await.unwrap_err().code, "invalid_response");
}

#[test]
fn antigravity_uses_full_name_and_stable_source_id() {
    assert_eq!(Source::Agy.name(), "Antigravity");
    assert_eq!(serde_json::to_value(Source::Agy).unwrap(), "agy");
    let snapshot = ProviderSnapshot::new(Source::Agy, HealthStatus::Pending);
    assert_eq!(snapshot.display_name, "Antigravity");
    assert_eq!(snapshot.kind, ProviderKind::Subscription);
}

#[tokio::test]
#[ignore = "Requires the installed official Codex CLI and an empty temporary profile"]
async fn codex_app_server_reports_a_signed_out_isolated_profile() {
    use quota_rim_core::{config::CodexAccount, providers::Codex};
    let root = tempdir().unwrap();
    let app = Codex {
        profile_root: Some(root.path().to_owned()),
        ..Codex::new(CodexAccount::Separate)
    };
    let result = tokio::time::timeout(
        quota_rim_core::constants::PROVIDER_TIMEOUT,
        app.connect(None),
    )
    .await
    .unwrap();
    assert_eq!(result.unwrap_err().code, "gpt_auth");
}

#[tokio::test]
async fn agy_cli_arguments_and_nested_pools() {
    let dir = tempdir().unwrap();
    let (endpoint, requests) = server(vec![ok(fixture(AGY))]).await;
    #[cfg(windows)]
    let (name, script) = (
        "agy.cmd",
        format!(
            "@echo off\r\nif not \"%*\"==\"usage --json\" exit /b 1\r\ncurl.exe --noproxy \"*\" -fsS {endpoint}/agy\r\n"
        ),
    );
    #[cfg(not(windows))]
    let (name, script) = (
        "agy",
        format!(
            "#!/bin/sh\n[ \"$*\" = 'usage --json' ] && curl --noproxy '*' -fsS {endpoint}/agy\n"
        ),
    );
    let path = dir.path().join(name);
    fs::write(&path, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const OWNER_EXEC: u32 = 0o700;
        fs::set_permissions(&path, fs::Permissions::from_mode(OWNER_EXEC)).unwrap();
    }
    let snapshot = Agy { path: Some(path) }.fetch().await.unwrap();
    assert_eq!(snapshot.model_buckets.len(), POOL_COUNT);
    assert_eq!(snapshot.status, HealthStatus::Critical);
    assert_eq!(snapshot.primary_window.unwrap().reset_at, Some(RESET));
    let weekly = snapshot.secondary_window.unwrap();
    assert_eq!(weekly.remaining_percent, TIGHT_WEEKLY);
    assert_eq!(weekly.reset_at, Some(WEEK_RESET));
    assert!(requests.await.unwrap()[0].starts_with("get /agy "));
}

#[tokio::test]
async fn deepseek_selects_funded_wallet_and_applies_thresholds() {
    let (endpoint, requests) = server(vec![ok(fixture(DEEPSEEK)), ok(fixture(DEEPSEEK))]).await;
    let mut provider = DeepSeek {
        client: client(),
        auth: ApiAuthPreference::default(),
        env: Arc::new(SystemEnv),
        vault: wallet(),
        endpoint,
        warning: TOTAL,
        critical: 0.,
    };
    let snapshot = provider.fetch().await.unwrap();
    assert_eq!(snapshot.status, HealthStatus::Caution);
    let api = snapshot.api_balance.unwrap();
    assert_eq!(api.currency, "CNY");
    assert_eq!(api.primary_amount, TOTAL);
    assert_eq!(api.breakdowns[1].1, GRANT);
    provider.critical = TOTAL;
    assert_eq!(
        provider.fetch().await.unwrap().status,
        HealthStatus::Critical
    );
    assert!(requests.await.unwrap()[0].contains("authorization: bearer"));
}

#[tokio::test]
async fn openai_paginates_utc_spend_and_explains_access_denial() {
    let date = Utc::now().date_naive();
    let month = date
        .with_day(1)
        .unwrap()
        .and_time(NaiveTime::MIN)
        .and_utc()
        .timestamp();
    let today = date.and_time(NaiveTime::MIN).and_utc().timestamp();
    let mut first = fixture(OPENAI);
    first["data"][0]["start_time"] = today.into();
    let second =
        json!({"has_more":false,"data":[{"start_time":month,"results":[{"amount":{"value":1}}]}]});
    let (endpoint, requests) = server(vec![
        ok(first.clone()),
        ok(second.clone()),
        ok(first),
        ok(second),
        (StatusCode::FORBIDDEN, json!({})),
        (StatusCode::UNAUTHORIZED, json!({})),
    ])
    .await;
    let mut provider = OpenAi {
        client: client(),
        auth: ApiAuthPreference::default(),
        env: Arc::new(SystemEnv),
        vault: wallet(),
        endpoint,
        budget: Some(BUDGET),
    };
    let api = provider.fetch().await.unwrap().api_balance.unwrap();
    assert_eq!(api.primary_amount, SPENT);
    assert_eq!(
        api.today_delta,
        Some(if today == month { SPENT } else { TODAY })
    );
    assert_eq!(api.budget_remaining, Some(BUDGET - SPENT));
    assert_eq!(api.used_percent, Some(USED_PERCENT));
    provider.budget = None;
    assert!(
        provider
            .fetch()
            .await
            .unwrap()
            .api_balance
            .unwrap()
            .used_percent
            .is_none()
    );
    for _ in [StatusCode::FORBIDDEN, StatusCode::UNAUTHORIZED] {
        let error = provider.fetch().await.unwrap_err();
        assert_eq!(error.status, HealthStatus::AuthRequired);
        assert!(error.hint.contains("Admin API Key"));
    }
    let requests = requests.await.unwrap();
    assert!(requests[0].contains(&format!("start_time={month}&bucket_width=1d")));
    assert!(requests[1].contains("page=next"));
}

#[test]
fn env_status_only_returns_masked_nonempty_values() {
    let mut config = env_config();
    let env = FakeEnv(Some(TEST_CREDENTIAL), Some("  tiny  "));
    let status = vault::status(&UnusedVault, &env, &config).unwrap();
    let json = serde_json::to_value(&status).unwrap();
    assert_eq!(json["envMasks"]["deepseek"], "••••ffix");
    assert_eq!(json["envMasks"]["openai_api"], "••••");
    assert!(!json.to_string().contains(TEST_CREDENTIAL));
    assert!(!json.to_string().contains("tiny"));
    assert!(vault::env_masks(&FakeEnv(None, Some("   ")), &config).is_empty());
    config.api_auth.remove(&Source::OpenaiApi);
    let mixed = vault::status(wallet().as_ref(), &env, &config).unwrap();
    assert!(mixed.has_openai_key && !mixed.has_deepseek_key);
    assert_eq!(mixed.env_masks.len(), 1);
    assert_eq!(mixed.env_masks[&Source::Deepseek], "••••ffix");
}

#[test]
fn system_env_rejects_invalid_names_before_lookup() {
    for name in ["", "BAD=NAME", "A\0B", "sk-1234"] {
        assert!(SystemEnv.read(name).is_none());
    }
}

#[cfg(windows)]
#[test]
fn system_env_reads_process_values_and_expands_machine_registry_strings() {
    use std::{os::windows::process::CommandExt, process::Command};
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    const MARKER: &str = "QUOTA_RIM_ENV_READER_FIXTURE";
    const SHELL: &str = "ComSpec";
    if std::env::var_os(MARKER).is_some() {
        assert!(SystemEnv.read(MARKER).as_deref() == Some("process-fixture"));
        assert!(std::env::var_os(SHELL).is_none());
        assert!(std::env::var_os("OS").is_none());
        assert!(SystemEnv.read("OS").is_some());
        assert!(
            SystemEnv
                .read(SHELL)
                .is_some_and(|path| Path::new(&path).is_absolute() && !path.contains('%'))
        );
        return;
    }
    // Isolate process environment changes and leave the Windows registry untouched.
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "system_env_reads_process_values_and_expands_machine_registry_strings",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .env(MARKER, "  process-fixture  ")
        .env_remove(SHELL)
        .env_remove("OS")
        .status()
        .unwrap();
    assert!(status.success());
}

#[tokio::test]
async fn api_providers_send_their_own_env_credentials_without_vault_access() {
    let env = Arc::new(FakeEnv(Some("  wallet-fixture  "), Some("admin-fixture")));
    let (endpoint, requests) = server(vec![ok(fixture(DEEPSEEK)), ok(json!({"data":[]}))]).await;
    let deepseek = DeepSeek {
        client: client(),
        endpoint: endpoint.clone(),
        auth: env_auth(DEEPSEEK_ENV),
        env: env.clone(),
        vault: Arc::new(UnusedVault),
        warning: TOTAL,
        critical: GRANT,
    };
    let openai = OpenAi {
        client: client(),
        endpoint,
        auth: env_auth(OPENAI_ENV),
        env,
        vault: Arc::new(UnusedVault),
        budget: None,
    };
    assert_eq!(
        deepseek
            .fetch()
            .await
            .unwrap()
            .api_balance
            .unwrap()
            .primary_amount,
        TOTAL
    );
    assert_eq!(
        openai
            .fetch()
            .await
            .unwrap()
            .api_balance
            .unwrap()
            .primary_amount,
        0.
    );
    let requests = requests.await.unwrap();
    assert!(requests[0].contains("authorization: bearer wallet-fixture\r\n"));
    assert!(requests[1].contains("authorization: bearer admin-fixture\r\n"));
}

#[tokio::test]
async fn missing_env_requires_auth_without_falling_back_to_vault() {
    for value in [None, Some(""), Some(" \t ")] {
        let sources = enabled(
            &env_config(),
            client(),
            Arc::new(UnusedVault),
            Arc::new(FakeEnv(value, value)),
        );
        let codes = ["deepseek_env_missing", "openai_env_missing"];
        assert_eq!(sources.len(), codes.len());
        for (source, code) in sources.iter().zip(codes) {
            let error = source.fetch().await.unwrap_err();
            assert_eq!(error.status, HealthStatus::AuthRequired);
            assert_eq!(error.code, code);
            assert!(error.hint.contains("环境变量"));
        }
    }
}

#[test]
fn failed_preference_commit_restores_both_keys() {
    let storage = wallet();
    let updates = [(DEEPSEEK_KEY, Some("changed")), (OPENAI_KEY, Some(""))];
    let result = vault::transaction(storage.as_ref(), &updates, || Err("disk full"));
    assert_eq!(result, Err("disk full"));
    for name in [DEEPSEEK_KEY, OPENAI_KEY] {
        assert_eq!(
            storage.read(name).unwrap().as_deref(),
            Some(TEST_CREDENTIAL)
        );
    }
}

#[test]
fn vault_metadata_never_contains_plaintext() {
    let status = vault::status(wallet().as_ref(), &SystemEnv, &Config::default()).unwrap();
    assert!(status.has_deepseek_key && status.has_openai_key);
    assert_eq!(status.openai_mask.as_deref(), Some("••••ffix"));
    assert!(
        !serde_json::to_string(&status)
            .unwrap()
            .contains(TEST_CREDENTIAL)
    );
}

#[tokio::test]
async fn rate_limit_and_repeated_pages_fail_without_echoing_response_data() {
    let first = fixture(OPENAI);
    let (endpoint, requests) = server(vec![
        (
            StatusCode::TOO_MANY_REQUESTS,
            json!({"error":TEST_CREDENTIAL}),
        ),
        ok(first.clone()),
        ok(first),
    ])
    .await;
    let provider = OpenAi {
        client: client(),
        auth: ApiAuthPreference::default(),
        env: Arc::new(SystemEnv),
        endpoint,
        vault: wallet(),
        budget: None,
    };
    let rate = provider.fetch().await.unwrap_err();
    assert_eq!(rate.status, HealthStatus::Error);
    assert!(rate.hint.contains("重试"));
    assert!(!rate.hint.contains(TEST_CREDENTIAL));
    assert_eq!(
        provider.fetch().await.unwrap_err().status,
        HealthStatus::Error
    );
    requests.await.unwrap();
}

#[tokio::test]
async fn api_keys_are_required_before_any_request() {
    let vault = Arc::new(FakeVault::default());
    let deepseek = DeepSeek {
        client: client(),
        auth: ApiAuthPreference::default(),
        env: Arc::new(SystemEnv),
        endpoint: String::new(),
        vault: vault.clone(),
        warning: TOTAL,
        critical: GRANT,
    };
    let openai = OpenAi {
        client: client(),
        auth: ApiAuthPreference::default(),
        env: Arc::new(SystemEnv),
        endpoint: String::new(),
        vault,
        budget: None,
    };
    for response in [deepseek.fetch().await, openai.fetch().await] {
        assert_eq!(response.unwrap_err().status, HealthStatus::AuthRequired);
    }
}

#[cfg(windows)]
#[test]
fn credential_manager_roundtrip_isolated_account() {
    let dir = tempdir().unwrap();
    let account = format!("test-{}", dir.path().file_name().unwrap().to_string_lossy());
    let vault = vault::KeyringVault;
    assert!(vault.read(&account).unwrap().is_none());
    vault.write(&account, TEST_CREDENTIAL).unwrap();
    let recovered = vault.read(&account);
    vault.write(&account, "").unwrap();
    assert!(recovered.unwrap().as_deref() == Some(TEST_CREDENTIAL));
    assert!(vault.read(&account).unwrap().is_none());
}
