//! One bounded process tree per operation, owned by the calling future.
use super::{Data, ProviderError};
use std::{env, path::PathBuf, process::Stdio};
use tokio::process::{Child, Command};

pub(super) fn executable(
    path: Option<PathBuf>,
    names: &[&str],
    windows_bin: &str,
) -> Option<PathBuf> {
    let candidate = match path {
        Some(path) => path,
        None => env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .chain(env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join(windows_bin)))
            .filter(|dir| dir.is_absolute())
            .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
            .find(|path| path.is_file())?,
    };
    if !candidate.is_absolute() || !candidate.is_file() {
        return None;
    }
    let host = env::current_exe().ok()?.canonicalize().ok()?;
    (candidate.canonicalize().ok()? != host).then_some(candidate)
}

pub(super) struct Tool {
    pub child: Child,
    #[cfg(windows)]
    _job: std::os::windows::io::OwnedHandle,
}

impl Tool {
    pub fn start(mut cmd: Command, error: ProviderError) -> Data<Self> {
        #[cfg(windows)]
        suspend(&mut cmd);
        let child = cmd
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| error)?;
        #[cfg(windows)]
        let job = super::job::isolate(&child)?;
        Ok(Self {
            child,
            #[cfg(windows)]
            _job: job,
        })
    }
}

#[cfg(windows)]
fn suspend(cmd: &mut Command) {
    use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED};
    cmd.creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);
}
