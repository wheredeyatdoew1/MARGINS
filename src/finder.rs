//! Asks the system for a file, and shows a folder in it.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

/// The question for a picture is on the screen from now on; the answer comes when there is one. None: it can't be asked here.
#[cfg(windows)]
pub fn asks() -> Option<Receiver<Option<PathBuf>>> {
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let (tx, rx) = std::sync::mpsc::channel();
    // (Whoever pressed it is in front: the question belongs to that window.)
    let owner = unsafe { GetForegroundWindow() } as usize;
    std::thread::spawn(move || {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (filter, title) = (wide("PNG pictures\0*.png\0"), wide("Choose a logo (a square PNG with a transparent background)"));
        let mut file = [0u16; 4096];
        let mut o: OPENFILENAMEW = unsafe { std::mem::zeroed() };
        o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = owner as _;
        o.lpstrFilter = filter.as_ptr();
        o.lpstrFile = file.as_mut_ptr();
        o.nMaxFile = file.len() as u32;
        o.lpstrTitle = title.as_ptr();
        // (The game's own folder stays where it is.)
        o.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
        let there = unsafe { GetOpenFileNameW(&mut o) } != 0;
        let n = file.iter().position(|c| *c == 0).unwrap_or(0);
        use std::os::windows::ffi::OsStringExt;
        let _ = tx.send((there && n > 0).then(|| PathBuf::from(std::ffi::OsString::from_wide(&file[..n]))));
    });
    Some(rx)
}
#[cfg(not(windows))]
pub fn asks() -> Option<Receiver<Option<PathBuf>>> {
    None
}

pub fn opens(folder: &Path) {
    if cfg!(windows) {
        let _ = std::process::Command::new("explorer").arg(folder).spawn();
    } else {
        println!("[margins] {}", folder.display());
    }
}
