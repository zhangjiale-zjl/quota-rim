//! Boundary for machine-wide settings, credentials and live providers.
use crate::Reply;
pub use quota_rim_core::vault::{KeyringVault, SystemEnv};
use quota_rim_core::{
    config::{CodexAccount, Config},
    providers::{self, Agy, Codex, QuotaProvider},
};
use std::{path::PathBuf, sync::Arc};
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

const AUTOSTART_ERROR: &str = "请检查开机启动项权限";

pub fn providers(config: &Config) -> Reply<Vec<Arc<dyn QuotaProvider>>> {
    Ok(providers::enabled(
        config,
        config.client()?,
        Arc::new(KeyringVault),
        Arc::new(SystemEnv),
    ))
}

pub fn codex(account: CodexAccount) -> Codex {
    Codex::new(account)
}

pub fn agy(path: Option<PathBuf>) -> Reply<Agy> {
    Ok(Agy { path })
}

#[cfg(windows)]
pub fn open_official_page(url: &str) -> bool {
    use std::ptr::null;
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    const SHELL_ERROR_MAX: isize = 32;
    let target: Vec<u16> = url.encode_utf16().chain([0]).collect();
    // Callers supply either a validated Codex authorization URL or a fixed official page.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            null(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    result as isize > SHELL_ERROR_MAX
}

#[cfg(not(windows))]
pub fn open_official_page(_: &str) -> bool {
    false
}

pub fn launch_enabled(app: &AppHandle) -> Reply<bool> {
    app.autolaunch().is_enabled().map_err(|_| AUTOSTART_ERROR)
}

pub fn set_launch(app: &AppHandle, enabled: bool) -> Reply<()> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|_| AUTOSTART_ERROR)
}
