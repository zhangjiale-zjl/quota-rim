#[cfg(windows)]
use crate::windows as os;
use crate::{Backend, MAIN, Reply, SETTINGS, window_dock::*};
#[cfg(not(windows))]
use fallback as os;
use quota_rim_core::config::{Config, DisplayMode, DockSide};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use tokio::sync::{Notify, watch};

pub const MEMORY_DELAY: Duration = Duration::from_secs(15);
const CHECK_FULL_SCREEN: Duration = Duration::from_secs(3);
const SETTINGS_SIZE: (f64, f64) = (880., 640.);
const MIN_SIZE: (f64, f64) = (720., 520.);
pub const WINDOW_ERROR: &str = "桌面窗口不可用";
const DISPLAY_ERROR: &str = "显示器工作区不可用";

#[derive(Default)]
pub struct Dock {
    pub hidden: AtomicBool,
    pub dragging: AtomicBool,
    ready: AtomicBool,
    fullscreen: AtomicBool,
    pub(super) closed: AtomicBool,
    layout_queued: AtomicBool,
    full_height: parking_lot::Mutex<Option<f64>>,
    settings_changed: Notify,
    expanded: watch::Sender<bool>,
    menu_open: watch::Sender<bool>,
    #[cfg(windows)]
    pub key_thread: std::sync::atomic::AtomicU32,
}

impl Dock {
    pub fn drawer_height(&self, mode: DisplayMode) -> Option<f64> {
        if mode == DisplayMode::Full && !self.menu_open() {
            *self.full_height.lock()
        } else {
            None
        }
    }

    pub fn menu_open(&self) -> bool {
        *self.menu_open.borrow()
    }

    pub fn preferences_changed(&self) {
        self.settings_changed.notify_one();
        #[cfg(windows)]
        os::sync_shortcut(self, false);
    }

    pub fn shutdown(&self) {
        self.closed.store(true, Ordering::Release);
        self.menu_open.send_replace(false);
        self.settings_changed.notify_one();
        self.expanded.send_replace(false);
        #[cfg(windows)]
        os::sync_shortcut(self, true);
    }
}

fn screen(window: &WebviewWindow, prefs: &Config) -> Reply<Monitor> {
    if let Some(name) = prefs.monitor.as_ref()
        && let Some(found) = window
            .available_monitors()
            .unwrap_or_default()
            .into_iter()
            .find(|s| s.name() == Some(name))
    {
        return Ok(found);
    }
    window.primary_monitor().ok().flatten().ok_or(DISPLAY_ERROR)
}

fn layout(window: &WebviewWindow, open: bool) -> Reply<()> {
    let state = window.state::<Backend>();
    if state.dock.dragging.load(Ordering::Acquire) {
        return Ok(());
    }
    let config = state.config();
    let monitor = screen(window, &config)?;
    let work = monitor.work_area();
    // Keep WebView2's backing surface at panel size on Windows. Moving a small
    // surface to the panel origin can paint its last frame in the top left.
    let menu = state.dock.menu_open();
    let panel = if menu {
        PanelSurface::Menu(config.display_mode)
    } else if cfg!(windows) || open {
        config.display_mode.into()
    } else {
        PanelSurface::Collapsed
    };
    let (pos, size) = geometry_for(
        work.position,
        work.size,
        monitor.scale_factor(),
        config.dock_side,
        config.dock_y_ratio,
        panel,
        config.enabled.len(),
    );
    os::bounds(window, pos, size)?;
    #[cfg(windows)]
    os::set_region(window, open || menu, &config)?;
    Ok(())
}

pub fn schedule_layout(app: &AppHandle) {
    if app
        .state::<Backend>()
        .dock
        .layout_queued
        .swap(true, Ordering::AcqRel)
    {
        return;
    }
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = handle.state::<Backend>();
        state.dock.layout_queued.store(false, Ordering::Release);
        // Keep the menu under the pointer during edits. Closing applies the latest config.
        if state.dock.menu_open() {
            return;
        }
        let open = *state.dock.expanded.borrow();
        if let Some(window) = handle.get_webview_window(MAIN)
            && let Err(message) = layout(&window, open)
        {
            let _ = window.emit("warning", message);
        }
    });
}

pub fn set_panel(window: &WebviewWindow, open: bool) -> Reply<()> {
    if window.label() != MAIN {
        return Err(WINDOW_ERROR);
    }
    let backend = window.state::<Backend>();
    if *backend.dock.expanded.borrow() == open {
        return Ok(());
    }
    if !backend.dock.menu_open() {
        #[cfg(windows)]
        os::set_region(window, open, &backend.config())?;
        #[cfg(not(windows))]
        layout(window, open)?;
    }
    backend.dock.expanded.send_replace(open);
    if !open {
        backend.dock.full_height.lock().take();
    }
    if open {
        os::memory(window, false);
        backend.request(false)?;
    }
    Ok(())
}

pub fn fit_panel(window: &WebviewWindow, height: f64) -> Reply<()> {
    if window.label() != MAIN || !height.is_finite() || height <= 0. {
        return Err(WINDOW_ERROR);
    }
    let state = window.state::<Backend>();
    let dock = &state.dock;
    let config = state.config();
    if config.display_mode != DisplayMode::Full
        || dock.full_height.lock().replace(height) == Some(height)
    {
        return Ok(());
    }
    // Hover preparation and menu interaction only update the cached size.
    #[cfg(windows)]
    if *dock.expanded.borrow() && !dock.menu_open() && !dock.dragging.load(Ordering::Acquire) {
        os::set_region(window, true, &config)?;
    }
    Ok(())
}

pub fn set_context_menu(window: &WebviewWindow, open: bool) -> Reply<()> {
    let backend = window.state::<Backend>();
    let dock = &backend.dock;
    if window.label() != MAIN
        || dock.dragging.load(Ordering::Acquire)
        || dock.closed.load(Ordering::Acquire)
    {
        return Err(WINDOW_ERROR);
    }
    if dock.menu_open() == open {
        return Ok(());
    }
    let expanded = *dock.expanded.borrow();
    dock.menu_open.send_replace(open);
    if let Err(error) = layout(window, expanded) {
        dock.menu_open.send_replace(false);
        schedule_layout(window.app_handle());
        return Err(error);
    }
    if open {
        os::memory(window, false);
        #[cfg(windows)]
        os::watch_context_menu(window, dock.menu_open.subscribe());
    }
    Ok(())
}

async fn memory_policy(
    window: WebviewWindow,
    mut panels: watch::Receiver<bool>,
    mut menus: watch::Receiver<bool>,
) {
    loop {
        if window
            .state::<Backend>()
            .dock
            .closed
            .load(Ordering::Acquire)
        {
            return;
        }
        let expanded = *panels.borrow_and_update();
        let menu_open = *menus.borrow_and_update();
        if !expanded && !menu_open {
            tokio::select! {
                _ = panels.changed() => continue,
                _ = menus.changed() => continue,
                _ = tokio::time::sleep(MEMORY_DELAY) => {
                    let target = window.clone();
                    let _ = window.run_on_main_thread(move || {
                        let state = target.state::<Backend>();
                        let collapsed = !*state.dock.expanded.borrow();
                        if collapsed && !state.dock.menu_open() && !state.dock.closed.load(Ordering::Acquire) {
                            os::memory(&target, true);
                        }
                    });
                }
            }
        }
        let change = tokio::select! {
            result = panels.changed() => result,
            result = menus.changed() => result,
        };
        if change.is_err() {
            return;
        }
    }
}

pub fn apply_visibility(app: &AppHandle) {
    let target = app.clone();
    let _ = app.run_on_main_thread(move || {
        let state = target.state::<Backend>();
        let dock = &state.dock;
        if let Some(w) = target.get_webview_window(MAIN) {
            let show = dock.ready.load(Ordering::Acquire)
                && !dock.hidden.load(Ordering::Acquire)
                && !dock.fullscreen.load(Ordering::Acquire);
            os::set_visible(&w, show);
        }
    });
}

pub fn toggle(app: &AppHandle) {
    let state = app.state::<Backend>();
    state.dock.hidden.store(false, Ordering::Release);
    apply_visibility(app);
    let _ = app.emit_to(MAIN, "tray-action", "toggle");
}

pub fn ready(window: WebviewWindow) {
    if window.label() != MAIN {
        return;
    }
    let state = window.state::<Backend>();
    if state.dock.ready.swap(true, Ordering::AcqRel) {
        return;
    }
    state.ready.notify_one();
    let app = window.app_handle().clone();
    if let Some(tab) = std::env::args_os()
        .skip(1)
        .find_map(|arg| startup_source(arg.to_str()?))
    {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = open_settings(handle, tab).await;
        });
    }
    tauri::async_runtime::spawn(async move {
        let state = app.state::<Backend>();
        let dock = &state.dock;
        let mut initial = true;
        while !dock.closed.load(Ordering::Acquire) {
            let check = state.config().hide_fullscreen;
            let hide = check
                && tauri::async_runtime::spawn_blocking(os::fullscreen)
                    .await
                    .unwrap_or(false);
            if dock.fullscreen.swap(hide, Ordering::AcqRel) != hide || initial {
                apply_visibility(&app);
                initial = false
            }
            tokio::select! {
               _=dock.settings_changed.notified()=>{},
               _=tokio::time::sleep(CHECK_FULL_SCREEN),if check=>{}
            }
        }
    });
}

pub fn attach(window: WebviewWindow) -> Reply<()> {
    os::configure(&window)?;
    layout(&window, false)?;
    let rx = window.state::<Backend>().dock.expanded.subscribe();
    let menus = window.state::<Backend>().dock.menu_open.subscribe();
    let app = window.app_handle().clone();
    window.on_window_event(move |e| match e {
        WindowEvent::ScaleFactorChanged { .. } => {
            let handle = app.clone();
            tauri::async_runtime::spawn(async move {
                schedule_layout(&handle);
            });
        }
        WindowEvent::Destroyed => app.state::<Backend>().stop(),
        _ => {}
    });
    tauri::async_runtime::spawn(memory_policy(window, rx, menus));
    Ok(())
}

pub fn settings_builder<'a>(
    app: &'a AppHandle,
    tab: &str,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let url = format!("index.html?view=settings&tab={tab}");
    WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App(url.into()))
        .center()
        .visible(false)
        .focused(false)
        .title("QuotaRim · Control Center")
        .inner_size(SETTINGS_SIZE.0, SETTINGS_SIZE.1)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
}

pub fn present_settings(window: &WebviewWindow) -> Reply<()> {
    let state = window.state::<Backend>();
    let requested = state.pending_tab.lock().take();
    if let Some(tab) = requested {
        let _ = window.emit("settings-tab", tab);
    }
    window
        .unminimize()
        .and_then(|_| window.show())
        .and_then(|_| window.set_focus())
        .map_err(|_| WINDOW_ERROR)
}

pub fn prepare_settings(app: &AppHandle) {
    let handle = app.clone();
    let task =
        tauri::async_runtime::spawn_blocking(move || crate::ipc::SettingsData::read(&handle));
    *app.state::<Backend>().settings_data.lock() = Some(task);
}

pub(crate) fn startup_source(argument: &str) -> Option<&'static str> {
    let name = argument.strip_prefix("--settings=")?;
    quota_rim_core::model::Source::ALL
        .iter()
        .map(|id| id.descriptor().0)
        .find(|id| *id == name)
}

pub async fn open_settings(app: AppHandle, name: &str) -> Reply<()> {
    let tab = match name {
        "display" => "display",
        "sources" => "sources",
        _ => quota_rim_core::model::Source::ALL
            .iter()
            .map(|id| id.descriptor().0)
            .find(|id| *id == name)
            .unwrap_or("themes"),
    };
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Backend>();
        *state.pending_tab.lock() = Some(tab);
        let Some(_guard) = state.settings.try_lock() else {
            return Ok(());
        };
        if let Some(w) = app.get_webview_window(SETTINGS) {
            if w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) {
                present_settings(&w)?;
            }
            Ok(())
        } else {
            // Overlap disk and system reads with WebView2 creation. Present only
            // when the frontend has laid out its requested page.
            prepare_settings(&app);
            if settings_builder(&app, tab).build().is_err() {
                state.settings_data.lock().take();
                return Err(WINDOW_ERROR);
            }
            Ok(())
        }
    })
    .await
    .map_err(|_| WINDOW_ERROR)?
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Placement {
    dock_side: DockSide,
    dock_y_ratio: f64,
    monitor: Option<String>,
}

#[cfg(windows)]
pub fn finish_drag(
    window: &WebviewWindow,
    pos: tauri::PhysicalPosition<i32>,
    size: tauri::PhysicalSize<u32>,
) {
    const HALF: u32 = 2;
    let app = window.app_handle();
    let state = app.state::<Backend>();
    let result = (|| {
        let x = pos.x.saturating_add_unsigned(size.width / HALF);
        let y = pos.y.saturating_add_unsigned(size.height / HALF);
        let monitor = window
            .monitor_from_point(x.into(), y.into())
            .ok()
            .flatten()
            .map(Ok)
            .unwrap_or_else(|| screen(window, &state.config()))?;
        let area = monitor.work_area();
        state.edit(app, |c| {
            if c.lock_position {
                return;
            }
            c.dock_side = resolve_snap_side(area.position.x, area.size.width, pos.x, size.width);
            c.dock_y_ratio = snap_ratio(
                area.position.y,
                area.size.height,
                pos.y,
                size.height,
                c.dock_y_ratio,
            );
            c.monitor = monitor.name().cloned();
        })
    })();
    state.dock.dragging.store(false, Ordering::Release);
    schedule_layout(app);
    if let Err(err) = result {
        let _ = window.emit("warning", err);
    }
    let c = state.config();
    let _ = app.emit(
        "drag-committed",
        Placement {
            dock_side: c.dock_side,
            dock_y_ratio: c.dock_y_ratio,
            monitor: c.monitor,
        },
    );
}

#[cfg(not(windows))]
mod fallback {
    use super::*;
    pub fn set_visible(w: &WebviewWindow, visible: bool) {
        let _ = if visible { w.show() } else { w.hide() };
    }

    pub fn memory(_: &WebviewWindow, _: bool) {}
    pub fn configure(w: &WebviewWindow) -> Reply<()> {
        w.set_focusable(false).map_err(|_| WINDOW_ERROR)
    }

    pub fn fullscreen() -> bool {
        false
    }

    pub fn bounds(
        w: &WebviewWindow,
        pos: tauri::PhysicalPosition<i32>,
        size: tauri::PhysicalSize<u32>,
    ) -> Reply<()> {
        w.set_size(size)
            .and_then(|_| w.set_position(pos))
            .map_err(|_| WINDOW_ERROR)
    }
}
