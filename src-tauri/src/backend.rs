use crate::services::{KeyringVault, launch_enabled, set_launch};
use crate::{
    Reply, desktop,
    desktop::Dock,
    menu,
    polling::{Demand, Inbox, Plan},
};
use parking_lot::{Mutex, RwLock};
use quota_rim_core::{
    config::{Config, CredentialSource},
    locale::{Locale, TimezoneInfo, resolve_locale},
    model::{AppSnapshot, Source},
    vault::{self, SecretVault},
};
use std::{path::PathBuf, sync::Arc};
use tauri::{AppHandle, Emitter};
use tokio::sync::{Notify, watch};
const BUSY: &str = "正在保存设置，请稍后再试";

#[derive(Clone)]
pub struct Session {
    pub config: Config,
    pub snapshot: AppSnapshot,
    pub warning: Option<&'static str>,
}

pub struct Backend {
    pub folder: PathBuf,
    pub timezone: TimezoneInfo,
    pub dock: Dock,
    pub ready: Notify,
    pub settings: Mutex<()>,
    pub linking: crate::connection::Connections,
    pub settings_data: Mutex<Option<tauri::async_runtime::JoinHandle<crate::ipc::SettingsData>>>,
    pub pending_tab: Mutex<Option<&'static str>>,
    pub themes: Mutex<()>,
    writer: Mutex<()>,
    session: RwLock<Session>,
    desired: watch::Sender<Demand>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Changes {
    config: Config,
    autostart: bool,
    deepseek_key: Option<String>,
    openai_key: Option<String>,
}

impl Backend {
    pub fn load(folder: PathBuf, timezone: TimezoneInfo) -> Reply<(Self, Inbox)> {
        let (mut config, warning) = match Config::load(&folder.join("config.toml")) {
            Ok(c) => (c, None),
            Err(e) => (
                Config {
                    enabled: Vec::new(),
                    ..Default::default()
                },
                Some(e),
            ),
        };
        let warning = warning.or_else(|| migrate_selection(&mut config, &KeyringVault));
        let plan = Plan::prepare(&config)?;
        let snapshot = plan.engine().snapshot().clone();
        let (desired, inbox) = watch::channel(Demand::initial(plan));
        let state = Self {
            folder,
            timezone,
            desired,
            session: RwLock::new(Session {
                config,
                snapshot,
                warning,
            }),
            writer: Mutex::new(()),
            themes: Mutex::new(()),
            settings: Mutex::new(()),
            linking: Default::default(),
            settings_data: Mutex::new(None),
            pending_tab: Mutex::new(None),
            dock: Dock::default(),
            ready: Notify::new(),
        };
        Ok((state, inbox))
    }

    pub fn session(&self) -> Session {
        self.session.read().clone()
    }

    pub fn config(&self) -> Config {
        self.session.read().config.clone()
    }

    pub fn language(&self) -> Locale {
        resolve_locale(self.session.read().config.language, &self.timezone)
    }

    pub fn accept(&self, plan: &Arc<Plan>, data: &AppSnapshot) -> Option<(Config, Locale)> {
        let mut s = self.session.write();
        if !Arc::ptr_eq(plan, &self.desired.borrow().plan) {
            return None;
        }
        s.snapshot = data.clone();
        Some((
            s.config.clone(),
            resolve_locale(s.config.language, &self.timezone),
        ))
    }

    pub fn request(&self, manual: bool) -> Reply<()> {
        if self.desired.is_closed() {
            return Err("采集服务不可用");
        }
        self.desired.send_modify(|request| {
            if manual {
                request.refresh()
            }
        });
        Ok(())
    }

    pub fn stop(&self) {
        self.linking.cancel();
        self.desired.send_modify(|v| v.stopped = true);
        self.ready.notify_one();
        self.dock.shutdown();
    }

    fn commit(&self, app: &AppHandle, config: Config, plan: Option<Arc<Plan>>) {
        {
            let mut s = self.session.write();
            s.config = config.clone();
            s.warning = None;
            if let Some(plan) = plan {
                s.snapshot = plan.engine().snapshot().clone();
                self.desired.send_modify(|d| {
                    d.plan = plan;
                    d.refresh()
                });
            }
        }
        let _ = app.emit("config-changed", &config);
        desktop::schedule_layout(app);
    }

    pub fn edit(&self, app: &AppHandle, apply: impl FnOnce(&mut Config)) -> Reply<Config> {
        let _exclusive = self.writer.try_lock().ok_or(BUSY)?;
        let Session {
            mut config,
            warning,
            ..
        } = self.session();
        if let Some(err) = warning {
            return Err(err);
        }
        let previous = config.enabled.clone();
        apply(&mut config);
        config.normalize();
        let plan = (config.enabled != previous)
            .then(|| Plan::prepare(&config))
            .transpose()?;
        config.save(&self.folder.join("config.toml"))?;
        self.commit(app, config.clone(), plan);
        Ok(config)
    }

    pub fn save(&self, app: &AppHandle, changes: Changes) -> Reply<()> {
        let _exclusive = self.writer.try_lock().ok_or(BUSY)?;
        let mut config = changes.config;
        config.explicit_sources = true;
        config.normalize();
        config.validate()?;
        let secrets = [
            (Source::Deepseek, changes.deepseek_key.as_deref()),
            (Source::OpenaiApi, changes.openai_key.as_deref()),
        ];
        if secrets.iter().any(|(id, change)| {
            change.is_some() && config.api_auth_for(*id).source == CredentialSource::Env
        }) {
            return Err("环境变量模式仅支持填写变量名");
        }
        let secrets = secrets.map(|(id, value)| (id.descriptor().0, value));
        let plan = Plan::prepare(&config)?;
        let before = launch_enabled(app)?;
        vault::transaction(&KeyringVault, &secrets, || {
            let changed = changes.autostart != before;
            if changed {
                set_launch(app, changes.autostart)?
            }
            let outcome = config.save(&self.folder.join("config.toml"));
            if outcome.is_err() && changed {
                set_launch(app, before)?
            }
            outcome
        })?;
        self.commit(app, config, Some(plan));
        let locale = self.language();
        menu::sync(app, locale, changes.autostart);
        let _ = app.emit("locale-changed", locale);
        self.dock.preferences_changed();
        Ok(())
    }

    pub fn toggle_startup(&self, app: &AppHandle) -> Reply<()> {
        let _exclusive = self.writer.try_lock().ok_or(BUSY)?;
        let enabled = launch_enabled(app)?;
        let result = set_launch(app, !enabled);
        menu::sync(
            app,
            self.language(),
            if result.is_ok() { !enabled } else { enabled },
        );
        result
    }
}

// An unversioned enabled list also contains the installation defaults. Only
// explicit paths and credentials configured in QuotaRim establish membership.
pub(crate) fn migrate_selection(
    config: &mut Config,
    vault: &dyn SecretVault,
) -> Option<&'static str> {
    if config.explicit_sources {
        return None;
    }
    let mut warning = None;
    config.enabled.retain(|id| match id {
        Source::Gpt => config
            .codex_path
            .as_ref()
            .is_some_and(|p| !p.as_os_str().is_empty()),
        Source::Agy => config
            .agy_path
            .as_ref()
            .is_some_and(|p| !p.as_os_str().is_empty()),
        Source::Deepseek | Source::OpenaiApi => {
            if config
                .api_auth
                .get(id)
                .is_some_and(|auth| auth.source == CredentialSource::Env)
            {
                return true;
            }
            match vault.read(id.descriptor().0) {
                Ok(value) => value.is_some_and(|key| !key.trim().is_empty()),
                Err(message) => {
                    warning = Some(message);
                    false
                }
            }
        }
    });
    config.explicit_sources = true;
    warning
}
