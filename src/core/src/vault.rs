use crate::{
    Result,
    config::{ApiAuthPreference, Config, CredentialSource, valid_env_var},
    constants::*,
    model::Source,
};
use keyring::{Entry, Error};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const UNAVAILABLE: &str = "Windows 凭据管理器不可用";
const VISIBLE: usize = 4;

pub trait EnvReader: Send + Sync {
    fn read(&self, name: &str) -> Option<String>;
}

pub struct SystemEnv;

fn nonempty(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(if trimmed.len() == value.len() {
        value
    } else {
        trimmed.to_owned()
    })
}

impl EnvReader for SystemEnv {
    fn read(&self, name: &str) -> Option<String> {
        if !valid_env_var(name) {
            return None;
        }
        let value = std::env::var(name).ok().and_then(nonempty);
        #[cfg(windows)]
        let value = value.or_else(|| registry_env(name));
        value
    }
}

#[cfg(windows)]
fn registry_env(name: &str) -> Option<String> {
    use windows_sys::Win32::{
        Foundation::ERROR_SUCCESS,
        System::Registry::{
            HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
            RegGetValueW,
        },
    };
    const MAX_UNITS: usize = 32_768;
    const MACHINE_ENV: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut buffer = vec![0u16; MAX_UNITS];
    for (root, path) in [
        (HKEY_CURRENT_USER, "Environment"),
        (HKEY_LOCAL_MACHINE, MACHINE_ENV),
    ] {
        let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let mut bytes = size_of_val(buffer.as_slice()) as u32;
        // Both names are NUL-terminated. The byte capacity covers the live UTF-16 buffer.
        let result = unsafe {
            RegGetValueW(
                root,
                path.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if result != ERROR_SUCCESS || !(bytes as usize).is_multiple_of(size_of::<u16>()) {
            continue;
        }
        // Expanded strings can end before the reported byte count.
        let units = &buffer[..bytes as usize / size_of::<u16>()];
        if let Some(end) = units.iter().position(|&unit| unit == 0)
            && let Some(value) = String::from_utf16(&units[..end]).ok().and_then(nonempty)
        {
            return Some(value);
        }
    }
    None
}

pub(crate) fn env_value(env: &dyn EnvReader, auth: &ApiAuthPreference) -> Option<String> {
    env.read(auth.env_var.as_deref()?).and_then(nonempty)
}

pub trait SecretVault: Send + Sync {
    fn read(&self, name: &str) -> Result<Option<String>>;
    fn write(&self, name: &str, value: &str) -> Result<()>;
}

pub struct KeyringVault;
fn optional<T>(outcome: keyring::Result<T>) -> Result<Option<T>> {
    match outcome {
        Ok(v) => Ok(Some(v)),
        Err(Error::NoEntry) => Ok(None),
        Err(_) => Err(UNAVAILABLE),
    }
}

impl SecretVault for KeyringVault {
    fn read(&self, name: &str) -> Result<Option<String>> {
        optional(
            Entry::new(SERVICE, name)
                .map_err(|_| UNAVAILABLE)?
                .get_password(),
        )
    }

    fn write(&self, name: &str, value: &str) -> Result<()> {
        let entry = Entry::new(SERVICE, name).map_err(|_| UNAVAILABLE)?;
        if value.is_empty() {
            return optional(entry.delete_credential()).map(drop);
        }
        if value.len() <= VISIBLE || !value.bytes().all(|c| c.is_ascii_graphic()) {
            return Err("密钥长度或字符无效");
        }
        entry.set_password(value).map_err(|_| UNAVAILABLE)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub has_deepseek_key: bool,
    pub has_openai_key: bool,
    pub deepseek_mask: Option<String>,
    pub openai_mask: Option<String>,
    pub env_masks: BTreeMap<Source, String>,
}

fn mask(value: String) -> String {
    let tail = value
        .char_indices()
        .rev()
        .nth(VISIBLE)
        .map(|(start, c)| &value[start + c.len_utf8()..])
        .unwrap_or_default();
    format!("••••{tail}")
}

pub fn env_masks(env: &dyn EnvReader, config: &Config) -> BTreeMap<Source, String> {
    config
        .api_auth
        .iter()
        .filter(|(_, auth)| auth.source == CredentialSource::Env)
        .filter_map(|(&id, auth)| Some((id, mask(env_value(env, auth)?))))
        .collect()
}

pub fn vault_mask(vault: &dyn SecretVault, id: Source) -> Result<Option<String>> {
    if !id.is_api() {
        return Err("仅 API 服务支持凭据管理器");
    }
    vault.read(id.descriptor().0).map(|value| value.map(mask))
}

pub fn status(vault: &dyn SecretVault, env: &dyn EnvReader, config: &Config) -> Result<KeyStatus> {
    let active_mask = |id: Source| {
        if config.api_auth_for(id).source == CredentialSource::Env {
            return Ok(None);
        }
        vault_mask(vault, id)
    };
    let deepseek_mask = active_mask(Source::Deepseek)?;
    let openai_mask = active_mask(Source::OpenaiApi)?;
    Ok(KeyStatus {
        has_deepseek_key: deepseek_mask.is_some(),
        has_openai_key: openai_mask.is_some(),
        deepseek_mask,
        openai_mask,
        env_masks: env_masks(env, config),
    })
}

pub fn transaction(
    vault: &dyn SecretVault,
    changes: &[(&str, Option<&str>)],
    commit: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let mut restore = Vec::new();
    let mut apply = || {
        for &(name, value) in changes {
            if let Some(next) = value {
                let previous = vault.read(name)?;
                vault.write(name, next.trim())?;
                restore.push((name, previous));
            }
        }
        Ok(())
    };
    if let Err(mut failure) = apply().and_then(|_| commit()) {
        for (name, old) in restore.into_iter().rev() {
            if vault
                .write(name, old.as_deref().unwrap_or_default())
                .is_err()
            {
                failure = "凭据恢复失败，请核对已保存的密钥"
            }
        }
        return Err(failure);
    }
    Ok(())
}
