//! The programs of WinRust next to this one. Its task manager needs nothing from us: WinRust tells Windows to start it
//! wherever `taskmgr.exe` is asked for.
use crate::{util, web};
use smooth_core::winrust;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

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

/// Its newest installer from its own page, checked, as a file in a folder of its own.
pub fn fetch(dir: &Path) -> Result<PathBuf, String> {
    let said = |e: windows::core::Error| e.message();
    let i = winrust::installer(&web::get(winrust::NEWEST).map_err(said)?).ok_or("WinRust has no installer that could be checked")?;
    let b = web::fetch(&i.url, winrust::LARGEST as usize, |_| {}).map_err(said)?;
    if b.len() as u64 != i.size || util::sha256(&b) != i.sum {
        return Err("What arrived is not what was published".into());
    }
    let file = dir.join("WinRust.exe");
    std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&file, &b)).map_err(|e| e.to_string())?;
    Ok(file)
}
/// Let it install what Smooth works with, and wait for that. Windows asks whether it may.
pub fn install(file: &Path) -> Result<(), String> {
    // Nobody can change it as long as this is open.
    let held = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ.0).open(file).map_err(|e| e.to_string())?;
    let (file, words) = (HSTRING::from(file), HSTRING::from(winrust::INSTALL));
    let mut s = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: windows::core::PCWSTR(file.as_ptr()),
        lpParameters: windows::core::PCWSTR(words.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    let mut code = 1;
    unsafe {
        ShellExecuteExW(&mut s).map_err(|e| e.message())?;
        WaitForSingleObject(s.hProcess, INFINITE);
        let _ = GetExitCodeProcess(s.hProcess, &mut code);
        let _ = CloseHandle(s.hProcess);
    }
    drop(held);
    if code == 0 {
        Ok(())
    } else {
        Err(r"Its installer could not finish. What went wrong is in C:\ProgramData\plugin-launcher\install.log".into())
    }
}
