use crate::{Result, constants::*, files, locale::LanguagePreference, model::Source, theme};
use reqwest::{Client, Proxy, Url};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::ErrorKind,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DockSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DisplayMode {
    #[default]
    Minimal,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SortMode {
    #[default]
    Custom,
    Urgency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CredentialSource {
    #[default]
    Vault,
    Env,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CodexAccount {
    #[default]
    Local,
    Separate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApiAuthPreference {
    #[serde(default)]
    pub source: CredentialSource,
    #[serde(default)]
    pub env_var: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    pub dock_side: DockSide,
    pub dock_y_ratio: f64,
    pub monitor: Option<String>,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub full_panel_height: Option<u32>,
    #[serde(default = "theme::default_id")]
    pub theme_id: String,
    #[serde(default)]
    pub language: LanguagePreference,
    pub poll_seconds: u64,
    pub api_poll_seconds: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub api_auth: BTreeMap<Source, ApiAuthPreference>,
    pub proxy_url: Option<String>,
    pub hide_fullscreen: bool,
    pub notifications: bool,
    #[serde(default)]
    pub lock_position: bool,
    #[serde(default = "shortcut_default")]
    pub shortcut_enabled: bool,
    pub deepseek_warning: f64,
    pub deepseek_critical: f64,
    pub openai_monthly_budget_usd: Option<f64>,
    #[serde(default)]
    pub codex_account: CodexAccount,
    pub codex_path: Option<PathBuf>,
    pub agy_path: Option<PathBuf>,
    #[serde(default)]
    pub explicit_sources: bool,
    pub enabled: Vec<Source>,
    #[serde(default)]
    pub provider_order: Vec<Source>,
    #[serde(default)]
    pub sort_mode: SortMode,
}

fn shortcut_default() -> bool {
    true
}

const LIMIT: usize = 65_536;
const MAX_ENV_NAME: usize = 128;
const INVALID: &str = "配置文件无效，请检查 config.toml";
const BAD_PROXY: &str = "代理地址只支持无账号、密码、路径和查询参数的 HTTP(S) 地址";

impl Default for Config {
    fn default() -> Self {
        toml::from_str(include_str!("../../../configs/default_config.toml"))
            .expect("配置模板格式错误")
    }
}

pub fn directory() -> Result<PathBuf> {
    let base = directories::BaseDirs::new().ok_or("找不到应用数据目录")?;
    Ok(base.config_dir().join(SERVICE))
}

pub fn valid_env_var(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= MAX_ENV_NAME
        && bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn normalize_order(order: &[Source]) -> Vec<Source> {
    let mut ids = Vec::new();
    for &id in order.iter().chain(Source::ALL) {
        if !ids.contains(&id) {
            ids.push(id)
        }
        if ids.len() == Source::ALL.len() {
            break;
        }
    }
    ids
}

// Remove only known retired IDs. A typo or unrelated incompatible field must still
// fail validation without rewriting the user's preferences.
fn remove_retired_sources(table: &mut toml::Table) -> bool {
    const RETIRED: &[&str] = &["gemini", "gemini_web"];
    let mut changed = table.remove("geminiPath").is_some();
    for key in ["enabled", "providerOrder"] {
        if let Some(items) = table.get_mut(key).and_then(toml::Value::as_array_mut) {
            let before = items.len();
            items.retain(|v| !v.as_str().is_some_and(|s| RETIRED.contains(&s)));
            changed |= before != items.len();
        }
    }
    if let Some(auth) = table.get_mut("apiAuth").and_then(toml::Value::as_table_mut) {
        for id in RETIRED {
            changed |= auth.remove(*id).is_some();
        }
    }
    changed
}

impl Config {
    pub fn api_auth_for(&self, id: Source) -> ApiAuthPreference {
        self.api_auth.get(&id).cloned().unwrap_or_default()
    }

    pub fn ordered_enabled(&self) -> Vec<Source> {
        normalize_order(&self.provider_order)
            .into_iter()
            .filter(|id| self.enabled.contains(id))
            .collect()
    }

    pub fn toggle_source(&mut self, id: Source) {
        self.explicit_sources = true;
        if self.enabled.contains(&id) {
            self.enabled.retain(|item| *item != id);
        } else {
            self.enabled.push(id);
            self.enabled = self.ordered_enabled();
        }
    }

    pub fn normalize(&mut self) {
        if let Some(height) = &mut self.full_panel_height {
            *height = (*height).clamp(MIN_PANEL_HEIGHT, MAX_PANEL_HEIGHT);
        }
        self.provider_order = normalize_order(&self.provider_order);
        self.enabled = self.ordered_enabled();
        if self.codex_path.is_some() {
            self.codex_account = CodexAccount::Local;
        }
        for auth in self.api_auth.values_mut() {
            auth.env_var = auth
                .env_var
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned);
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        let bytes = match files::read(path, LIMIT) {
            Ok(v) => v,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(_) => return Err("无法读取 config.toml，请检查文件大小和权限"),
        };
        let mut table: toml::Table = toml::from_slice(&bytes).map_err(|_| INVALID)?;
        let migrated = remove_retired_sources(&mut table);
        let mut prefs: Self = table.try_into().map_err(|_| INVALID)?;
        prefs.normalize();
        prefs.validate()?;
        if migrated {
            prefs.save(path)?;
        }
        Ok(prefs)
    }

    pub fn validate(&self) -> Result<()> {
        for (id, auth) in &self.api_auth {
            if !id.is_api() {
                return Err("仅 API 服务支持设置凭据来源");
            }
            match auth.env_var.as_deref() {
                None if auth.source == CredentialSource::Env => return Err("请填写环境变量名"),
                Some(name) if !valid_env_var(name) => {
                    return Err(
                        "环境变量名限 1 到 128 个英文字母、数字或下划线，不能以数字开头，请勿填写密钥明文",
                    );
                }
                _ => {}
            }
        }
        if !theme::valid_id(&self.theme_id) || !(0.0..=1.0).contains(&self.dock_y_ratio) {
            return Err(INVALID);
        }
        if ![self.poll_seconds, self.api_poll_seconds]
            .into_iter()
            .all(|s| (MIN_INTERVAL..=MAX_INTERVAL).contains(&s))
        {
            return Err("刷新周期须为 1 到 1440 分钟");
        }
        if !self.deepseek_warning.is_finite()
            || !(0.0..=self.deepseek_warning).contains(&self.deepseek_critical)
            || self
                .openai_monthly_budget_usd
                .is_some_and(|v| !(v.is_finite() && v > 0.))
        {
            return Err("请检查预算与预警阈值");
        }
        if let Some(proxy) = &self.proxy_url {
            let url = Url::parse(proxy).map_err(|_| BAD_PROXY)?;
            if !matches!(url.scheme(), "http" | "https")
                || !url.has_host()
                || url.path() != "/"
                || url.query().is_some()
                || url.fragment().is_some()
                || url.password().is_some()
                || !url.username().is_empty()
            {
                return Err(BAD_PROXY);
            }
        }
        Ok(())
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let mut prefs = self.clone();
        prefs.normalize();
        prefs.validate()?;
        let raw = toml::to_string_pretty(&prefs).map_err(|_| INVALID)?;
        files::replace(path, raw.as_bytes(), LIMIT).map_err(|_| "无法写入 config.toml")
    }

    pub fn client(&self) -> Result<Client> {
        let mut http = Client::builder()
            .timeout(PROVIDER_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none());
        if let Some(proxy) = &self.proxy_url {
            http = http.proxy(Proxy::all(proxy).map_err(|_| BAD_PROXY)?)
        }
        http.build().map_err(|_| "网络客户端初始化失败")
    }
}
