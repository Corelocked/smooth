//! The programs of WinRust next to this one. Its task manager needs nothing from us: WinRust tells Windows to start it
//! wherever `taskmgr.exe` is asked for.
use std::path::PathBuf;

/// Which of its parts are installed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parts {
    pub settings: bool,
    pub search: bool,
}
pub fn parts() -> Parts {
    Parts { settings: settings().is_some(), search: part(r"rs-search\rs.exe").is_some() }
}

/// Only an administrator can write there, so nobody else puts a program in its place.
fn part(of: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("ProgramFiles")?).join(of)).filter(|p| p.is_file())
}
/// The program that stands in for the settings of Windows.
pub fn settings() -> Option<String> {
    part(r"rust-settings\rust-settings.exe").map(|p| p.to_string_lossy().into_owned())
}
