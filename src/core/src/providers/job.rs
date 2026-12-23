//! Windows job ownership starts before the suspended CLI can spawn a wrapper or worker.
use super::{Data, ProviderError};
use std::{
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::null,
};
use windows_sys::Win32::{
    Foundation::{HANDLE, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::*,
        JobObjects::*,
        Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME},
    },
};
const JOB_FAILURE: ProviderError =
    ProviderError::error("agy_job", "无法为 Antigravity CLI 设置进程限制");
const TREE_SIZE: u32 = 4;
const JOB_BYTES: usize = 256 << 20;

fn own(raw: HANDLE) -> Data<OwnedHandle> {
    if raw == INVALID_HANDLE_VALUE || raw.is_null() {
        return Err(JOB_FAILURE);
    }
    // Only called with fresh handles returned by the create/open functions below.
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}

fn launch(pid: u32) -> Data<()> {
    // The primary thread is suspended and Tokio owns only the process handle.
    let threads = own(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) })?;
    let mut row = THREADENTRY32 {
        dwSize: size_of::<THREADENTRY32>() as _,
        ..Default::default()
    };
    let mut valid = unsafe { Thread32First(threads.as_raw_handle(), &mut row) };
    while valid != 0 {
        if row.th32OwnerProcessID == pid {
            let handle = own(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, row.th32ThreadID) })?;
            return if unsafe { ResumeThread(handle.as_raw_handle()) } == 1 {
                Ok(())
            } else {
                Err(JOB_FAILURE)
            };
        }
        valid = unsafe { Thread32Next(threads.as_raw_handle(), &mut row) };
    }
    Err(JOB_FAILURE)
}

pub(super) fn isolate(child: &tokio::process::Child) -> Data<OwnedHandle> {
    let limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION {
        JobMemoryLimit: JOB_BYTES,
        BasicLimitInformation: JOBOBJECT_BASIC_LIMIT_INFORMATION {
            ActiveProcessLimit: TREE_SIZE,
            LimitFlags: JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                | JOB_OBJECT_LIMIT_JOB_MEMORY
                | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            ..Default::default()
        },
        ..Default::default()
    };
    let job = own(unsafe { CreateJobObjectW(null(), null()) })?;
    let raw = job.as_raw_handle();
    let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
    let process = child.raw_handle().ok_or(JOB_FAILURE)?;
    if unsafe {
        SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size,
        )
    } == 0
    {
        return Err(JOB_FAILURE);
    }
    if unsafe { AssignProcessToJobObject(raw, process) } == 0 {
        return Err(JOB_FAILURE);
    }
    launch(child.id().ok_or(JOB_FAILURE)?)?;
    Ok(job)
}
