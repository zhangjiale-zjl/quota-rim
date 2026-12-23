//! This host is compiled only into the Rust test harness. The runner owns its desktop.
use super::*;
use quota_rim_core::locale::TimezoneInfo;
use std::{
    env,
    path::PathBuf,
    time::{Duration, Instant},
};
use windows_sys::Win32::System::{
    StationsAndDesktops::{GetThreadDesktop, GetUserObjectInformationW, UOI_NAME},
    Threading::GetCurrentThreadId,
};

const NAME_UNITS: usize = 128;
const EXIT_POLL: Duration = Duration::from_millis(75);
const MAX_LIFETIME: Duration = Duration::from_secs(120);
const RECT_EDGES: usize = 4;

// Read the real Win32 hit region, in physical pixels, from the isolated host.
#[tauri::command]
pub(crate) fn panel_region(window: tauri::WebviewWindow) -> Reply<Option<[i32; RECT_EDGES]>> {
    let region = windows::clipped_area(&window)?;
    Ok(region.map(|rect| [rect.left, rect.top, rect.right, rect.bottom]))
}

fn verify_desktop() {
    let expected = env::var("QUOTARIM_TEST_DESKTOP").unwrap();
    assert!(expected.starts_with("QuotaRimTest-"));
    let mut name = [0u16; NAME_UNITS];
    let mut bytes = 0;
    // Read the name of this actual GUI thread's desktop, not just a runner flag.
    let result = unsafe {
        let desktop = GetThreadDesktop(GetCurrentThreadId());
        GetUserObjectInformationW(
            desktop,
            UOI_NAME,
            name.as_mut_ptr().cast(),
            size_of_val(&name) as u32,
            &mut bytes,
        )
    };
    assert_ne!(result, 0);
    let end = name.iter().position(|c| *c == 0).unwrap();
    assert_eq!(String::from_utf16(&name[..end]).unwrap(), expected);
}

#[test]
#[ignore = "node tests/desktop.cjs creates the isolated Windows desktop and fixture server"]
fn run_isolated() {
    verify_desktop();
    let root = PathBuf::from(env::var_os("QUOTARIM_E2E_ROOT").unwrap())
        .canonicalize()
        .unwrap();
    assert!(
        root.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("quota-rim-e2e-")
    );
    let profile = PathBuf::from(env::var_os("WEBVIEW2_USER_DATA_FOLDER").unwrap())
        .canonicalize()
        .unwrap();
    assert!(profile.starts_with(&root));
    let _runtime = runtime().unwrap();
    let (backend, inbox) = Backend::load(
        root.join("preferences"),
        TimezoneInfo {
            identifier: Some("Asia/Shanghai".into()),
            utc_offset_minutes: 0,
        },
    )
    .unwrap();
    let app = builder(backend, inbox, |app| {
        verify_desktop();
        native_tests::verify_hud_styles(&app.get_webview_window(MAIN).unwrap())
            .map_err(std::io::Error::other)?;
        let handle = app.handle().clone();
        let file = handle.state::<Backend>().folder.join("stop");
        std::thread::spawn(move || {
            let started = Instant::now();
            while started.elapsed() < MAX_LIFETIME && !file.exists() {
                std::thread::sleep(EXIT_POLL);
            }
            let app = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                let valid = app
                    .get_webview_window(MAIN)
                    .is_some_and(|window| native_tests::verify_hud_styles(&window).is_ok());
                app.exit(i32::from(!file.exists() || !valid));
            });
        });
        Ok(())
    })
    .any_thread()
    .build(tauri::generate_context!())
    .unwrap();
    let code = app.run_return(|app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            app.state::<Backend>().stop();
        }
    });
    assert_eq!(code, 0);
}
