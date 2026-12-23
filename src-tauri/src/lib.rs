mod backend;
mod connection;
mod desktop;
#[cfg(all(test, windows, feature = "custom-protocol"))]
#[path = "../tests/desktop/host.rs"]
mod desktop_e2e;
mod ipc;
mod menu;
#[cfg(all(test, windows, feature = "custom-protocol"))]
#[path = "../tests/native/mod.rs"]
mod native_tests;
mod polling;
#[cfg(not(test))]
mod services;
#[cfg(test)]
#[path = "../tests/native/services.rs"]
mod services;
mod status;
pub mod window_dock;
#[cfg(windows)]
mod windows;

use backend::Backend;
use quota_rim_core::{config, locale::detect_system_timezone};
use tauri::Manager;

type Reply<T> = std::result::Result<T, &'static str>;
const MAIN: &str = "main";
const SETTINGS: &str = "settings";

fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    const ASYNC_WORKERS: usize = 2;
    const BLOCKING_WORKERS: usize = 12;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(ASYNC_WORKERS)
        .max_blocking_threads(BLOCKING_WORKERS)
        .enable_all()
        .build()?;
    tauri::async_runtime::set(runtime.handle().clone());
    Ok(runtime)
}

pub fn launch() -> std::result::Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    let Some(_guard) = windows::single_instance(r"Local\app.quotarim.desktop")? else {
        return Ok(());
    };
    let _runtime = runtime()?;
    let (backend, inbox) = Backend::load(config::directory()?, detect_system_timezone())?;
    let app = builder(backend, inbox, |app| {
        menu::install(app)?;
        #[cfg(windows)]
        windows::listen(app.handle().clone());
        Ok(())
    })
    .build(tauri::generate_context!())?;
    app.run(|app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            app.state::<Backend>().stop();
        }
    });
    Ok(())
}

fn builder(
    backend: Backend,
    inbox: polling::Inbox,
    integrate: fn(&tauri::App) -> tauri::Result<()>,
) -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .manage(backend)
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .on_menu_event(menu::on_tray_event)
        .on_window_event(|window, event| {
            if window.label() == SETTINGS && matches!(event, tauri::WindowEvent::Destroyed) {
                window.state::<Backend>().linking.cancel();
            }
        })
        .invoke_handler(tauri::generate_handler![
            ipc::bootstrap,
            ipc::credential_status,
            ipc::env_masks,
            ipc::vault_mask,
            ipc::frontend_ready,
            ipc::refresh,
            ipc::save_config,
            ipc::set_display_mode,
            ipc::set_full_panel_height,
            ipc::open_settings,
            ipc::menu_action,
            ipc::set_context_menu,
            ipc::copy_summary,
            connection::connect_subscription,
            connection::cancel_connection,
            connection::open_subscription_page,
            ipc::import_theme,
            ipc::save_theme,
            ipc::set_panel,
            ipc::fit_panel,
            #[cfg(all(test, windows, feature = "custom-protocol"))]
            desktop_e2e::panel_region,
            ipc::start_native_drag
        ])
        .setup(move |app| {
            let hud = app.get_webview_window(MAIN).ok_or("主窗口初始化失败")?;
            desktop::attach(hud)?;
            integrate(app)?;
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(polling::run(handle, inbox));
            Ok(())
        })
}
