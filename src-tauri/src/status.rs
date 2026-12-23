use crate::{Backend, Reply, menu};
use quota_rim_core::{
    config::{Config, SortMode},
    locale::Locale,
    model::*,
};
use std::collections::HashMap;
use tauri::{AppHandle, image::Image};
use tauri_plugin_notification::NotificationExt;
const NORMAL: &[u8] = include_bytes!("../icons/32x32.png");
const WARNING: &[u8] = include_bytes!("../icons/caution.png");
const DANGER: &[u8] = include_bytes!("../icons/critical.png");
const LOW: f64 = 15.;
const PRECISION: usize = 2;
const TIP_LIMIT: usize = 127;

pub fn normal_icon() -> tauri::Result<Image<'static>> {
    Image::from_bytes(NORMAL)
}

pub fn copy(text: &str) -> Reply<()> {
    #[cfg(windows)]
    {
        clipboard_win::set_clipboard_string(text).map_err(|_| "剪贴板暂时不可用")
    }

    #[cfg(not(windows))]
    {
        let _ = text;
        Err("当前系统不支持剪贴板")
    }
}

pub fn copy_summary(state: &Backend) -> Reply<()> {
    let session = state.session();
    copy(&summary(
        &session.snapshot,
        &session.config,
        state.language(),
    ))
}

pub(super) fn summary(data: &AppSnapshot, c: &Config, locale: Locale) -> String {
    let mut rows: Vec<_> = data.providers.iter().collect();
    if c.sort_mode == SortMode::Urgency {
        rows.sort_by_key(|p| std::cmp::Reverse(p.urgency()));
    }
    let mut parts = vec![];
    for p in rows {
        let name = &p.display_name;
        if let Some(api) = &p.api_balance {
            let amount = api.primary_amount;
            parts.push(match api.mode {
                BalanceMode::PrepaidWallet => {
                    format!("{name} {} {amount:.PRECISION$}", api.currency)
                }
                BalanceMode::SpendVsBudget => {
                    let budget = api
                        .budget_limit
                        .map(|b| format!("/${b:.PRECISION$}"))
                        .unwrap_or_default();
                    format!("OpenAI ${amount:.PRECISION$}{budget}")
                }
            });
        } else if let Some(w) = p
            .secondary_window
            .as_ref()
            .filter(|s| s.limit_reached)
            .or(p.short_window())
            .or(p.primary_window.as_ref())
            .or(p.secondary_window.as_ref())
        {
            let span = match w.window_seconds {
                quota_rim_core::constants::WEEK => "7d",
                quota_rim_core::constants::DAY => "1d",
                _ => "5h",
            };
            let remaining = if locale == Locale::ZhCn {
                "剩余"
            } else {
                "Left"
            };
            parts.push(format!(
                "{name} {span} {remaining} {}%",
                w.available().round()
            ));
        }
    }
    if parts.is_empty() {
        return "QuotaRim".into();
    }
    parts.join(" | ")
}

#[derive(Default)]
pub struct Status {
    alerts: HashMap<Source, Option<i64>>,
    tooltip: String,
    icon: Option<&'static [u8]>,
}

impl Status {
    pub fn message(&mut self, row: &ProviderSnapshot, locale: Locale) -> Option<String> {
        if matches!(
            row.status,
            HealthStatus::Pending | HealthStatus::AuthRequired | HealthStatus::Error
        ) {
            return None;
        }
        let window = row.short_window();
        let low = match row.kind {
            ProviderKind::ApiCredit => {
                matches!(row.status, HealthStatus::Caution | HealthStatus::Critical)
            }
            ProviderKind::Subscription => window?.available() < LOW,
        };
        let epoch = window.and_then(|w| w.reset_at);
        let text = if low {
            if self.alerts.insert(row.id, epoch) == Some(epoch) {
                return None;
            }
            if window.is_some() {
                ("5h 窗口即将耗尽", "5h window almost exhausted")
            } else {
                ("可用额度偏低", "Low balance")
            }
        } else {
            let old = *self.alerts.get(&row.id)?;
            if old.is_some() && old == epoch {
                return None;
            }
            self.alerts.remove(&row.id);
            window?;
            ("5h 窗口已重置", "5h window reset")
        };
        Some(format!(
            "{} · {}",
            row.display_name,
            if locale == Locale::ZhCn {
                text.0
            } else {
                text.1
            }
        ))
    }

    pub fn render(&mut self, app: &AppHandle, data: &AppSnapshot, c: &Config, locale: Locale) {
        let Some(tray) = app.tray_by_id(menu::ID) else {
            return;
        };
        self.alerts
            .retain(|id, _| c.notifications && c.enabled.contains(id));
        let mut icon = NORMAL;
        for row in &data.providers {
            match row.status {
                HealthStatus::Critical => icon = DANGER,
                HealthStatus::Error | HealthStatus::Caution if icon != DANGER => icon = WARNING,
                _ => {}
            }
            if c.notifications
                && let Some(text) = self.message(row, locale)
            {
                let _ = app
                    .notification()
                    .builder()
                    .title("QuotaRim")
                    .body(text)
                    .show();
            }
        }
        if self.icon.unwrap_or(NORMAL) != icon
            && let Ok(image) = Image::from_bytes(icon)
            && tray.set_icon(Some(image)).is_ok()
        {
            self.icon = Some(icon)
        }
        let raw = summary(data, c, locale);
        let tip: String = if raw == "QuotaRim" {
            raw
        } else {
            format!("QuotaRim · {raw}")
                .chars()
                .take(TIP_LIMIT)
                .collect()
        };
        if tip != self.tooltip && tray.set_tooltip(Some(&tip)).is_ok() {
            self.tooltip = tip
        }
    }
}
