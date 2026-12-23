use super::*;
use quota_rim_core::config::Config;
use quota_rim_core::locale::{Locale, TimezoneInfo};
use quota_rim_core::model::{HealthStatus, Source};
use std::{sync::atomic::Ordering, time::Duration};
use tauri::AppHandle;
use tauri::{WebviewWindow, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW as LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL as NORMAL, ICoreWebView2_19,
};
use windows_core::Interface;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongW, WS_CAPTION, WS_EX_CLIENTEDGE, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_WINDOWEDGE, WS_POPUP, WS_THICKFRAME,
};

const DEADLINE: Duration = Duration::from_secs(35);
const DISPATCH_MARGIN: Duration = Duration::from_secs(1);
const SOAK: Duration = Duration::from_secs(120);
const HEARTBEAT: Duration = Duration::from_secs(2);
const FAILED: i32 = 1;
const UTC_PLUS_8_MINUTES: i32 = 480;

#[test]
fn startup_settings_accepts_only_an_exact_service_identifier() {
    assert_eq!(desktop::startup_source("--settings=agy"), Some("agy"));
    for invalid in [
        "",
        "--settings=",
        "--settings=unknown",
        "--settings=agy&login=true",
        "--settings=https://example.org/",
        "agy",
    ] {
        assert_eq!(desktop::startup_source(invalid), None);
    }
}

#[test]
fn duplicate_instances_are_refused_until_the_owner_closes() {
    let name = format!(r"Local\quotarim-test-{}", std::process::id());
    let first = windows::single_instance(&name).unwrap().unwrap();
    assert!(windows::single_instance(&name).unwrap().is_none());
    drop(first);
    assert!(windows::single_instance(&name).unwrap().is_some());
}

#[test]
fn only_explicit_services_start_and_disabling_persists() {
    use quota_rim_core::config::{ApiAuthPreference, CredentialSource};
    use quota_rim_core::vault::SecretVault;
    struct Stored;
    impl SecretVault for Stored {
        fn read(&self, id: &str) -> Reply<Option<String>> {
            Ok((id == "deepseek").then_some("fixture".into()))
        }
        fn write(&self, _: &str, _: &str) -> Reply<()> {
            panic!("reading preferences must not change credentials")
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let mut prefs = Config::load(&file).unwrap();
    assert!(prefs.explicit_sources && prefs.enabled.is_empty());
    assert!(
        polling::Plan::prepare(&prefs)
            .unwrap()
            .engine()
            .snapshot()
            .providers
            .is_empty()
    );

    prefs.explicit_sources = false;
    prefs.enabled = Source::ALL.to_vec();
    prefs.agy_path = Some(dir.path().join("custom-agy.exe"));
    prefs.api_auth.insert(
        Source::OpenaiApi,
        ApiAuthPreference {
            source: CredentialSource::Env,
            env_var: Some("CUSTOM_API".into()),
        },
    );
    assert_eq!(backend::migrate_selection(&mut prefs, &Stored), None);
    assert_eq!(
        prefs.enabled,
        [Source::Agy, Source::Deepseek, Source::OpenaiApi]
    );
    prefs.enabled = vec![Source::Gpt];
    prefs.save(&file).unwrap();
    let mut restored = Config::load(&file).unwrap();
    assert_eq!(backend::migrate_selection(&mut restored, &Stored), None);
    assert_eq!(restored.enabled, [Source::Gpt]);
    assert_eq!(restored.agy_path, prefs.agy_path);
}

#[test]
fn broken_preferences_keep_all_providers_idle_and_preserve_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let text = "enabled = [";
    std::fs::write(&file, text).unwrap();
    let (state, inbox) = Backend::load(
        dir.path().to_owned(),
        TimezoneInfo {
            identifier: None,
            utc_offset_minutes: 0,
        },
    )
    .unwrap();
    assert!(state.session().warning.is_some());
    assert!(state.config().enabled.is_empty());
    assert!(inbox.borrow().plan.engine().snapshot().providers.is_empty());
    assert_eq!(std::fs::read_to_string(file).unwrap(), text);
}

#[test]
fn late_snapshots_from_a_foreign_plan_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let (state, inbox) = Backend::load(
        dir.path().to_owned(),
        TimezoneInfo {
            identifier: None,
            utc_offset_minutes: 0,
        },
    )
    .unwrap();
    let original = state.session().snapshot;
    let other = polling::Plan::prepare(&state.config()).unwrap();
    let empty = quota_rim_core::model::AppSnapshot::default();
    assert!(state.accept(&other, &empty).is_none());
    assert_eq!(state.session().snapshot, original);
    let plan = inbox.borrow().plan.clone();
    assert!(state.accept(&plan, &empty).is_some());
    assert_eq!(state.session().snapshot, empty);
}

#[test]
fn refresh_bursts_merge_without_losing_manual_requests() {
    const BURST: usize = 10_000;
    let folder = tempfile::tempdir().unwrap();
    let (backend, mut rx) = Backend::load(
        folder.path().to_owned(),
        TimezoneInfo {
            identifier: None,
            utc_offset_minutes: 0,
        },
    )
    .unwrap();
    let initial = rx.borrow_and_update().clone();
    for _ in 0..BURST {
        backend.request(false).unwrap();
        backend.request(true).unwrap();
    }
    let merged = rx.borrow_and_update().clone();
    assert_eq!(merged.manual, BURST as u64);
    assert_eq!(
        merged.trigger(&initial),
        quota_rim_core::scheduler::Trigger::Manual
    );
    assert!(!rx.has_changed().unwrap());
    drop(rx);
    assert!(backend.request(true).is_err());
}

#[test]
fn subscription_summary_reports_available_quota_for_the_displayed_window() {
    use quota_rim_core::{
        constants::{FIVE_HOURS, WEEK},
        model::{AppSnapshot, ProviderSnapshot, TimeWindowQuota},
    };
    const WEEK_USED: f64 = 65.;
    let config = Config::default();
    let mut gpt = ProviderSnapshot::new(Source::Gpt, HealthStatus::Healthy);
    gpt.secondary_window = Some(TimeWindowQuota::new(WEEK, WEEK_USED, None, false));
    let mut data = AppSnapshot {
        providers: vec![gpt],
        ..Default::default()
    };
    assert!(status::summary(&data, &config, Locale::ZhCn).ends_with("7d 剩余 35%"));
    assert!(status::summary(&data, &config, Locale::EnUs).ends_with("7d Left 35%"));
    data.providers[0].primary_window = Some(TimeWindowQuota::new(FIVE_HOURS, 0., None, false));
    assert!(status::summary(&data, &config, Locale::ZhCn).ends_with("5h 剩余 100%"));
    data.providers[0].secondary_window = Some(TimeWindowQuota::new(WEEK, WEEK_USED, None, true));
    assert!(status::summary(&data, &config, Locale::ZhCn).ends_with("7d 剩余 0%"));
}

#[test]
fn notifications_are_deduplicated_across_partial_refreshes_and_resets() {
    use quota_rim_core::{
        constants::{FIVE_HOURS, FULL},
        model::*,
    };
    const FIRST_CYCLE: i64 = 1_900_000_000;
    const SECOND_CYCLE: i64 = 1_900_018_000;
    let mut alerts = status::Status::default();
    let mut p = ProviderSnapshot::new(Source::Gpt, HealthStatus::Critical);
    p.primary_window = Some(TimeWindowQuota::new(
        FIVE_HOURS,
        FULL,
        Some(FIRST_CYCLE),
        true,
    ));
    assert!(alerts.message(&p, Locale::ZhCn).is_some());
    assert!(alerts.message(&p, Locale::ZhCn).is_none());
    p.status = HealthStatus::Error;
    assert!(alerts.message(&p, Locale::ZhCn).is_none());
    p.status = HealthStatus::Healthy;
    p.primary_window = Some(TimeWindowQuota::new(
        FIVE_HOURS,
        0.,
        Some(SECOND_CYCLE),
        false,
    ));
    assert!(alerts.message(&p, Locale::ZhCn).unwrap().contains("重置"));
    assert!(alerts.message(&p, Locale::ZhCn).is_none());
    p.status = HealthStatus::Critical;
    p.primary_window = Some(TimeWindowQuota::new(
        FIVE_HOURS,
        FULL,
        Some(SECOND_CYCLE),
        true,
    ));
    assert!(alerts.message(&p, Locale::EnUs).unwrap().contains("5h"));
}

async fn matches_memory_target(
    window: &WebviewWindow,
    expected: COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL,
) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let dispatched = window.with_webview(move |view| unsafe {
        let valid = view.controller().CoreWebView2().is_ok_and(|core| {
            let Ok(extended) = core.cast::<ICoreWebView2_19>() else {
                return true;
            };
            let mut current = COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL::default();
            extended.MemoryUsageTargetLevel(&mut current).is_ok() && current == expected
        });
        let _ = tx.send(valid);
    });
    dispatched.is_ok() && rx.await.unwrap_or(false)
}

async fn responsive(window: &WebviewWindow) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let target = window.clone();
    let posted = window.run_on_main_thread(move || {
        let _ = tx.send(matches!(target.is_visible(), Ok(false)));
    });
    posted.is_ok() && matches!(tokio::time::timeout(HEARTBEAT, rx).await, Ok(Ok(true)))
}

pub(super) fn verify_hud_styles(window: &WebviewWindow) -> Reply<()> {
    let hwnd = window.hwnd().map_err(|_| "HUD handle")?.0;
    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
    let ex = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32;
    let required = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    if style & WS_POPUP == 0
        || style & (WS_CAPTION | WS_THICKFRAME) != 0
        || ex & (WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE) != 0
        || ex & required != required
    {
        return Err("HUD has a native frame or permits activation");
    }
    Ok(())
}

fn verify_panel_frame(window: &WebviewWindow) -> Reply<()> {
    let pos = window.outer_position().map_err(|_| "position")?;
    let size = window.inner_size().map_err(|_| "size")?;
    let dpi = window.scale_factor().map_err(|_| "scale")?;
    let prefs = window.state::<Backend>().config();
    let (at, hit) = window_dock::rail_bounds(size, dpi, prefs.dock_side, prefs.dock_y_ratio);
    let clip = windows::clipped_area(window)?.ok_or("missing rail region")?;
    if clip.left != at.x
        || clip.top != at.y
        || clip.right != at.x + hit.width as i32
        || clip.bottom != at.y + hit.height as i32
        || size.width <= hit.width
    {
        return Err("incorrect rail region");
    }
    for open in [false, true, false, true] {
        desktop::set_panel(window, open)?;
        desktop::set_context_menu(window, true)?;
        let surface = window_dock::PanelSurface::Menu(prefs.display_mode);
        let (width, height) = window_dock::surface_dimensions(surface, prefs.enabled.len());
        let expected = tauri::LogicalSize::new(width, height).to_physical(dpi);
        if window.inner_size().ok() != Some(expected)
            || windows::clipped_area(window)?.is_some()
            || windows::drag(window.clone())?
            || window.app_handle().webview_windows().len() != 1
        {
            return Err("invalid context menu surface");
        }
        verify_hud_styles(window)?;
        desktop::set_context_menu(window, false)?;
        verify_hud_styles(window)?;
        if window.outer_position().ok() != Some(pos)
            || window.inner_size().ok() != Some(size)
            || windows::clipped_area(window)?.is_some() == open
        {
            return Err("panel changed its host bounds or hit region");
        }
    }
    Ok(())
}

#[tauri::command]
async fn set_panel(window: WebviewWindow, expanded: bool) {
    let app = window.app_handle();
    let (tx, rx) = tokio::sync::oneshot::channel();
    let target = window.clone();
    let posted = window.run_on_main_thread(move || {
        let _ = tx.send(verify_panel_frame(&target));
    });
    let valid = expanded
        && posted.is_ok()
        && matches!(rx.await, Ok(Ok(())))
        && matches_memory_target(&window, NORMAL).await
        && matches!(window.is_visible(), Ok(false));
    if valid {
        let _ = window.eval("document.querySelector('header button:last-child')?.click()");
    } else {
        app.exit(FAILED);
    }
}

#[tauri::command]
async fn frontend_ready(window: WebviewWindow) {
    if window.label() == MAIN {
        desktop::ready(window);
    } else {
        let hidden = responsive(&window).await;
        let app = window.app_handle().clone();
        let valid = hidden && window.destroy().is_ok();
        app.exit(if valid { 0 } else { FAILED });
    }
}

#[tauri::command]
async fn open_settings(app: AppHandle) {
    desktop::prepare_settings(&app);
    let dir = app.state::<tempfile::TempDir>().path().to_owned();
    let handle = app.clone();
    let settings = tauri::async_runtime::spawn_blocking(move || {
        desktop::settings_builder(&handle, "themes")
            .skip_taskbar(true)
            .data_directory(dir)
            .build()
    })
    .await;
    if !matches!(settings, Ok(Ok(_))) {
        app.exit(FAILED);
    }
}

#[test]
fn hidden_webview_boots_local_assets_and_opens_panel_without_activation() {
    let _runtime = runtime().unwrap();
    let idle = if std::env::var_os("QUOTA_RIM_SOAK").is_some() {
        SOAK
    } else {
        desktop::MEMORY_DELAY + DISPATCH_MARGIN
    };
    let directory = tempfile::tempdir().unwrap();
    let mut context = tauri::generate_context!();
    let windows = &mut context.config_mut().app.windows;
    assert_eq!(windows.len(), 1);
    let config = windows.remove(0);
    assert!(!config.visible && !config.focus && !config.focusable);
    let app = tauri::Builder::default()
        .any_thread()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            ipc::bootstrap,
            frontend_ready,
            open_settings,
            set_panel
        ])
        .setup(move |app| {
            let window = WebviewWindowBuilder::from_config(app, &config)?
                .data_directory(directory.path().to_owned())
                .build()?;

            let config = Config {
                enabled: vec![Source::Gpt, Source::Agy],
                codex_path: Some(directory.path().join("missing-codex.json")),
                agy_path: Some(directory.path().join("missing-agy.exe")),
                notifications: false,
                ..Config::default()
            };
            config.save(&directory.path().join("config.toml"))?;
            let (state, inbox) = Backend::load(
                directory.path().to_owned(),
                TimezoneInfo {
                    identifier: Some("Asia/Shanghai".into()),
                    utc_offset_minutes: UTC_PLUS_8_MINUTES,
                },
            )?;
            state.dock.hidden.store(true, Ordering::SeqCst);
            app.manage(state);
            let tray = menu::tray_menu(app)?;
            let settings = tray.get("settings:sources").expect("tray settings action");
            let item = settings.as_menuitem().expect("regular settings item");
            assert_eq!(item.text()?, "设置…");
            menu::sync(app.handle(), Locale::EnUs, false);
            assert_eq!(item.text()?, "Settings…");
            menu::sync(app.handle(), Locale::ZhCn, false);
            assert_eq!(item.text()?, "设置…");
            desktop::attach(window.clone())?;
            tauri::async_runtime::spawn(polling::run(app.handle().clone(), inbox));
            tauri::async_runtime::spawn(async move {
                let end = tokio::time::Instant::now() + idle;
                while tokio::time::Instant::now() < end {
                    tokio::time::sleep(HEARTBEAT).await;
                    if !responsive(&window).await {
                        window.app_handle().exit(FAILED);
                        return;
                    }
                }
                let snapshot = window.state::<Backend>().session().snapshot;
                let settled = !snapshot.providers.is_empty()
                    && snapshot
                        .providers
                        .iter()
                        .all(|p| p.status == HealthStatus::AuthRequired);
                if settled && matches_memory_target(&window, LOW).await {
                    let _ = window.eval(
                        "document.documentElement.dispatchEvent(new MouseEvent('mouseenter'))",
                    );
                } else {
                    window.app_handle().exit(FAILED);
                }
            });
            let window = app.get_webview_window("main").unwrap();
            verify_hud_styles(&window)?;
            assert_eq!(app.webview_windows().len(), 1);
            let handle = app.handle().clone();
            app.manage(directory);
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(idle + DEADLINE).await;
                handle.exit(FAILED);
            });
            Ok(())
        })
        .build(context)
        .unwrap();
    assert_eq!(app.run_return(|_, _| {}), 0);
}
