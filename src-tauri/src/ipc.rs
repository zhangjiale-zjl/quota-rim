use crate::services::{self, KeyringVault, SystemEnv};
use crate::{Backend, Reply, SETTINGS, backend::Changes, desktop, menu, status};
use quota_rim_core::{
    config::{Config, DisplayMode},
    locale::Locale,
    model::{AppSnapshot, Source},
    theme::{self, QuotaRimTheme},
    vault::{self, KeyStatus},
};
use serde::Serialize;
use std::collections::BTreeMap;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    config: Config,
    snapshot: AppSnapshot,
    resolved_locale: Locale,
    detected_timezone: String,
    warning: Option<&'static str>,
    keys: Option<KeyStatus>,
    autostart: bool,
    monitors: Vec<String>,
    themes: Vec<QuotaRimTheme>,
}

async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> Reply<T> + Send + 'static,
) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|_| "桌面操作异常结束")?
}

pub struct SettingsData {
    themes: Vec<QuotaRimTheme>,
    autostart: Reply<bool>,
    monitors: Vec<String>,
}

impl SettingsData {
    pub fn read(app: &AppHandle) -> Self {
        let themes = theme::load_all_themes(&app.state::<Backend>().folder.join("themes"));
        let autostart = services::launch_enabled(app);
        let monitors = app
            .available_monitors()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| s.name().cloned())
            .collect();
        Self {
            themes,
            autostart,
            monitors,
        }
    }
}

#[tauri::command]
pub async fn bootstrap(window: WebviewWindow) -> Reply<Bootstrap> {
    let backend = window.state::<Backend>();
    if window.label() == SETTINGS {
        let prepared = backend.settings_data.lock().take();
        if let Some(job) = prepared {
            let data = job.await.map_err(|_| "控制中心初始化失败")?;
            return Ok(view_state(&backend, data));
        }
    }
    blocking(move || {
        let backend = window.state::<Backend>();
        let data = if window.label() == SETTINGS {
            SettingsData::read(window.app_handle())
        } else {
            SettingsData {
                themes: theme::load_all_themes(&backend.folder.join("themes")),
                autostart: Ok(false),
                monitors: Vec::new(),
            }
        };
        Ok(view_state(&backend, data))
    })
    .await
}

fn view_state(backend: &Backend, data: SettingsData) -> Bootstrap {
    let session = backend.session();
    Bootstrap {
        config: session.config,
        snapshot: session.snapshot,
        warning: session.warning.or(data.autostart.err()),
        resolved_locale: backend.language(),
        detected_timezone: backend.timezone.display_label(),
        themes: data.themes,
        keys: None,
        monitors: data.monitors,
        autostart: data.autostart.unwrap_or_default(),
    }
}

#[tauri::command]
pub async fn credential_status(window: WebviewWindow) -> Reply<KeyStatus> {
    if window.label() != SETTINGS {
        return Err("请在控制中心查看凭据状态");
    }
    blocking(move || {
        vault::status(
            &KeyringVault,
            &SystemEnv,
            &window.state::<Backend>().config(),
        )
    })
    .await
}

#[tauri::command]
pub async fn env_masks(window: WebviewWindow) -> Reply<BTreeMap<Source, String>> {
    if window.label() != SETTINGS {
        return Err("请在设置窗口检测环境变量");
    }
    blocking(move || {
        Ok(vault::env_masks(
            &SystemEnv,
            &window.state::<Backend>().config(),
        ))
    })
    .await
}

#[tauri::command]
pub async fn vault_mask(window: WebviewWindow, id: Source) -> Reply<Option<String>> {
    if window.label() != SETTINGS {
        return Err("请在设置窗口查看凭据状态");
    }
    blocking(move || vault::vault_mask(&KeyringVault, id)).await
}

#[tauri::command]
pub fn frontend_ready(window: WebviewWindow) -> Reply<()> {
    if window.label() == SETTINGS {
        return desktop::present_settings(&window);
    }
    desktop::ready(window);
    Ok(())
}

#[tauri::command]
pub fn refresh(state: State<'_, Backend>) -> Reply<()> {
    state.request(true)
}

#[tauri::command]
pub async fn save_config(window: WebviewWindow, changes: Changes) -> Reply<Bootstrap> {
    blocking(move || {
        if window.label() != SETTINGS {
            return Err("请在设置窗口保存配置");
        }
        let backend = window.state::<Backend>();
        backend.save(window.app_handle(), changes)?;
        Ok(view_state(
            &backend,
            SettingsData::read(window.app_handle()),
        ))
    })
    .await
}

#[tauri::command]
pub async fn set_display_mode(app: AppHandle, mode: DisplayMode) -> Reply<DisplayMode> {
    blocking(move || {
        app.state::<Backend>()
            .edit(&app, |config| config.display_mode = mode)?;
        Ok(mode)
    })
    .await
}

#[tauri::command]
pub async fn set_full_panel_height(
    window: WebviewWindow,
    height: Option<u32>,
) -> Reply<Option<u32>> {
    if window.label() != crate::MAIN {
        return Err(desktop::WINDOW_ERROR);
    }
    blocking(move || {
        let state = window.state::<Backend>();
        let config = state.edit(window.app_handle(), |config| {
            config.full_panel_height = height
        })?;
        Ok(config.full_panel_height)
    })
    .await
}

#[tauri::command]
pub async fn open_settings(app: AppHandle, tab: Option<String>) -> Reply<()> {
    desktop::open_settings(app, tab.as_deref().unwrap_or_default()).await
}

#[tauri::command]
pub async fn menu_action(window: WebviewWindow, action: String) -> Reply<()> {
    if window.label() != crate::MAIN || matches!(action.as_str(), "toggle" | "visible" | "startup")
    {
        return Err("菜单操作不可用");
    }
    menu::dispatch(window.app_handle(), &action).await
}

#[tauri::command]
pub fn set_context_menu(window: WebviewWindow, open: bool) -> Reply<()> {
    desktop::set_context_menu(&window, open)
}

#[tauri::command]
pub fn set_panel(window: WebviewWindow, expanded: bool) -> Reply<()> {
    desktop::set_panel(&window, expanded)
}

#[tauri::command]
pub fn fit_panel(window: WebviewWindow, height: f64) -> Reply<()> {
    desktop::fit_panel(&window, height)
}

#[tauri::command]
pub fn start_native_drag(window: WebviewWindow) -> Reply<bool> {
    #[cfg(windows)]
    {
        crate::windows::drag(window)
    }

    #[cfg(not(windows))]
    {
        let _ = window;
        Ok(false)
    }
}

#[tauri::command]
pub async fn save_theme(app: AppHandle, theme: QuotaRimTheme) -> Reply<Vec<QuotaRimTheme>> {
    blocking(move || {
        let backend = app.state::<Backend>();
        let _guard = backend.themes.try_lock().ok_or("主题正在保存")?;
        let dir = backend.folder.join("themes");
        theme::save_user_theme(&dir, &theme)?;
        let catalog = theme::load_all_themes(&dir);
        let _ = app.emit("themes-changed", &catalog);
        Ok(catalog)
    })
    .await
}

#[tauri::command]
pub async fn import_theme(app: AppHandle, raw_json: String) -> Reply<QuotaRimTheme> {
    blocking(move || {
        let backend = app.state::<Backend>();
        let _guard = backend.themes.try_lock().ok_or("主题正在保存")?;
        let dir = backend.folder.join("themes");
        let theme = theme::import_theme_json(&dir, &raw_json)?;
        let _ = app.emit("themes-changed", theme::load_all_themes(&dir));
        Ok(theme)
    })
    .await
}

#[tauri::command(async)]
pub fn copy_summary(state: State<'_, Backend>) -> Reply<()> {
    status::copy_summary(&state)
}
