#![cfg_attr(windows, windows_subsystem = "windows")]
use std::process::ExitCode;

fn main() -> ExitCode {
    match quota_rim::launch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
