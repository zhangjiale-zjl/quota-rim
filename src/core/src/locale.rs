use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LanguagePreference {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

#[derive(Debug, Clone)]
pub struct TimezoneInfo {
    pub identifier: Option<String>,
    pub utc_offset_minutes: i32,
}

const MINUTES: i32 = 60;
const CHINA_OFFSET: i32 = 8 * MINUTES;

impl TimezoneInfo {
    pub fn display_label(&self) -> String {
        if let Some(id) = self.identifier.as_deref().filter(|id| !id.is_empty()) {
            return id.to_owned();
        }
        let offset = self.utc_offset_minutes;
        let sign = if offset < 0 { '-' } else { '+' };
        let offset = offset.abs();
        format!("UTC{sign}{}:{:02}", offset / MINUTES, offset % MINUTES)
    }
}

pub fn resolve_locale(pref: LanguagePreference, system: &TimezoneInfo) -> Locale {
    const ZONES: &[&str] = &[
        "Asia/Shanghai",
        "Asia/Chongqing",
        "Asia/Harbin",
        "Asia/Urumqi",
        "Asia/Hong_Kong",
        "Asia/Macau",
        "Asia/Taipei",
        "China Standard Time",
        "Taipei Standard Time",
        "Hong Kong Standard Time",
        "Macau Standard Time",
        "中国标准时间",
        "台北标准时间",
        "香港标准时间",
    ];
    let chinese = match pref {
        LanguagePreference::ZhCn => true,
        LanguagePreference::EnUs => false,
        LanguagePreference::Auto => system
            .identifier
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map_or(system.utc_offset_minutes == CHINA_OFFSET, |id| {
                ZONES.iter().any(|zone| zone.eq_ignore_ascii_case(id))
            }),
    };
    if chinese { Locale::ZhCn } else { Locale::EnUs }
}

pub fn detect_system_timezone() -> TimezoneInfo {
    #[cfg(windows)]
    let identifier = {
        use windows_sys::Win32::System::Time::{
            DYNAMIC_TIME_ZONE_INFORMATION, GetDynamicTimeZoneInformation,
        };
        let mut zone = DYNAMIC_TIME_ZONE_INFORMATION::default();
        if unsafe { GetDynamicTimeZoneInformation(&mut zone) } == u32::MAX {
            None
        } else {
            [&zone.TimeZoneKeyName[..], &zone.StandardName[..]]
                .into_iter()
                .find_map(|v| {
                    let s = String::from_utf16_lossy(v.split(|n| *n == 0).next()?);
                    (!s.is_empty()).then_some(s)
                })
        }
    };
    #[cfg(not(windows))]
    let identifier = std::env::var("TZ").ok();
    TimezoneInfo {
        identifier,
        utc_offset_minutes: chrono::Local::now().offset().local_minus_utc() / MINUTES,
    }
}
