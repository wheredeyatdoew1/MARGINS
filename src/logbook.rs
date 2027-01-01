//! What happened while the game ran, written down, so that a freeze or a crash can be told from it: a page of text for
//! each time it was opened, and beside it everything that went into the match, from which it can be played again step
//! by step (`margins again TAPE`). A thread of its own writes and watches: when a picture takes too long it says what
//! the game was at, and (on Windows) where in the program every thread stood.
//!
//! All of it stays on this computer (`.russet/margins-logs`) until somebody sends it.

use glam::Vec3;
use margins::flight::{Ball, HELD, LOOSE};
use margins::play::{self, Play};
use russet_core::App;
use russet_core::components::Transform;
use russet_core::look::Look;
use russet_ecs::World;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, TryLockError};
use std::time::{Duration, Instant};

/// What the window's thread is at.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum At {
    Window,
    Input,
    Loading,
    Replay,
    Game,
    Camera,
    Sound,
    Signs,
    Draw,
    Wait,
}
const NAMES: [&str; 10] = ["the window", "keys and mouse", "loading", "the replay", "the game", "the camera", "sound", "signs on the screen", "drawing", "waiting for the screen"];

/// A picture that takes longer than this is told (s; three times as long as most, where all are slow), and one that takes this long is a freeze.
const SLOW: f32 = 0.12;
const FROZEN: f32 = 1.5;
/// How long a freeze has lasted when it is looked at again (s).
const AGAIN: [f32; 5] = [FROZEN, 5.0, 12.0, 30.0, 90.0];
/// Pages and tapes that are kept.
const PAGES: usize = 12;
const TAPES: usize = 3;

struct Book {
    began: Instant,
    dir: PathBuf,
    /// The time it was opened, which its files are named after.
    name: String,
    file: Mutex<File>,
    lines: Mutex<String>,
    tape: Mutex<(String, Option<File>)>,
    /// When the picture began that is being made (ns since `began`, 0: none), and when what it is at now did.
    beat: AtomicU64,
    since: AtomicU64,
    at: AtomicU32,
    spent: [AtomicU64; NAMES.len()],
    /// A crash is being written about: everybody else waits.
    crash: AtomicBool,
    told: AtomicBool,
    tapes: AtomicU32,
    /// The window's thread, as Windows numbers it.
    #[cfg(windows)]
    main: AtomicU32,
}

static BOOK: OnceLock<Book> = OnceLock::new();

/// What the window's own thread keeps for the log.
#[derive(Default)]
pub struct Teller {
    /// Pictures of the tape so far, and whether there is one.
    n: u64,
    on: bool,
    was: Seen,
    /// Of the last ten seconds: pictures, the longest one (s), and all together.
    count: u32,
    worst: f32,
    sum: f32,
    spent: [f32; NAMES.len()],
    slow: u32,
    last_slow: Option<Instant>,
    beat: Option<Instant>,
    /// What a picture takes as a rule (s).
    usual: f32,
    /// Where the light comes from.
    sun: Vec3,
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Seen {
    phase: u32,
    ball: u32,
    touched: u32,
    catches: u32,
    count: u32,
}

/// Where the files are.
pub fn dir() -> Option<PathBuf> {
    let d = russet_core::cache::folder()?.with_file_name("margins-logs");
    Some(std::path::absolute(&d).unwrap_or(d))
}

/// Begins a page, and the thread that writes it. What the page before says about how that one ended.
pub fn open() -> Option<PathBuf> {
    let dir = dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    let before = files(&dir, "margins-", ".txt").pop();
    // (Two that are opened in the same second are not to write into one.)
    let (name, file) = (0..9).find_map(|k| {
        let name = if k == 0 { now() } else { format!("{}-{k}", now()) };
        Some((name.clone(), File::create_new(dir.join(format!("margins-{name}.txt"))).ok()?))
    })?;
    for (what, end, most) in [("margins-", ".txt", PAGES), ("tape-", ".jsonl", TAPES - 1), ("report-", ".zip", PAGES)] {
        let all = files(&dir, what, end);
        all.iter().take(all.len().saturating_sub(most)).for_each(|f| drop(std::fs::remove_file(f)));
    }
    let zero = || AtomicU64::new(0);
    let book = Book {
        began: Instant::now(),
        dir,
        name,
        file: Mutex::new(file),
        lines: Mutex::default(),
        tape: Mutex::default(),
        beat: zero(),
        since: zero(),
        at: AtomicU32::new(0),
        spent: std::array::from_fn(|_| zero()),
        crash: AtomicBool::new(false),
        told: AtomicBool::new(false),
        tapes: AtomicU32::new(0),
        // SAFETY: it only says which one asks.
        #[cfg(windows)]
        main: AtomicU32::new(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }),
    };
    if BOOK.set(book).is_err() {
        return None;
    }
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    let (used, all) = memory();
    note(format!("MARGINS {} ({}), {} with {cores} threads, {} of memory, {} in use", env!("MARGINS_COMMIT"), if cfg!(debug_assertions) { "debug" } else { "release" }, std::env::consts::OS, bytes(all), bytes(used)));
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        let who = std::thread::current();
        crashed(&format!("CRASH in thread {}: {}\n{}", who.name().unwrap_or("?"), i.to_string().replace('\n', " | "), std::backtrace::Backtrace::force_capture()));
        old(i);
    }));
    #[cfg(windows)]
    stacks::listen();
    let _ = std::thread::Builder::new().name("logbook".into()).spawn(watch);
    before.filter(|b| !ended_well(b))
}

/// Whether a page ends the way it does when the game is closed.
fn ended_well(page: &Path) -> bool {
    std::fs::read_to_string(page).is_ok_and(|t| t.trim_end().ends_with(CLOSED))
}
const CLOSED: &str = "closed";

fn files(dir: &Path, begins: &str, ends: &str) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(begins) && n.ends_with(ends))).collect();
    all.sort();
    all
}

/// What it guards, if that can be had soon: whoever holds it may be the one that crashed.
fn soon<T>(m: &Mutex<T>) -> Option<std::sync::MutexGuard<'_, T>> {
    for _ in 0..100 {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(_) => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    None
}

/// A line.
pub fn note(s: impl AsRef<str>) {
    let Some(b) = BOOK.get() else { return };
    if let Some(mut l) = soon(&b.lines) {
        let t = b.began.elapsed().as_secs_f32();
        l.push_str(&format!("{t:9.2}  {}\n", s.as_ref()));
    }
}

/// The window's thread goes on to something else.
pub fn at(x: At) {
    let Some(b) = BOOK.get() else { return };
    let t = b.began.elapsed().as_nanos() as u64;
    let was = b.at.swap(x as u32, Relaxed) as usize;
    b.spent[was].fetch_add(t.saturating_sub(b.since.swap(t, Relaxed)), Relaxed);
}

/// Everything there is to write goes to the disk.
fn flush() {
    let Some(b) = BOOK.get() else { return };
    // (Taken out first, so that nobody waits for a disk.)
    let text = soon(&b.lines).map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
    if !text.is_empty() && let Some(mut f) = soon(&b.file) {
        let _ = f.write_all(text.as_bytes());
    }
    if let Some(mut t) = soon(&b.tape) {
        let (text, file) = (std::mem::take(&mut t.0), t.1.as_ref().and_then(|f| f.try_clone().ok()));
        drop(t);
        if let Some(mut f) = file {
            let _ = f.write_all(text.as_bytes());
        }
    }
}

fn crashed(what: &str) {
    let Some(b) = BOOK.get() else { return };
    if b.crash.swap(true, Relaxed) {
        // (The second one to fall over: the first is being written about.)
        std::thread::sleep(Duration::from_secs(4));
        return;
    }
    note(format!("{what}\n  while the window's thread was at {}", NAMES[b.at.load(Relaxed) as usize]));
    flush();
    // Where all the others are, told by the thread that watches.
    for _ in 0..150 {
        if b.told.load(Relaxed) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    flush();
}

/// Writes, and looks whether the pictures still come.
fn watch() {
    let Some(b) = BOOK.get() else { return };
    // (Which freeze it is, and how often it has been told.)
    let (mut which, mut times) = (0, 0);
    loop {
        std::thread::sleep(Duration::from_millis(50));
        if b.crash.load(Relaxed) && !b.told.load(Relaxed) {
            stood();
            flush();
            b.told.store(true, Relaxed);
        }
        #[cfg(windows)]
        if let Some(s) = stacks::asked() {
            note(s);
            flush();
            stacks::told();
        }
        let beat = b.beat.load(Relaxed);
        if beat != which {
            (which, times) = (beat, 0);
        }
        let long = Duration::from_nanos((b.began.elapsed().as_nanos() as u64).saturating_sub(beat)).as_secs_f32();
        if beat != 0 && times < AGAIN.len() && long > AGAIN[times] {
            times += 1;
            note(format!("FROZEN for {long:.1} s at {}; {}", NAMES[b.at.load(Relaxed) as usize], held()));
            // (First of all this: it may not get any further.)
            flush();
            stood();
        }
        flush();
    }
}

/// Memory, as a few words.
fn held() -> String {
    let (used, all) = memory();
    format!("memory {}, the computer's {}", bytes(used), bytes(all))
}

fn bytes(n: u64) -> String {
    if n >= 1 << 30 { format!("{:.2} GB", n as f64 / (1u64 << 30) as f64) } else { format!("{} MB", n >> 20) }
}

/// Where every thread stands.
fn stood() {
    #[cfg(windows)]
    stacks::all().into_iter().for_each(|s| note(s));
}

fn name(p: &Play) -> String {
    let phase = ["fresh", "set", "live", "over"][p.phase.min(3) as usize];
    let what = if p.drill == play::MATCH { format!("Q{} {:.0} s, {}-{}", p.quarter, p.left, p.score[0], p.score[1]) } else { format!("drill {}", p.drill) };
    format!("play {} ({phase} {:.1} s, {what}, side {}{})", p.count, p.clock, p.side, if p.auto != 0 { ", by itself" } else { "" })
}

impl Teller {
    /// A picture begins: tells about the one before it if that took long, and every ten seconds how it goes.
    pub fn frame(&mut self, app: &App, p: Option<&Play>, told: bool, drawn: impl FnOnce() -> String) {
        let Some(b) = BOOK.get() else { return };
        at(At::Window);
        let now = Instant::now();
        let took = self.beat.replace(now).map_or(0.0, |t| (now - t).as_secs_f32());
        b.beat.store((b.began.elapsed().as_nanos() as u64).max(1), Relaxed);
        let spent: [f32; NAMES.len()] = std::array::from_fn(|i| b.spent[i].swap(0, Relaxed) as f32 / 1e6);
        // (While something loads its pictures are slow: that isn't news.)
        let slow = if told { SLOW.max(3.0 * self.usual) } else { FROZEN };
        self.usual += (took.min(1.0) - self.usual) * 0.05;
        if took > slow {
            self.slow += 1;
            if took > FROZEN || self.last_slow.is_none_or(|t| t.elapsed().as_secs_f32() > 0.5) {
                self.last_slow = Some(now);
                let mut most: Vec<(usize, f32)> = spent.iter().copied().enumerate().filter(|x| x.1 > 1.0).collect();
                most.sort_by(|a, b| b.1.total_cmp(&a.1));
                let most: Vec<String> = most.iter().take(4).map(|(i, ms)| format!("{} {ms:.0}", NAMES[*i])).collect();
                let r = &app.recorder;
                let mut parts: Vec<(&str, f32)> = r.system_names.iter().zip(r.system_ns.iter().rev().take(r.n_systems()).rev()).map(|(n, ns)| (n.0.as_str(), *ns as f32 / 1e6)).filter(|x| x.1 > 4.0).collect();
                parts.sort_by(|a, b| b.1.total_cmp(&a.1));
                let parts: Vec<String> = parts.iter().take(5).map(|(n, ms)| format!("{n} {ms:.0}")).collect();
                note(format!("{} {:.0} ms ({}){}; {}{}", if took > FROZEN { "WENT ON after" } else { "slow picture:" }, took * 1e3, most.join(", "), if parts.is_empty() { String::new() } else { format!(" [last step: {}]", parts.join(", ")) }, p.map_or("no game".into(), name), if took > FROZEN { format!("; {}", held()) } else { String::new() }));
            }
        }
        self.count += 1;
        self.worst = self.worst.max(took);
        self.sum += took;
        self.spent.iter_mut().zip(spent).for_each(|(a, b)| *a += b);
        if self.sum > 10.0 {
            let n = self.count as f32;
            let each: Vec<String> = [At::Game, At::Draw, At::Wait].iter().map(|k| format!("{} {:.1}", NAMES[*k as usize], self.spent[*k as usize] / n)).collect();
            note(format!("{:.0} pictures a second, the longest {:.0} ms, {} slow ({} ms each); {}; {}", n / self.sum, self.worst * 1e3, self.slow, each.join(", "), held(), drawn()));
            (self.count, self.worst, self.sum, self.slow, self.spent) = (0, 0.0, 0.0, 0, Default::default());
        }
    }

    /// The light has turned round between two pictures: that should only happen with the clubs' sides or another field.
    pub fn lit(&mut self, w: &World) {
        let Some(l) = w.try_resource::<Look>().map(|l| &l.0) else { return };
        // (By the hour where there is one: then only its compass counts.)
        let d = l.day.as_ref().map_or(l.sun.dir, |d| Vec3::new(d.azimuth.to_radians().sin(), 0.0, d.azimuth.to_radians().cos()));
        let was = std::mem::replace(&mut self.sun, d);
        if was.normalize_or_zero().dot(d.normalize_or_zero()) < 0.95 {
            note(format!("the light comes from {:.2} {:.2} {:.2} (it was {:.2} {:.2} {:.2})", d.x, d.y, d.z, was.x, was.y, was.z));
        }
    }

    /// What has changed in the game since the last look.
    pub fn look(&mut self, app: &App, p: &Play) {
        if BOOK.get().is_none() {
            return;
        }
        let ball = app.world.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (*b, t.pos));
        let (b, pos) = ball.unwrap_or((Ball::default(), Vec3::ZERO));
        let now = Seen { phase: p.phase, ball: b.state, touched: b.touched, catches: p.tally[play::CATCHES], count: p.count };
        let was = std::mem::replace(&mut self.was, now);
        if now == was {
            return;
        }
        let where_ = format!("ball at {:.1} {:.1} {:.1}", pos.x, pos.y, pos.z);
        if now.phase != was.phase {
            note(match now.phase {
                play::SET => format!("lines up: {}, call {}", name(p), p.call),
                play::LIVE => format!("snap: {}", name(p)),
                play::OVER => format!("over: {}, ended as {}, {:+.1} m, {where_}", name(p), p.result, p.gain),
                _ => format!("starts over: {}", name(p)),
            });
        }
        if now.ball != was.ball {
            note(match now.ball {
                HELD if now.catches > was.catches => format!("caught, {:.2} s after the throw, {where_}", p.clock),
                HELD => format!("held, {where_}"),
                LOOSE => format!("loose, {where_}"),
                _ => format!("thrown at {:.2} s, there in {:.2} s, {:.1} m far, {where_}", p.clock, b.after, Vec3::from_array(b.aim).distance(pos)),
            });
        } else if now.touched > was.touched {
            note(format!("touched, {where_}"));
        }
    }

    /// A new match: from here on what goes into it is kept. `p`: what it was set to after it was made.
    pub fn begins(&mut self, app: &App, seat: u64, p: &Play) {
        let Some(b) = BOOK.get() else { return };
        self.on = false;
        let Some(scene) = &app.scene else { return };
        let k = b.tapes.fetch_add(1, Relaxed);
        let file = |k: u32| b.dir.join(format!("tape-{}-{k}.jsonl", b.name));
        // (Tapes are long: of one evening the last two.)
        if k >= 2 {
            let _ = std::fs::remove_file(file(k - 2));
        }
        // (Its first line is the scene; the last one is written when a tape is closed, which this one isn't.)
        let all = russet_core::tape::Tape::new(scene).to_jsonl(app);
        flush();
        if let (Some(head), Ok(f), Ok(mut t)) = (all.lines().next(), File::create(file(k)), b.tape.lock()) {
            *t = (format!("{head}\n"), Some(f));
            (self.n, self.on) = (0, true);
        }
        // (Plays and books of one's own, which nobody else has.)
        let own = margins::books::kept();
        if self.on && !own.books.is_empty() {
            self.line(json!({"f": 0, "own": own}));
        }
        self.tell(&json!({"cmd": "set", "entity": seat, "component": "Play", "value": p}));
        note(format!("a match: clubs {:?}, seed {}, tape {k}", p.clubs, scene.seed));
    }

    /// Something that went into it.
    pub fn tell(&mut self, cmd: &Value) {
        if self.on {
            self.line(json!({"f": self.n, "cmd": cmd}));
        }
    }

    /// It is about to go on by `ns`.
    pub fn goes(&mut self, app: &App, ns: u64) {
        if !self.on {
            return;
        }
        if ns != app.cfg.frame_ns {
            self.line(json!({"f": self.n, "dt": ns}));
        }
        // (To see that it comes out the same when it is played again.)
        if self.n.is_multiple_of(300) {
            self.line(json!({"f": self.n, "tick": app.world.resource::<russet_core::components::Time>().tick, "sum": sum(app)}));
        }
        self.n += 1;
    }

    fn line(&self, v: Value) {
        if let Some(Ok(mut t)) = BOOK.get().map(|b| b.tape.lock()) {
            t.0.push_str(&format!("{v}\n"));
        }
    }
}

/// Where everything is, as one number.
pub fn sum(app: &App) -> String {
    let mut h = russet_core::skin::Fnv::new();
    for (t, _) in app.world.query_ref::<(&Transform, &russet_core::components::Velocity)>() {
        t.pos.to_array().iter().chain(&t.rot.to_array()).for_each(|x| h.eat(x.to_bits() as u64));
    }
    format!("{:016x}", h.0)
}

/// The game is closed.
pub fn close() {
    if let Some(b) = BOOK.get() {
        b.beat.store(0, Relaxed);
        note(CLOSED);
        flush();
    }
}

/// Puts this evening's page and its last tape into one file to send (or those of `page`), beside them: which one.
pub fn report(page: Option<&Path>) -> Option<PathBuf> {
    let b = BOOK.get()?;
    flush();
    let name = page.and_then(|p| p.file_stem()?.to_str()?.strip_prefix("margins-").map(str::to_string)).unwrap_or(b.name.clone());
    let mut take: VecDeque<PathBuf> = files(&b.dir, &format!("tape-{name}-"), ".jsonl").into_iter().collect();
    while take.len() > 1 {
        take.pop_front();
    }
    take.push_front(b.dir.join(format!("margins-{name}.txt")));
    let to = b.dir.join(format!("report-{name}.zip"));
    let all: Vec<(String, Vec<u8>)> = take.iter().filter_map(|f| Some((f.file_name()?.to_str()?.to_string(), std::fs::read(f).ok()?))).collect();
    std::fs::write(&to, zip(&all)).ok()?;
    Some(to)
}

/// Shows a file where it is.
pub fn show(file: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // (It takes only its own kind of quotes.)
        let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", file.display())).spawn();
    }
    #[cfg(not(windows))]
    let _ = file;
}

/// Files as one zip.
fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let small = miniz_oxide::deflate::compress_to_vec(data, 6);
        let mut crc = crc32fast::Hasher::new();
        crc.update(data);
        let mut h = Vec::new();
        // (Which version it takes, no flags, deflated, 1 January 1980.)
        for x in [20u16, 0, 8, 0, 0x21] {
            h.extend(x.to_le_bytes());
        }
        for x in [crc.finalize(), small.len() as u32, data.len() as u32] {
            h.extend(x.to_le_bytes());
        }
        h.extend((name.len() as u16).to_le_bytes());
        h.extend(0u16.to_le_bytes());
        let at = out.len() as u32;
        out.extend(b"PK\x03\x04");
        out.extend(&h);
        out.extend(name.as_bytes());
        out.extend(small);
        list.extend(b"PK\x01\x02");
        list.extend(20u16.to_le_bytes());
        list.extend(&h);
        list.extend([0; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, n) = (out.len() as u32, files.len() as u16);
    out.extend(&list);
    out.extend(b"PK\x05\x06");
    out.extend([0; 4]);
    out.extend(n.to_le_bytes());
    out.extend(n.to_le_bytes());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0; 2]);
    out
}

/// Plays a tape again, without a window, and says which of its pictures were slow and whether it still comes out the same.
pub fn again(file: &str) -> Result<Value, String> {
    margins::plug_in();
    let t = russet_core::tape::TapeFile::load(file)?;
    let sums: std::collections::HashMap<u64, String> = t.items.iter().filter_map(|(f, v)| Some((*f, v.get("sum")?.as_str()?.to_string()))).collect();
    if let Some(k) = t.items.iter().find_map(|(_, v)| serde_json::from_value(v.get("own")?.clone()).ok()) {
        margins::books::takes(&k);
    }
    let mut app = App::from_scene(t.scene.clone())?;
    let (mut slow, mut same, mut off, mut last) = (Vec::new(), 0, None, Instant::now());
    let n = t.replay(&mut app, None, |app, n| {
        let ms = last.elapsed().as_secs_f32() * 1e3;
        last = Instant::now();
        if ms > 60.0 && slow.len() < 40 {
            slow.push(format!("picture {n}: {ms:.0} ms, {}", app.world.query_ref::<&Play>().next().map_or("no game".into(), name)));
        }
        if let Some(s) = sums.get(&n) {
            if *s == sum(app) { same += 1 } else { off = off.or(Some(n)) }
        }
    })?;
    Ok(json!({"pictures": n, "same_at": same, "first_other": off, "slow": slow}))
}

/// Goes wrong on purpose, to see that the log tells of it.
pub fn fault(which: u32) {
    match which {
        1 => panic!("on purpose"),
        // SAFETY: none: this is the bad address that was asked for.
        2 => unsafe { std::ptr::write_volatile(std::ptr::without_provenance_mut::<u32>(16), 1) },
        _ => std::thread::sleep(Duration::from_secs(7)),
    }
}

/// The date and time here, for names of files.
#[cfg(windows)]
fn now() -> String {
    let mut t = windows_sys::Win32::Foundation::SYSTEMTIME { wYear: 0, wMonth: 0, wDayOfWeek: 0, wDay: 0, wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0 };
    // SAFETY: it fills in the struct it is given.
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
#[cfg(not(windows))]
fn now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("{s:012}")
}

/// What the game holds of the computer's memory, and how much there is (bytes).
#[cfg(windows)]
fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::{ProcessStatus::*, SystemInformation::*, Threading::GetCurrentProcess};
    // SAFETY: both fill in the struct they are given, as large as they are told it is.
    unsafe {
        let mut c: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        c.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb);
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut m);
        (c.PagefileUsage as u64, m.ullTotalPhys)
    }
}
#[cfg(not(windows))]
fn memory() -> (u64, u64) {
    let of = |file: &str, what: &str| std::fs::read_to_string(file).ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix(what)?.trim().trim_end_matches(" kB").parse::<u64>().ok())).map_or(0, |k| k << 10);
    (of("/proc/self/status", "VmRSS:"), of("/proc/meminfo", "MemTotal:"))
}

/// Where the threads of this program stand, and what it was at when Windows ended it.
#[cfg(windows)]
mod stacks {
    use super::{BOOK, crashed, note};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, LocalFree};
    use windows_sys::Win32::System::Diagnostics::Debug::*;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::LibraryLoader::*;
    use windows_sys::Win32::System::Memory::{MEMORY_BASIC_INFORMATION, VirtualQuery};
    use windows_sys::Win32::System::Threading::*;

    /// (It has to lie on 16 bytes.)
    #[repr(align(16))]
    struct Regs(CONTEXT);

    /// As much of a stack as is looked at (words): all of what a frozen thread uses, as a rule.
    const DEEP: usize = 1 << 16;
    const FRAMES: usize = 40;

    /// The thread that fell over and its registers, for the one that writes about it.
    static FELL: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];

    pub fn listen() {
        // SAFETY: both live as long as the program.
        unsafe {
            SetUnhandledExceptionFilter(Some(fell));
            AddVectoredExceptionHandler(1, Some(first));
        }
    }

    /// Bad addresses told so far, and whether one waits for that.
    static BAD: AtomicUsize = AtomicUsize::new(0);
    static ASKS: AtomicBool = AtomicBool::new(false);

    /// Sees it before anybody else does. (Windows may keep what goes wrong inside a window's messages to itself, and the
    /// program then falls over somewhere else, later. A driver may also mean to catch it: so it is told, no more.)
    unsafe extern "system" fn first(p: *mut EXCEPTION_POINTERS) -> i32 {
        // SAFETY: Windows gives both, and they stay until this returns.
        let (r, c) = unsafe { (&*(*p).ExceptionRecord, (*p).ContextRecord) };
        // (An address, a command or a division that can't be, the stack at its end.)
        if ![0xc0000005, 0xc000001d, 0xc0000094, 0xc00000fd].contains(&(r.ExceptionCode as u32)) || BAD.fetch_add(1, SeqCst) > 3 {
            return 0;
        }
        FELL[1].store(c as usize, SeqCst);
        FELL[0].store(unsafe { GetCurrentThreadId() } as usize, SeqCst);
        note(what(r));
        ASKS.store(true, SeqCst);
        for _ in 0..100 {
            if !ASKS.load(SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        0
    }

    /// Where the thread stood that asked for it to be written down.
    pub fn asked() -> Option<String> {
        ASKS.load(SeqCst).then(|| {
            let at = walk(FELL[0].load(SeqCst) as u32, &mut vec![0; DEEP]);
            format!("  thread {}: {}", FELL[0].load(SeqCst), at.iter().map(|a| place(*a)).collect::<Vec<_>>().join(" < "))
        })
    }
    pub fn told() {
        FELL[0].store(0, SeqCst);
        ASKS.store(false, SeqCst);
    }

    fn what(r: &EXCEPTION_RECORD) -> String {
        let to = if r.ExceptionCode as u32 == 0xc0000005 { format!(", {} {:x}", ["reading", "writing"].get(r.ExceptionInformation[0]).unwrap_or(&"running"), r.ExceptionInformation[1]) } else { String::new() };
        format!("BAD {:08x} at {}{to}", r.ExceptionCode, place(r.ExceptionAddress as u64))
    }

    /// Something no panic is made of: a bad address, in this program or in a driver.
    unsafe extern "system" fn fell(p: *const EXCEPTION_POINTERS) -> i32 {
        // SAFETY: Windows gives both, and they stay until this returns.
        let (r, c) = unsafe { (&*(*p).ExceptionRecord, (*p).ContextRecord) };
        FELL[1].store(c as usize, SeqCst);
        FELL[0].store(unsafe { GetCurrentThreadId() } as usize, SeqCst);
        crashed(&format!("CRASH by Windows: {}", what(r)));
        0
    }

    /// An address as the file it is in and how far into it.
    fn place(a: u64) -> String {
        let mut m = std::ptr::null_mut();
        let mut name = [0u16; 260];
        // SAFETY: it only looks up whose the address is; the name's room is as long as it is told.
        let n = unsafe {
            if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, a as *const u16, &mut m) == 0 {
                return format!("{a:x}");
            }
            GetModuleFileNameW(m, name.as_mut_ptr(), 260)
        };
        let name = String::from_utf16_lossy(&name[..n as usize]);
        format!("{}+{:x}", name.rsplit(['\\', '/']).next().unwrap_or("?"), a - m as u64)
    }

    /// The threads but this one: (which, what it is called).
    fn threads() -> Vec<(u32, String)> {
        let mut out = Vec::new();
        // SAFETY: a snapshot of the system's list, walked as it is documented, and closed.
        unsafe {
            let s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if s == INVALID_HANDLE_VALUE {
                return out;
            }
            let (me, own) = (GetCurrentThreadId(), GetCurrentProcessId());
            let mut e: THREADENTRY32 = std::mem::zeroed();
            e.dwSize = size_of::<THREADENTRY32>() as u32;
            let mut more = Thread32First(s, &mut e);
            while more != 0 {
                if e.th32OwnerProcessID == own && e.th32ThreadID != me {
                    out.push((e.th32ThreadID, String::new()));
                }
                more = Thread32Next(s, &mut e);
            }
            CloseHandle(s);
        }
        for (id, name) in &mut out {
            // SAFETY: the name is Windows' own copy, let go of after it is read.
            unsafe {
                let h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, *id);
                if h.is_null() {
                    continue;
                }
                let mut p = std::ptr::null_mut();
                if GetThreadDescription(h, &mut p) >= 0 && !p.is_null() {
                    let n = (0..64).take_while(|i| *p.add(*i) != 0).count();
                    *name = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                    LocalFree(p as *mut c_void);
                }
                CloseHandle(h);
            }
        }
        out
    }

    /// Where a thread stands: it is held for as long as it takes to copy its stack, and the copy is walked after. (It
    /// may hold anything while it is held, so nothing is asked of the system then that could wait for it.)
    fn walk(id: u32, copy: &mut [u64]) -> Vec<u64> {
        let mut c = Box::new(Regs(unsafe { std::mem::zeroed() }));
        let (mut from, mut n) = (0u64, 0usize);
        // SAFETY: only this thread's stack from its pointer to the end of that piece of memory is read, which is
        // there as long as the thread is.
        unsafe {
            let gone = FELL[0].load(SeqCst) == id as usize;
            let h: HANDLE = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id);
            if h.is_null() {
                return Vec::new();
            }
            c.0.ContextFlags = CONTEXT_FULL_AMD64;
            if SuspendThread(h) == u32::MAX {
                CloseHandle(h);
                return Vec::new();
            }
            let ok = if gone {
                std::ptr::copy_nonoverlapping(FELL[1].load(SeqCst) as *const CONTEXT, &mut c.0, 1);
                true
            } else {
                GetThreadContext(h, &mut c.0) != 0
            };
            let mut m: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            if ok && c.0.Rsp % 8 == 0 && VirtualQuery(c.0.Rsp as *const c_void, &mut m, size_of::<MEMORY_BASIC_INFORMATION>()) != 0 {
                from = c.0.Rsp;
                n = ((m.BaseAddress as u64 + m.RegionSize as u64).saturating_sub(from) as usize / 8).min(copy.len());
                std::ptr::copy_nonoverlapping(from as *const u64, copy.as_mut_ptr(), n);
            }
            ResumeThread(h);
            CloseHandle(h);
        }
        let mut out = vec![c.0.Rip];
        if n == 0 {
            return out;
        }
        // What points into the stack points into the copy.
        let (to, long) = (copy.as_ptr() as u64, n as u64 * 8);
        let moved = |x: u64| if x >= from && x < from + long { x - from + to } else { x };
        copy[..n].iter_mut().for_each(|x| *x = moved(*x));
        let r = &mut c.0;
        for x in [&mut r.Rsp, &mut r.Rbp, &mut r.Rbx, &mut r.Rsi, &mut r.Rdi, &mut r.R12, &mut r.R13, &mut r.R14, &mut r.R15] {
            *x = moved(*x);
        }
        while out.len() < FRAMES {
            // SAFETY: the tables are those of loaded files, and the stack pointer is kept inside the copy.
            unsafe {
                let mut base = 0;
                let f = RtlLookupFunctionEntry(r.Rip, &mut base, std::ptr::null_mut());
                if f.is_null() {
                    r.Rip = *(r.Rsp as *const u64);
                    r.Rsp += 8;
                } else {
                    let (mut data, mut frame) = (std::ptr::null_mut(), 0);
                    RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, r.Rip, f, r, &mut data, &mut frame, std::ptr::null_mut());
                }
            }
            if r.Rip == 0 || r.Rsp < to || r.Rsp + 8 > to + long {
                break;
            }
            out.push(r.Rip);
        }
        out
    }

    /// All of them, those that stand in the same place together.
    pub fn all() -> Vec<String> {
        let mut copy = vec![0u64; DEEP];
        let mut found: Vec<(Vec<String>, Vec<u64>)> = Vec::new();
        for (id, name) in threads() {
            let at = walk(id, &mut copy);
            if at.is_empty() {
                continue;
            }
            let who = format!("{id}{}{}", if name.is_empty() { "" } else { " " }, name);
            match found.iter_mut().find(|f| f.1 == at) {
                Some(f) => f.0.push(who),
                None => found.push((vec![who], at)),
            }
        }
        let main = BOOK.get().map_or(0, |b| b.main.load(SeqCst));
        found.iter().map(|(who, at)| {
            let own = who.iter().any(|w| w.split(' ').next() == Some(&main.to_string()));
            format!("  {}{}: {}", if own { "THE WINDOW'S THREAD " } else { "thread " }, who.join(", "), at.iter().map(|a| place(*a)).collect::<Vec<_>>().join(" < "))
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What goes into a zip is in it, for whoever opens it with something else.
    #[test]
    fn a_zip_opens() {
        let dir = std::env::temp_dir().join(format!("margins-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let text = "a line that says the same over and over\n".repeat(300);
        std::fs::write(dir.join("a.zip"), zip(&[("one.txt".into(), text.clone().into_bytes()), ("two.txt".into(), b"2".to_vec())])).unwrap();
        let see = "import zipfile,sys;z=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None;print(z.namelist(),len(z.read('one.txt')))";
        let out = std::process::Command::new("python3").args(["-c", see]).arg(dir.join("a.zip")).output();
        let _ = std::fs::remove_dir_all(&dir);
        // (Without Python there is nobody to ask.)
        if let Ok(o) = out {
            assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), format!("['one.txt', 'two.txt'] {}", text.len()), "{}", String::from_utf8_lossy(&o.stderr));
        }
    }
}
