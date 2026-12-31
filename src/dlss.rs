//! DLSS: NVIDIA's own way to a sharp picture out of a small one, on its RTX cards. Its files lie in a folder of their
//! own beside the program (tools/nvidia.py gets them; they are in no repository), and are asked for once, at the start.
//!
//! They reach deep into how the picture is made, so they have a guard: a word in a file for as long as something new
//! is tried with them. If the game ends while it stands there, the next start goes without them.

use crate::logbook;
use russet_render::{Gpu, GpuOptions, Renderer};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// So many pictures, and it is taken to be well.
const WELL: u32 = 240;

/// How it is with it, for whoever asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Is {
    /// Not in this copy of the game, or not on this computer.
    Not,
    Ready,
    /// It took the game with it the last time.
    Fell,
    /// It is to be tried again when the game is started the next time.
    Next,
    /// It gave up while the game went on.
    Broke,
}
/// (In a test it is there: the settings are to be gone through as they are where it is.)
static NOW: AtomicU32 = AtomicU32::new(cfg!(test) as u32);
static WHY: Mutex<String> = Mutex::new(String::new());
/// Pictures until the guard goes; and whether it has stood since what is drawn was last changed.
static LEFT: AtomicU32 = AtomicU32::new(0);
static STOOD: AtomicBool = AtomicBool::new(false);

pub fn now() -> Is {
    [Is::Not, Is::Ready, Is::Fell, Is::Next, Is::Broke][NOW.load(Relaxed) as usize % 5]
}
fn set(is: Is) {
    NOW.store(is as u32, Relaxed);
}

/// Where its files are.
fn folder() -> Option<PathBuf> {
    let at = std::env::var_os("MARGINS_NVIDIA").map(PathBuf::from).or_else(|| Some(std::env::current_exe().ok()?.parent()?.join("nvidia")))?;
    at.is_dir().then_some(at)
}
/// Whether this copy of the game has them: then NVIDIA is named.
pub fn aboard() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| folder().is_some())
}

fn guard() -> Option<PathBuf> {
    russet_core::cache::folder().map(|f| f.with_file_name("margins-dlss.txt"))
}
fn stand(word: &str) {
    if let Some(f) = guard() {
        let _ = f.parent().map(std::fs::create_dir_all);
        // (On the disk before anything is tried.)
        let _ = std::fs::File::create(&f).and_then(|mut f| std::io::Write::write_all(&mut f, word.as_bytes()).and_then(|_| f.sync_all()));
    }
    LEFT.store(WELL, Relaxed);
}
fn down() {
    if LEFT.swap(0, Relaxed) > 0 {
        let _ = guard().map(std::fs::remove_file);
    }
}

/// The graphics card, with DLSS if it can.
pub fn gpu(mut opts: GpuOptions) -> Result<Gpu, String> {
    let Some(at) = folder() else { return Gpu::new(opts) };
    if guard().is_some_and(|f| f.is_file()) {
        set(Is::Fell);
        logbook::note("DLSS: left out, the game ended while it was tried the last time");
        return Gpu::new(opts);
    }
    stand("starting");
    opts.nvidia = Some(at);
    let began = std::time::Instant::now();
    let gpu = Gpu::new(opts)?;
    let took = began.elapsed().as_secs_f32();
    for s in russet_render::dlss::said() {
        logbook::note(format!("DLSS: {s}"));
    }
    match &gpu.no_nvidia {
        None => {
            set(Is::Ready);
            logbook::note(format!("DLSS: ready after {took:.1} s"));
        }
        Some(why) => {
            down();
            logbook::note(format!("DLSS: not here after {took:.1} s, {why}"));
            if let Ok(mut w) = WHY.lock() {
                *w = why.clone();
            }
        }
    }
    Ok(gpu)
}

/// Before each picture: the first one it is to make has the guard stand.
pub fn draws(r: &Renderer) {
    if r.with_dlss() && !r.covered && !STOOD.swap(true, Relaxed) {
        stand("drawing");
        logbook::note(format!("DLSS: on, {:?}", r.upscale()));
    }
}

/// After each picture.
pub fn drew(r: &Renderer) {
    // (A menu that covers everything tries nothing.)
    let tried = !r.with_dlss() || !r.covered;
    if tried && LEFT.load(Relaxed) > 0 && LEFT.fetch_sub(1, Relaxed) == 1 {
        let _ = guard().map(std::fs::remove_file);
    }
    if now() == Is::Ready && r.gpu.nvidia.as_ref().is_some_and(|n| !n.works()) {
        set(Is::Broke);
        for s in russet_render::dlss::said() {
            logbook::note(format!("DLSS: {s}"));
        }
    }
}

/// It is used in another way from here on: the guard is to stand again.
pub fn turns() {
    STOOD.store(false, Relaxed);
}

/// The game ends as it should.
pub fn over() {
    down();
}

/// Whoever plays wants it tried once more.
pub fn again() {
    if now() == Is::Fell {
        let _ = guard().map(std::fs::remove_file);
        set(Is::Next);
        logbook::note("DLSS: to be tried again at the next start");
    }
}

/// What stands beside its name, where it can't be had now.
pub fn word() -> Option<&'static str> {
    match now() {
        Is::Not => Some("NOT ON THIS PC"),
        Is::Ready => None,
        Is::Fell => Some("LEFT OUT THIS TIME"),
        Is::Next => Some("AT THE NEXT START"),
        Is::Broke => Some("STOPPED WORKING"),
    }
}

/// And what that means.
pub fn what() -> String {
    match now() {
        Is::Not if !aboard() => "DLSS needs an NVIDIA RTX card, and its files beside the game. They are not there.".into(),
        Is::Not => format!("DLSS needs an NVIDIA RTX card. Here: {}.", WHY.lock().map(|w| w.clone()).unwrap_or_default()),
        Is::Ready => "NVIDIA draws the field smaller and makes it sharp and full size again. PERFORMANCE is fastest, DLAA is sharpest. DLSS \u{a9} NVIDIA Corporation.".into(),
        Is::Fell => "The game ended while DLSS was being tried the last time, so it is left out. Change this to have it tried again.".into(),
        Is::Next => "DLSS is tried again when you start the game the next time.".into(),
        Is::Broke => "DLSS gave up while you played, and RUSSET draws the picture instead. F8 saves a report that says why.".into(),
    }
}
