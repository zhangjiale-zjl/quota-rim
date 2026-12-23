//! Windows handles stay on their owning thread. A drag queues one position at a time.
use crate::{
    Backend, MAIN, Reply,
    desktop::{self, Dock, WINDOW_ERROR},
};
use quota_rim_core::config::Config;
use std::{
    os::windows::io::{FromRawHandle, OwnedHandle},
    ptr::{null, null_mut},
    sync::atomic::Ordering,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, POINT, RECT},
    Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgnBox, SIMPLEREGION, SetWindowRgn},
    System::Threading::{CreateEventW, GetCurrentThreadId},
    UI::{
        Input::KeyboardAndMouse::*,
        Shell::{QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
        WindowsAndMessaging::*,
    },
};

pub fn single_instance(name: &str) -> std::io::Result<Option<OwnedHandle>> {
    let key: Vec<_> = name.encode_utf16().chain([0]).collect();
    // The named kernel object exists for exactly the lifetime of the process handle.
    let raw = unsafe { CreateEventW(null(), 1, 0, key.as_ptr()) };
    if raw.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    let first = unsafe { GetLastError() } != ERROR_ALREADY_EXISTS;
    let owner = unsafe { OwnedHandle::from_raw_handle(raw) };
    Ok(first.then_some(owner))
}

fn hwnd(w: &WebviewWindow) -> Reply<HWND> {
    w.hwnd().map(|h| h.0).map_err(|_| WINDOW_ERROR)
}

pub fn configure(w: &WebviewWindow) -> Reply<()> {
    const FRAME: u32 = WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
    const EDGES: u32 = WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_DLGMODALFRAME;
    const TOOL: u32 = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    const REFRESH: u32 = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
    let h = hwnd(w)?;
    // Tao's undecorated top-level windows still have a caption and window edge.
    // SetWindowRgn can repaint that frame behind the transparent rail margins.
    unsafe {
        let style = (GetWindowLongW(h, GWL_STYLE) as u32 & !FRAME) | WS_POPUP;
        let extended = (GetWindowLongW(h, GWL_EXSTYLE) as u32 & !(EDGES | WS_EX_APPWINDOW)) | TOOL;
        SetWindowLongW(h, GWL_STYLE, style as i32);
        SetWindowLongW(h, GWL_EXSTYLE, extended as i32);
        if SetWindowPos(h, null_mut(), 0, 0, 0, 0, REFRESH) == 0
            || GetWindowLongW(h, GWL_STYLE) as u32 & (FRAME | WS_POPUP) != WS_POPUP
            || GetWindowLongW(h, GWL_EXSTYLE) as u32 & (EDGES | TOOL) != TOOL
        {
            return Err(WINDOW_ERROR);
        }
    }
    Ok(())
}

pub fn set_visible(w: &WebviewWindow, visible: bool) {
    // Use the same native path in both directions to preserve the HUD's frame styles.
    if let Ok(h) = hwnd(w) {
        unsafe {
            ShowWindow(h, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
}

pub fn fullscreen() -> bool {
    let mut mode = 0;
    let hr = unsafe { SHQueryUserNotificationState(&mut mode) };
    hr >= 0 && (mode == QUNS_BUSY || mode == QUNS_RUNNING_D3D_FULL_SCREEN)
}

pub fn memory(w: &WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows_core::Interface;
    let level = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    let _ = w.with_webview(move |view| unsafe {
        let Ok(api) = view
            .controller()
            .CoreWebView2()
            .and_then(|core| core.cast::<ICoreWebView2_19>())
        else {
            return;
        };
        let _ = api.SetMemoryUsageTargetLevel(level);
    });
}

fn move_to(
    w: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: Option<PhysicalSize<u32>>,
) -> Reply<()> {
    let mut flags = SWP_NOACTIVATE | SWP_NOZORDER;
    if size.is_none() {
        flags |= SWP_NOSIZE
    }
    let dims = size.unwrap_or_default();
    let handle = hwnd(w)?;
    let ok = unsafe {
        SetWindowPos(
            handle,
            null_mut(),
            pos.x,
            pos.y,
            dims.width as i32,
            dims.height as i32,
            flags,
        )
    };
    (ok != 0).then_some(()).ok_or(WINDOW_ERROR)
}

pub fn bounds(w: &WebviewWindow, pos: PhysicalPosition<i32>, size: PhysicalSize<u32>) -> Reply<()> {
    move_to(w, pos, Some(size))
}

pub fn set_region(w: &WebviewWindow, open: bool, config: &Config) -> Reply<()> {
    let handle = hwnd(w)?;
    // Clip both painting and input. Transparent space around a fitted drawer
    // must pass clicks through to the application underneath.
    let clip = if !open {
        Some(crate::window_dock::rail_bounds(
            w.inner_size().map_err(|_| WINDOW_ERROR)?,
            w.scale_factor().map_err(|_| WINDOW_ERROR)?,
            config.dock_side,
            config.dock_y_ratio,
        ))
    } else if let Some(height) = w.state::<Backend>().dock.drawer_height(config.display_mode) {
        let surface = w.inner_size().map_err(|_| WINDOW_ERROR)?;
        let bounds = crate::window_dock::drawer_bounds(
            surface,
            w.scale_factor().map_err(|_| WINDOW_ERROR)?,
            config.dock_y_ratio,
            height,
        );
        (bounds.1 != surface).then_some(bounds)
    } else {
        None
    };
    let region = if let Some((at, size)) = clip {
        let region = unsafe {
            CreateRectRgn(
                at.x,
                at.y,
                at.x + size.width as i32,
                at.y + size.height as i32,
            )
        };
        if region.is_null() {
            return Err(WINDOW_ERROR);
        }
        region
    } else {
        null_mut()
    };
    if unsafe { SetWindowRgn(handle, region, 1) } == 0 {
        // Only a successful call transfers ownership to Windows.
        if !region.is_null() {
            unsafe {
                DeleteObject(region);
            }
        }
        return Err(WINDOW_ERROR);
    }
    Ok(())
}

pub(crate) fn clipped_area(w: &WebviewWindow) -> Reply<Option<RECT>> {
    let mut rect = RECT::default();
    let handle = hwnd(w)?;
    let kind = unsafe { GetWindowRgnBox(handle, &mut rect) };
    Ok((kind == SIMPLEREGION).then_some(rect))
}

fn pointer() -> Reply<PhysicalPosition<i32>> {
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) } == 0 {
        return Err(WINDOW_ERROR);
    }
    Ok(PhysicalPosition::new(p.x, p.y))
}

const TICK: Duration = Duration::from_millis(8);
const MAX_DRAG: Duration = Duration::from_secs(30);
const MENU_POLL: Duration = Duration::from_millis(24);

fn pressed(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(key.into()) < 0 }
}

fn outside_window(handle: HWND) -> bool {
    let mut rect = RECT::default();
    let Ok(p) = pointer() else { return false };
    (unsafe { GetWindowRect(handle, &mut rect) != 0 })
        && (p.x < rect.left || p.x >= rect.right || p.y < rect.top || p.y >= rect.bottom)
}

pub fn watch_context_menu(window: &WebviewWindow, mut open: tokio::sync::watch::Receiver<bool>) {
    let Ok(handle) = hwnd(window) else { return };
    let address = handle as isize;
    let app = window.app_handle().clone();
    // Ignore the press that opened the menu, and drags that started inside it.
    let buttons = || [pressed(VK_LBUTTON), pressed(VK_RBUTTON)];
    let mut previous = buttons();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::select! {
                biased;
                _ = open.changed() => return,
                _ = tokio::time::sleep(MENU_POLL) => {}
            }
            let current = buttons();
            let down = current.iter().zip(previous).any(|(&now, was)| now && !was);
            previous = current;
            let reason = if pressed(VK_ESCAPE) {
                "escape"
            } else if down && outside_window(address as HWND) {
                "outside"
            } else {
                continue;
            };
            if matches!(open.has_changed(), Ok(false)) {
                let _ = app.emit_to(MAIN, "close-context-menu", reason);
            }
            return;
        }
    });
}

async fn drag_step(w: &WebviewWindow, p: PhysicalPosition<i32>) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let target = w.clone();
    let sent = w.run_on_main_thread(move || {
        let _ = tx.send(move_to(&target, p, None));
    });
    sent.is_ok() && matches!(rx.await, Ok(Ok(())))
}

pub fn drag(w: WebviewWindow) -> Reply<bool> {
    let backend = w.state::<Backend>();
    if w.label() != MAIN || backend.dock.menu_open() || backend.config().lock_position {
        return Ok(false);
    }
    let first = pointer()?;
    let origin = w.outer_position().map_err(|_| WINDOW_ERROR)?;
    let size = w.outer_size().map_err(|_| WINDOW_ERROR)?;
    let clip = clipped_area(&w)?;
    if backend.dock.dragging.swap(true, Ordering::AcqRel) {
        return Ok(false);
    }
    tauri::async_runtime::spawn(async move {
        let mut pos = origin;
        let deadline = tokio::time::Instant::now() + MAX_DRAG;
        while tokio::time::Instant::now() < deadline && pressed(VK_LBUTTON) {
            let Ok(current) = pointer() else { break };
            let new = PhysicalPosition::new(
                origin.x + current.x - first.x,
                origin.y + current.y - first.y,
            );
            if new != pos {
                if !drag_step(&w, new).await {
                    break;
                }
                pos = new;
            }
            tokio::time::sleep(TICK).await;
        }
        // Snap the visible strip, not the off-edge portion of its host.
        let size = if let Some(rect) = clip {
            pos.x += rect.left;
            pos.y += rect.top;
            PhysicalSize::new(
                (rect.right - rect.left) as u32,
                (rect.bottom - rect.top) as u32,
            )
        } else {
            w.outer_size().unwrap_or(size)
        };
        desktop::finish_drag(&w, pos, size);
    });
    Ok(true)
}

const HOTKEY: i32 = 1;
const Q: u32 = b'Q' as u32;

pub fn sync_shortcut(dock: &Dock, exit: bool) {
    let thread = dock.key_thread.load(Ordering::Acquire);
    if thread != 0 {
        let message = if exit { WM_QUIT } else { WM_APP };
        unsafe {
            PostThreadMessageW(thread, message, 0, 0);
        }
    }
}

fn register(enable: bool) -> bool {
    if enable {
        unsafe { RegisterHotKey(null_mut(), HOTKEY, MOD_SHIFT | MOD_ALT | MOD_NOREPEAT, Q) != 0 }
    } else {
        unsafe { UnregisterHotKey(null_mut(), HOTKEY) == 0 }
    }
}

pub fn listen(app: AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<Backend>();
        let dock = &state.dock;
        let mut message = MSG::default();
        unsafe {
            PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE);
        }
        dock.key_thread
            .store(unsafe { GetCurrentThreadId() }, Ordering::Release);
        let mut active = false;
        loop {
            if dock.closed.load(Ordering::Acquire) {
                break;
            }
            let requested = state.config().shortcut_enabled;
            if requested != active {
                active = register(requested);
                if requested != active {
                    let _ = app.emit("warning", "Alt+Shift+Q 注册失败，请检查快捷键占用");
                }
            }
            if unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } <= 0 {
                break;
            }
            match message.message {
                WM_HOTKEY if active && message.wParam == HOTKEY as usize => desktop::toggle(&app),
                WM_APP => continue,
                _ => unsafe {
                    DispatchMessageW(&message);
                },
            }
        }
        dock.key_thread.store(0, Ordering::Release);
        if active {
            register(false);
        }
    });
}
