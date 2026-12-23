use async_trait::async_trait;
use quota_rim_core::{
    config::{
        ApiAuthPreference, Config, CredentialSource, DisplayMode, DockSide, normalize_order,
        valid_env_var,
    },
    constants::*,
    locale::{LanguagePreference, Locale, TimezoneInfo, resolve_locale},
    model::*,
    providers::{Fetch, ProviderError, QuotaProvider},
    scheduler::{Scheduler, Trigger},
    theme::{
        BarVisualStyle, DEFAULT_THEME_ID, MaterialKind, builtin_themes, import_theme_json,
        load_all_themes, save_user_theme, validate_theme,
    },
};
use std::{
    fs,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tempfile::tempdir;
use tokio::time::advance;

const SECOND: Duration = Duration::from_secs(1);
const MIDPOINT: f64 = 0.5;
const DOUBLE: u32 = 2;
const FIRST_RETRY: usize = 2;
const NEXT_RETRY: usize = 3;
const MANUAL_RETRY: usize = 4;
const DELAYED_POLLS: usize = 3;
const BUILTIN_THEME_COUNT: usize = 5;
const MIN_DEFAULT_PANEL_OPACITY: f64 = 0.8;
const UTC_PLUS_8_MIN: i32 = 480;
const UTC_MINUS_5_MIN: i32 = -300;
const INVALID_SCHEMA: u8 = 99;
const INVALID_OPACITY: f64 = 0.01;

#[test]
fn retiring_sources_preserves_other_settings_and_never_enables_a_replacement() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut prefs = toml::Table::try_from(Config::default()).unwrap();
    prefs.insert("enabled".into(), vec!["gemini_web", "gemini", "gpt"].into());
    prefs.insert(
        "providerOrder".into(),
        vec![
            "openai_api",
            "gemini",
            "agy",
            "gemini_web",
            "gpt",
            "deepseek",
        ]
        .into(),
    );
    prefs.insert("geminiPath".into(), "retired.json".into());
    prefs.insert("agyPath".into(), "custom-agy.exe".into());
    fs::write(&path, toml::to_string(&prefs).unwrap()).unwrap();
    let loaded = Config::load(&path).unwrap();
    assert_eq!(loaded.enabled, [Source::Gpt]);
    assert_eq!(
        loaded.provider_order,
        [
            Source::OpenaiApi,
            Source::Agy,
            Source::Gpt,
            Source::Deepseek
        ]
    );
    assert_eq!(loaded.agy_path, Some("custom-agy.exe".into()));
    assert_eq!(Config::load(&path).unwrap(), loaded);
    assert!(!fs::read_to_string(&path).unwrap().contains("gemini"));
    prefs.insert(
        "enabled".into(),
        vec!["gemini_web", "unrecognized_service"].into(),
    );
    let broken = toml::to_string(&prefs).unwrap();
    fs::write(&path, &broken).unwrap();
    assert!(Config::load(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), broken);
}

#[test]
fn toggling_services_restores_provider_order_and_preserves_credentials() {
    let mut config = Config {
        provider_order: vec![Source::Deepseek, Source::Agy, Source::Gpt],
        enabled: vec![Source::Deepseek, Source::Gpt],
        agy_path: Some("custom/agy.cmd".into()),
        explicit_sources: false,
        ..Config::default()
    };
    let initial = config.clone();
    config.toggle_source(Source::Agy);
    assert_eq!(config.enabled, initial.provider_order);
    assert!(config.explicit_sources);
    config.toggle_source(Source::Agy);
    assert_eq!(config.enabled, initial.enabled);
    assert_eq!(config.agy_path, initial.agy_path);
    config.toggle_source(Source::Gpt);
    config.toggle_source(Source::Deepseek);
    assert!(config.enabled.is_empty());
    config.toggle_source(Source::OpenaiApi);
    config.toggle_source(Source::Deepseek);
    assert_eq!(config.enabled, [Source::Deepseek, Source::OpenaiApi]);
    assert_eq!(config.provider_order, initial.provider_order);
}

struct Stub {
    id: Source,
    failures: usize,
    calls: AtomicUsize,
    slow: bool,
}

impl Stub {
    fn new(id: Source, failures: usize, slow: bool) -> Arc<Self> {
        Arc::new(Self {
            id,
            failures,
            calls: AtomicUsize::new(0),
            slow,
        })
    }
    fn count(&self) -> usize {
        self.calls.load(Ordering::Relaxed)
    }
}

#[async_trait]
impl QuotaProvider for Stub {
    fn source(&self) -> Source {
        self.id
    }
    async fn fetch(&self) -> Fetch {
        if self.slow {
            tokio::time::sleep(PROVIDER_TIMEOUT + SECOND).await
        }
        if self.calls.fetch_add(1, Ordering::Relaxed) < self.failures {
            Err(ProviderError::failure("offline"))
        } else {
            Ok(ProviderSnapshot::new(self.id, HealthStatus::Healthy))
        }
    }
}

#[tokio::test(start_paused = true)]
async fn backoff_is_per_source_and_manual_resets_failure_delay() {
    let config = Config {
        enabled: vec![Source::Gpt, Source::Agy],
        ..Config::default()
    };
    let delay = Duration::from_secs(config.poll_seconds);
    let offline = Stub::new(Source::Gpt, DELAYED_POLLS, false);
    let live = Stub::new(Source::Agy, 0, false);
    let mut scheduler = Scheduler::new(&config, vec![offline.clone(), live.clone()]);
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    advance(delay).await;
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    assert_eq!(offline.count(), FIRST_RETRY);
    advance(delay).await;
    scheduler.refresh(Trigger::Hover, |_| {}).await;
    assert_eq!(offline.count(), FIRST_RETRY);
    assert_eq!(live.count(), NEXT_RETRY);
    advance(delay).await;
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    assert_eq!(offline.count(), NEXT_RETRY);
    scheduler.refresh(Trigger::Manual, |_| {}).await;
    assert_eq!(offline.count(), MANUAL_RETRY);
    assert_eq!(
        scheduler.snapshot().providers[0].status,
        HealthStatus::Healthy
    );
    advance(delay).await;
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    assert_eq!(offline.count(), MANUAL_RETRY + 1);
}

#[tokio::test(start_paused = true)]
async fn empty_scheduler_sleeps_and_failures_respect_long_intervals() {
    let empty = Scheduler::new(&Config::default(), Vec::new());
    assert!(
        tokio::time::timeout(BACKOFF_CAP, empty.wait_until_due())
            .await
            .is_err()
    );
    let config = Config {
        poll_seconds: MAX_INTERVAL,
        enabled: vec![Source::Gpt],
        ..Config::default()
    };
    let failing = Stub::new(Source::Gpt, usize::MAX, false);
    let mut scheduler = Scheduler::new(&config, vec![failing.clone()]);
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    advance(BACKOFF_CAP).await;
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    assert_eq!(failing.count(), 1);
    scheduler.wait_until_due().await;
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    assert_eq!(failing.count(), FIRST_RETRY);
}

#[tokio::test(start_paused = true)]
async fn exponential_delays_stop_at_cap() {
    let config = Config {
        enabled: vec![Source::Agy],
        ..Config::default()
    };
    let failing = Stub::new(Source::Agy, usize::MAX, false);
    let mut scheduler = Scheduler::new(&config, vec![failing.clone()]);
    let mut delay = Duration::from_secs(config.poll_seconds);
    scheduler.refresh(Trigger::Manual, |_| {}).await;
    loop {
        let before = failing.count();
        advance(delay - SECOND).await;
        scheduler.refresh(Trigger::Poll, |_| {}).await;
        assert_eq!(before, failing.count());
        advance(SECOND).await;
        scheduler.refresh(Trigger::Poll, |_| {}).await;
        assert_eq!(before + 1, failing.count());
        if delay == BACKOFF_CAP {
            break;
        }
        delay = (delay * DOUBLE).min(BACKOFF_CAP);
    }
}

#[tokio::test(start_paused = true)]
async fn hover_requires_more_than_one_minute_since_success() {
    let live = Stub::new(Source::Agy, 0, false);
    let disabled = Stub::new(Source::Deepseek, 0, false);
    let config = Config {
        enabled: vec![Source::Agy],
        ..Default::default()
    };
    let mut scheduler = Scheduler::new(&config, vec![live.clone(), disabled.clone()]);
    scheduler.refresh(Trigger::Poll, |_| {}).await;
    advance(STALE_AFTER).await;
    scheduler.refresh(Trigger::Hover, |_| {}).await;
    assert_eq!(live.count(), 1);
    advance(SECOND).await;
    scheduler.refresh(Trigger::Hover, |_| {}).await;
    assert_eq!(live.count(), FIRST_RETRY);
    assert_eq!(disabled.count(), 0);
}

#[tokio::test(start_paused = true)]
async fn fast_results_arrive_before_single_source_timeout() {
    let config = Config {
        enabled: vec![Source::Agy, Source::Gpt],
        provider_order: vec![Source::Agy, Source::Gpt],
        ..Default::default()
    };
    let mut scheduler = Scheduler::new(
        &config,
        vec![
            Stub::new(Source::Agy, 0, true),
            Stub::new(Source::Gpt, 0, false),
        ],
    );
    let mut history = Vec::new();
    scheduler
        .refresh(Trigger::Poll, |s| history.push(s.clone()))
        .await;
    assert_eq!(history[0].providers[0].status, HealthStatus::Pending);
    assert_eq!(history[0].providers[1].status, HealthStatus::Healthy);
    assert_eq!(history[1].providers[0].status, HealthStatus::Error);
}

#[tokio::test(start_paused = true)]
async fn scheduler_follows_custom_provider_order() {
    let config = Config {
        provider_order: vec![Source::Deepseek, Source::Agy, Source::Gpt],
        enabled: vec![Source::Gpt, Source::Deepseek, Source::Agy],
        ..Default::default()
    };
    let scheduler = Scheduler::new(
        &config,
        vec![
            Stub::new(Source::Gpt, 0, false),
            Stub::new(Source::Agy, 0, false),
            Stub::new(Source::Deepseek, 0, false),
        ],
    );
    let ids: Vec<Source> = scheduler
        .snapshot()
        .providers
        .iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(ids, vec![Source::Deepseek, Source::Agy, Source::Gpt]);
}

#[test]
fn api_auth_defaults_to_vault_and_persists_only_normalized_preferences() {
    let mut config = Config::default();
    assert_eq!(
        config.api_auth_for(Source::Deepseek),
        ApiAuthPreference::default()
    );
    let mut json = serde_json::to_value(&config).unwrap();
    assert!(json.get("apiAuth").is_none());
    json["apiAuth"] = serde_json::json!({
        "deepseek": {"source":"env", "envVar":"  DEEPSEEK_API_KEY  "},
        "openai_api": {"envVar":"  "},
    });
    config = serde_json::from_value(json.clone()).unwrap();
    config.normalize();
    config.validate().unwrap();
    assert_eq!(
        config.api_auth_for(Source::Deepseek),
        ApiAuthPreference {
            source: CredentialSource::Env,
            env_var: Some("DEEPSEEK_API_KEY".into()),
        }
    );
    assert_eq!(
        config.api_auth_for(Source::OpenaiApi),
        ApiAuthPreference::default()
    );
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    config.save(&path).unwrap();
    assert_eq!(Config::load(&path).unwrap(), config);
    json["apiAuth"]["deepseek"]["value"] = "forbidden".into();
    assert!(serde_json::from_value::<Config>(json).is_err());
}

#[test]
fn api_auth_rejects_invalid_names_and_subscription_sources() {
    const MAX_NAME: usize = 128;
    for name in ["_", "_x0", "DEEPSEEK_API_KEY", &"A".repeat(MAX_NAME)] {
        assert!(valid_env_var(name));
    }
    let mut config = Config::default();
    let mut auth = ApiAuthPreference {
        source: CredentialSource::Env,
        env_var: None,
    };
    config.api_auth.insert(Source::Deepseek, auth.clone());
    assert!(config.validate().is_err());
    for name in [
        "",
        "  ",
        "bad name",
        "sk-1234",
        "9TEST",
        "变量",
        "A=B",
        &"A".repeat(MAX_NAME + 1),
    ] {
        assert!(!valid_env_var(name));
        auth.env_var = Some(name.into());
        config.api_auth.insert(Source::Deepseek, auth.clone());
        config.normalize();
        assert!(config.validate().is_err());
    }
    auth.source = CredentialSource::Vault;
    config.api_auth.insert(Source::Deepseek, auth);
    assert!(config.validate().is_err());
    for id in [Source::Gpt, Source::Agy] {
        config.api_auth = [(id, ApiAuthPreference::default())].into();
        assert!(config.validate().is_err());
    }
}

#[test]
fn panel_height_is_optional_bounded_and_restored_without_changing_density() {
    const CUSTOM: u32 = 712;
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut config = Config::default();
    assert_eq!(config.full_panel_height, None);
    for (input, expected) in [
        (Some(CUSTOM), Some(CUSTOM)),
        (Some(1), Some(MIN_PANEL_HEIGHT)),
        (Some(u32::MAX), Some(MAX_PANEL_HEIGHT)),
        (None, None),
    ] {
        config.full_panel_height = input;
        config.save(&path).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.full_panel_height, expected);
        assert_eq!(loaded.display_mode, config.display_mode);
        assert_eq!(loaded.dock_y_ratio, config.dock_y_ratio);
        assert_eq!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("fullPanelHeight"),
            expected.is_some()
        );
    }
}

#[test]
fn config_is_atomic_and_contains_only_preferences() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut config = Config::load(&path).unwrap();
    assert_eq!(config.dock_y_ratio, MIDPOINT);
    assert_eq!(config.display_mode, DisplayMode::Minimal);
    assert_eq!(config.theme_id, DEFAULT_THEME_ID);
    assert_eq!(config.language, LanguagePreference::Auto);
    config.theme_id = "tactile-matte".into();
    config.display_mode = DisplayMode::Full;
    config.language = LanguagePreference::EnUs;
    config.dock_side = DockSide::Left;
    config.provider_order = vec![Source::OpenaiApi, Source::Gpt, Source::Gpt];
    config.save(&path).unwrap();
    let saved = fs::read_to_string(&path).unwrap();
    assert!(!saved.to_lowercase().contains("key"));
    assert!(!saved.to_lowercase().contains("token"));
    let reloaded = Config::load(&path).unwrap();
    assert_eq!(reloaded.theme_id, "tactile-matte");
    assert_eq!(reloaded.display_mode, DisplayMode::Full);
    assert_eq!(reloaded.language, LanguagePreference::EnUs);
    assert_eq!(reloaded.provider_order[0], Source::OpenaiApi);
    assert_eq!(reloaded.provider_order.len(), Source::ALL.len());
    assert_eq!(normalize_order(&[Source::Agy, Source::Agy])[0], Source::Agy);
    config.proxy_url = Some("http://user:fixture@localhost".into());
    assert!(config.save(&path).is_err());
    assert!(fs::read_to_string(&path).unwrap() == saved);
    config.proxy_url = None;
    config.openai_monthly_budget_usd = Some(0.);
    assert!(config.save(&path).is_err());
    config.openai_monthly_budget_usd = None;
    config.dock_y_ratio = -1.;
    assert!(config.save(&path).is_err());
    config.dock_y_ratio = MIDPOINT;
    config.theme_id = "Bad Theme!".into();
    assert!(config.save(&path).is_err());
    assert!(toml::from_str::<Config>(&format!("deepseekKey='fixture'\n{saved}")).is_err());
}

#[test]
fn timezone_auto_locale_resolution_distinguishes_chinese_from_other_utc8_zones() {
    let shanghai = TimezoneInfo {
        identifier: Some("Asia/Shanghai".into()),
        utc_offset_minutes: UTC_PLUS_8_MIN,
    };
    let windows_china = TimezoneInfo {
        identifier: Some("China Standard Time".into()),
        utc_offset_minutes: UTC_PLUS_8_MIN,
    };
    let taipei = TimezoneInfo {
        identifier: Some("Asia/Taipei".into()),
        utc_offset_minutes: UTC_PLUS_8_MIN,
    };
    let singapore = TimezoneInfo {
        identifier: Some("Asia/Singapore".into()),
        utc_offset_minutes: UTC_PLUS_8_MIN,
    };
    let new_york = TimezoneInfo {
        identifier: Some("America/New_York".into()),
        utc_offset_minutes: UTC_MINUS_5_MIN,
    };
    let unknown_utc8 = TimezoneInfo {
        identifier: None,
        utc_offset_minutes: UTC_PLUS_8_MIN,
    };
    let unknown_utc0 = TimezoneInfo {
        identifier: None,
        utc_offset_minutes: 0,
    };

    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &shanghai),
        Locale::ZhCn
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &windows_china),
        Locale::ZhCn
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &taipei),
        Locale::ZhCn
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &singapore),
        Locale::EnUs
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &new_york),
        Locale::EnUs
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &unknown_utc8),
        Locale::ZhCn
    );
    assert_eq!(
        resolve_locale(LanguagePreference::Auto, &unknown_utc0),
        Locale::EnUs
    );
    assert_eq!(
        resolve_locale(LanguagePreference::EnUs, &shanghai),
        Locale::EnUs
    );
    assert_eq!(
        resolve_locale(LanguagePreference::ZhCn, &new_york),
        Locale::ZhCn
    );
}

#[test]
fn theme_engine_validates_and_imports_custom_themes() {
    let presets = builtin_themes();
    assert_eq!(presets.len(), BUILTIN_THEME_COUNT);
    let default_theme = presets.iter().find(|t| t.id == DEFAULT_THEME_ID).unwrap();
    assert_eq!(default_theme.id, "liquid-glass");
    assert_eq!(default_theme.material.kind, MaterialKind::LiquidGlass);
    assert!(default_theme.material.panel_opacity >= MIN_DEFAULT_PANEL_OPACITY);
    for preset in &presets {
        assert!(validate_theme(preset).is_ok());
    }

    let dir = tempdir().unwrap();
    let themes_path = dir.path().join("themes");

    let mut custom = default_theme.clone();
    custom.id = "custom-cyber".into();
    custom.material.kind = MaterialKind::SolidMatte;
    custom.material.bar_style = BarVisualStyle::Segmented;

    save_user_theme(&themes_path, &custom).unwrap();
    let loaded = load_all_themes(&themes_path);
    assert_eq!(loaded.len(), BUILTIN_THEME_COUNT + 1);
    let found = loaded.iter().find(|t| t.id == "custom-cyber").unwrap();
    assert_eq!(found.material.bar_style, BarVisualStyle::Segmented);

    let raw = serde_json::to_string(&custom).unwrap();
    let imported = import_theme_json(&themes_path, &raw).unwrap();
    assert_eq!(imported.id, "custom-cyber");

    let mut invalid = custom.clone();
    invalid.schema_version = INVALID_SCHEMA;
    assert!(validate_theme(&invalid).is_err());
    invalid.schema_version = 1;
    invalid.material.panel_opacity = INVALID_OPACITY;
    assert!(validate_theme(&invalid).is_err());
}

#[test]
fn rejects_oversized_preferences_and_unsafe_theme_values() {
    use quota_rim_core::theme::MAX_THEME_BYTES;
    const LARGE_FILE: u64 = 1_048_576;
    let dir = tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::File::create(&path)
        .unwrap()
        .set_len(LARGE_FILE)
        .unwrap();
    assert!(Config::load(&path).is_err());
    let mut theme = builtin_themes().remove(0);
    theme.id = "separate".into();
    let mut raw = serde_json::to_string(&theme).unwrap();
    raw.push_str(&" ".repeat(MAX_THEME_BYTES));
    fs::write(dir.path().join("separate.json"), &raw).unwrap();
    assert_eq!(load_all_themes(dir.path()).len(), BUILTIN_THEME_COUNT);
    assert!(import_theme_json(dir.path(), &raw).is_err());
    theme.palette.accent = "red;display:none".into();
    assert!(save_user_theme(dir.path(), &theme).is_err());
    theme.palette.accent = "url(example)".into();
    assert!(validate_theme(&theme).is_err());
}

#[test]
fn snapshot_roundtrips_with_camel_case_fields() {
    let mut snapshot = ProviderSnapshot::new(Source::Gpt, HealthStatus::AuthRequired);
    snapshot.primary_window = Some(TimeWindowQuota::new(FIVE_HOURS, FULL, None, false));
    let data = serde_json::to_value(&snapshot).unwrap();
    assert_eq!(data["status"], "authRequired");
    assert_eq!(data["primaryWindow"]["windowSeconds"], FIVE_HOURS);
    let roundtrip: ProviderSnapshot = serde_json::from_value(data).unwrap();
    assert!(roundtrip.primary_window.unwrap().limit_reached);
}
