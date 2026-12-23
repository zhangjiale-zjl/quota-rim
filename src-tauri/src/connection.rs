//! User-initiated account operations are separate from background quota refreshes.
use crate::{Backend, Reply, SETTINGS, services};
use parking_lot::Mutex;
use quota_rim_core::{
    config::CodexAccount, constants::PROVIDER_TIMEOUT, model::Source, providers::QuotaProvider,
};
use serde::Deserialize;
use std::{path::PathBuf, sync::Arc, time::Duration};
use tauri::{Manager, WebviewWindow};
use tokio::sync::Notify;

#[cfg(not(test))]
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);
#[cfg(test)]
const LOGIN_TIMEOUT: Duration = Duration::from_secs(3);
const DENIED: &str = "connection_denied";

#[derive(Default)]
pub struct Connections(Mutex<Option<Arc<Notify>>>);

impl Connections {
    fn start(&self) -> Reply<Arc<Notify>> {
        let mut active = self.0.lock();
        if active.is_some() {
            return Err("connection_busy");
        }
        let signal = Arc::new(Notify::new());
        *active = Some(signal.clone());
        Ok(signal)
    }

    pub fn cancel(&self) {
        if let Some(signal) = self.0.lock().take() {
            signal.notify_one();
        }
    }

    fn finish(&self, signal: &Arc<Notify>) {
        let mut active = self.0.lock();
        if active
            .as_ref()
            .is_some_and(|task| Arc::ptr_eq(task, signal))
        {
            active.take();
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Local,
    Login,
    Test,
}

async fn connect(id: Source, action: Action, path: Option<PathBuf>) -> Reply<Option<String>> {
    match (id, action) {
        (Source::Gpt, Action::Local) => services::codex(CodexAccount::Local)
            .connect(None)
            .await
            .map_err(|e| e.code),
        (Source::Gpt, Action::Login) => services::codex(CodexAccount::Separate)
            .connect(Some(services::open_official_page))
            .await
            .map_err(|e| e.code),
        (Source::Agy, Action::Test) => services::agy(path)?
            .fetch()
            .await
            .map(|_| None)
            .map_err(|e| e.code),
        (Source::Agy, Action::Login | Action::Local) => services::agy(path)?
            .connect(matches!(action, Action::Login))
            .await
            .map(|_| None)
            .map_err(|e| e.code),
        _ => Err(DENIED),
    }
}

#[tauri::command]
pub async fn connect_subscription(
    window: WebviewWindow,
    id: Source,
    action: Action,
    path: Option<PathBuf>,
) -> Reply<Option<String>> {
    if window.label() != SETTINGS || (id != Source::Agy && path.is_some()) {
        return Err(DENIED);
    }
    let state = window.state::<Backend>();
    let signal = state.linking.start()?;
    let timeout = match action {
        Action::Login => LOGIN_TIMEOUT,
        _ => PROVIDER_TIMEOUT,
    };
    let result = tokio::select! {
        biased;
        _ = signal.notified() => Err("connection_cancelled"),
        response = tokio::time::timeout(timeout, connect(id, action, path)) => {
            response.unwrap_or(Err("connection_timeout"))
        }
    };
    state.linking.finish(&signal);
    result
}

#[tauri::command]
pub fn cancel_connection(window: WebviewWindow) -> Reply<()> {
    if window.label() != SETTINGS {
        return Err(DENIED);
    }
    window.state::<Backend>().linking.cancel();
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfficialPage {
    CodexInstall,
    AgyInstall,
}

#[tauri::command]
pub async fn open_subscription_page(window: WebviewWindow, page: OfficialPage) -> Reply<()> {
    if window.label() != SETTINGS {
        return Err(DENIED);
    }
    let url = match page {
        OfficialPage::CodexInstall => "https://learn.chatgpt.com/docs/cli",
        OfficialPage::AgyInstall => "https://antigravity.google/docs/getting-started/?tab=cli",
    };
    tauri::async_runtime::spawn_blocking(move || services::open_official_page(url))
        .await
        .map_err(|_| "login_browser")?
        .then_some(())
        .ok_or("login_browser")
}
