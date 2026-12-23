//! One router handles tray and HUD menu actions. File I/O runs outside the menu callback.
use crate::{Backend, MAIN, Reply, desktop, services, status};
use quota_rim_core::{config::DockSide, locale::Locale, model::Source, theme};
use std::sync::atomic::Ordering;
use tauri::{
    App, AppHandle, Emitter, Manager, Wry,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

pub const ID: &str = "quota";

type Caption = (&'static str, &'static str);
type Action = (&'static str, Caption);
const TOGGLE: Action = (
    "toggle",
    ("展开/收起面板 (Alt+Shift+Q)", "Toggle Panel (Alt+Shift+Q)"),
);
const VISIBLE: Action = ("visible", ("显示/隐藏边缘胶囊", "Show/Hide Edge Rail"));
const REFRESH: Action = ("refresh", ("立即刷新", "Refresh Now"));
const SETTINGS: Action = ("settings:sources", ("设置…", "Settings…"));
const QUIT: Action = ("quit", ("退出 QuotaRim", "Quit QuotaRim"));
const STARTUP: Caption = ("随系统自启", "Launch at Login");

fn label(locale: Locale, pair: Caption) -> &'static str {
    match locale {
        Locale::ZhCn => pair.0,
        Locale::EnUs => pair.1,
    }
}

struct Items {
    regular: Vec<(MenuItem<Wry>, Caption)>,
    startup: CheckMenuItem<Wry>,
}

pub fn sync(app: &AppHandle, locale: Locale, start: bool) {
    if let Some(menu) = app.try_state::<Items>() {
        for (button, text) in &menu.regular {
            let _ = button.set_text(label(locale, *text));
        }
        let _ = menu.startup.set_text(label(locale, STARTUP));
        let _ = menu.startup.set_checked(start);
    }
    let _ = app.emit("autostart-changed", start);
}

pub(super) fn tray_menu(app: &App) -> tauri::Result<Menu<Wry>> {
    let locale = app.state::<Backend>().language();
    let menu = Menu::new(app)?;
    let startup = CheckMenuItem::with_id(
        app,
        "startup",
        label(locale, STARTUP),
        true,
        services::launch_enabled(app.handle()).unwrap_or_default(),
        None::<&str>,
    )?;
    let mut regular = vec![];
    for (id, caption) in [TOGGLE, VISIBLE, REFRESH, SETTINGS, QUIT] {
        if id == QUIT.0 {
            menu.append(&startup)?;
            menu.append(&PredefinedMenuItem::separator(app)?)?;
        }
        let item = MenuItem::with_id(app, id, label(locale, caption), true, None::<&str>)?;
        menu.append(&item)?;
        regular.push((item, caption));
    }
    app.manage(Items { regular, startup });
    Ok(menu)
}

pub fn install(app: &App) -> tauri::Result<()> {
    let menu = tray_menu(app)?;
    TrayIconBuilder::with_id(ID)
        .icon(status::normal_icon()?)
        .tooltip("QuotaRim")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|icon, e| {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                desktop::toggle(icon.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn apply(app: &AppHandle, action: &str) -> Reply<()> {
    let state = app.state::<Backend>();
    match action {
        "copy" => status::copy_summary(&state),
        "startup" => state.toggle_startup(app),
        "refresh" => state.request(true),
        "lock" => state
            .edit(app, |cfg| cfg.lock_position = !cfg.lock_position)
            .map(drop),
        "side" => state
            .edit(app, |cfg| {
                cfg.dock_side = match cfg.dock_side {
                    DockSide::Left => DockSide::Right,
                    DockSide::Right => DockSide::Left,
                };
            })
            .map(drop),
        _ => match action.split_once(':') {
            Some(("source", key)) => {
                let id = Source::ALL
                    .iter()
                    .copied()
                    .find(|s| s.descriptor().0 == key)
                    .ok_or("未知服务")?;
                state.edit(app, |cfg| cfg.toggle_source(id)).map(drop)
            }
            Some(("theme", id)) if theme::valid_id(id) => {
                if !theme::load_all_themes(&state.folder.join("themes"))
                    .iter()
                    .any(|t| t.id == id)
                {
                    return Err("主题不可用");
                }
                state
                    .edit(app, |cfg| cfg.theme_id = id.to_owned())
                    .map(drop)
            }
            _ => Err("未知菜单操作"),
        },
    }
}

pub async fn dispatch(app: &AppHandle, action: &str) -> Reply<()> {
    match action {
        "quit" => app.exit(0),
        "toggle" => desktop::toggle(app),
        "pin" => app
            .emit_to(MAIN, "tray-action", "pin")
            .map_err(|_| desktop::WINDOW_ERROR)?,
        "visible" | "hide" => {
            let state = app.state::<Backend>();
            let flag = &state.dock.hidden;
            let hide = action == "hide" || !flag.load(Ordering::Acquire);
            flag.store(hide, Ordering::Release);
            if hide {
                let _ = app.emit_to(MAIN, "tray-action", "collapse");
            }
            desktop::apply_visibility(app);
        }
        "settings:sources" => return desktop::open_settings(app.clone(), "sources").await,
        "settings:themes" => return desktop::open_settings(app.clone(), "themes").await,
        _ => {
            let app = app.clone();
            let action = action.to_owned();
            return tauri::async_runtime::spawn_blocking(move || apply(&app, &action))
                .await
                .map_err(|_| "菜单操作失败")?;
        }
    }
    Ok(())
}

pub fn on_tray_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = dispatch(&app, event.id().as_ref()).await {
            let _ = app.emit("warning", error);
        }
    });
}
