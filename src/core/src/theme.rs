use crate::{Result, files};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};
pub const DEFAULT_THEME_ID: &str = "liquid-glass";
pub const MAX_THEME_BYTES: usize = 16_384;
const MAX_FILES: usize = 64;
const NAME_LIMIT: usize = 128;
const ID_LIMIT: usize = 48;
const CSS_LIMIT: usize = 256;
const BLUR: u32 = 40;
const BORDER: u32 = 3;
const OPACITY: f64 = 0.12;
const SATURATION: std::ops::RangeInclusive<u32> = 100..=220;
const RADIUS: std::ops::RangeInclusive<u32> = 2..=18;
const INVALID: &str = "无效的 QuotaRimTheme v1 主题";
const IO: &str = "主题文件写入失败";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorScheme {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MaterialKind {
    LiquidGlass,
    Frosted,
    SolidMatte,
    Acrylic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BarVisualStyle {
    Smooth,
    Segmented,
    MinimalLine,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct LocalizedName {
    #[serde(rename = "zh-CN")]
    pub zh_cn: String,
    #[serde(rename = "en-US")]
    pub en_us: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialConfig {
    pub kind: MaterialKind,
    pub blur_px: u32,
    pub saturation_pct: u32,
    pub panel_opacity: f64,
    pub radius_px: u32,
    pub border_width_px: u32,
    pub specular_highlight: bool,
    pub bar_style: BarVisualStyle,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    pub panel_bg: String,
    pub panel_border: String,
    pub surface_hover: String,
    pub divider: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub track_bg: String,
    pub accent: String,
    pub healthy: String,
    pub caution: String,
    pub critical: String,
    pub shadow: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaRimTheme {
    pub schema_version: u8,
    pub id: String,
    pub name: LocalizedName,
    #[serde(default)]
    pub author: Option<String>,
    pub color_scheme: ColorScheme,
    pub material: MaterialConfig,
    pub palette: ThemePalette,
    #[serde(default)]
    pub builtin: bool,
}

pub fn default_id() -> String {
    DEFAULT_THEME_ID.to_owned()
}

pub fn valid_id(id: &str) -> bool {
    (1..=ID_LIMIT).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase() || matches!(b, b'-' | b'_'))
}

pub fn builtin_themes() -> Vec<QuotaRimTheme> {
    static PRESETS: LazyLock<Vec<QuotaRimTheme>> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../configs/themes.json"))
            .expect("内置主题格式错误")
    });
    PRESETS.clone()
}

pub fn validate_theme(t: &QuotaRimTheme) -> Result<()> {
    let m = &t.material;
    if t.schema_version != 1
        || !valid_id(&t.id)
        || m.blur_px > BLUR
        || !SATURATION.contains(&m.saturation_pct)
        || !RADIUS.contains(&m.radius_px)
        || m.border_width_px > BORDER
        || !(OPACITY..=1.).contains(&m.panel_opacity)
    {
        return Err(INVALID);
    }
    for name in [&t.name.zh_cn, &t.name.en_us] {
        if name.trim().is_empty() || name.len() > NAME_LIMIT || name.contains(char::is_control) {
            return Err(INVALID);
        }
    }
    let values = serde_json::to_value(&t.palette).map_err(|_| INVALID)?;
    for variable in values.as_object().ok_or(INVALID)?.values() {
        let css = variable.as_str().ok_or(INVALID)?;
        if css.len() > CSS_LIMIT
            || css.trim().is_empty()
            || css.to_ascii_lowercase().contains("url(")
            || !css
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b" #.,%()+-/".contains(&c))
        {
            return Err(INVALID);
        }
    }
    Ok(())
}

fn paths(dir: &Path) -> Vec<PathBuf> {
    let mut inputs: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                && e.file_type().is_ok_and(|kind| kind.is_file())
        })
        .take(MAX_FILES)
        .map(|e| e.path())
        .collect();
    inputs.sort();
    inputs
}

fn parse(raw: &[u8]) -> Result<QuotaRimTheme> {
    if raw.len() > MAX_THEME_BYTES {
        return Err(INVALID);
    }
    let mut theme: QuotaRimTheme = serde_json::from_slice(raw).map_err(|_| INVALID)?;
    theme.builtin = false;
    Ok(theme)
}

pub fn load_all_themes(dir: &Path) -> Vec<QuotaRimTheme> {
    let mut catalog = builtin_themes();
    let mut custom = std::collections::BTreeMap::new();
    for path in paths(dir) {
        let Ok(bytes) = files::read(&path, MAX_THEME_BYTES) else {
            continue;
        };
        let Ok(t) = parse(&bytes) else { continue };
        if validate_theme(&t).is_ok()
            && (path.file_stem() == Some(t.id.as_ref()) || !custom.contains_key(&t.id))
        {
            custom.insert(t.id.clone(), t);
        }
    }
    for builtin in &mut catalog {
        if let Some(t) = custom.remove(&builtin.id) {
            *builtin = t
        }
    }
    catalog.extend(custom.into_values());
    catalog
}

pub fn save_user_theme(dir: &Path, theme: &QuotaRimTheme) -> Result<()> {
    validate_theme(theme)?;
    let path = dir.join(format!("{}.json", theme.id));
    if !path.exists() && paths(dir).len() >= MAX_FILES {
        return Err("自定义主题数量已达上限");
    }
    let data = serde_json::to_vec_pretty(theme).map_err(|_| INVALID)?;
    files::replace(&path, &data, MAX_THEME_BYTES).map_err(|_| IO)
}

pub fn import_theme_json(dir: &Path, raw: &str) -> Result<QuotaRimTheme> {
    let theme = parse(raw.as_bytes())?;
    save_user_theme(dir, &theme)?;
    Ok(theme)
}
