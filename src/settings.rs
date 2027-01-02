//! What whoever plays has set for themselves: the picture, how fast it is drawn, sound, hands, and what is on the screen.
//! One list says what there is ([`ROWS`]); it is kept in a file of plain words, and anybody may ask for any of it ([`of`]).
//! None of it touches the game itself.

use crate::kit::{BONE, DIM, Face, INK, LIT, LINE, Out, PANEL, ROW, Watch, center, chevron, comes, decode, fine, frame, mid, rect, right, see, wide, wrap};
use crate::pads::Hands;
use crate::ui::{banner, heading};
use russet_render::pace::{Pacing, Vsync};
use russet_render::{Renderer, Upscale};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};

/// Every setting. (Their names are what the file says.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Is {
    Quality,
    Grass,
    Crowd,
    Shadows,
    Corners,
    Clouds,
    Hours,
    Same,
    Fog,
    Bloom,
    Glare,
    Smears,
    Focus,
    Bright,
    Contrast,
    Color,
    Edges,
    Full,
    Vsync,
    Cap,
    Quick,
    Dlss,
    Scale,
    Samples,
    Sharp,
    Detail,
    Cameras,
    Rate,
    Sound,
    Loud,
    Air,
    Steps,
    Hits,
    Rooms,
    Clicks,
    Ears,
    Behind,
    Mouse,
    Stick,
    Loose,
    Upside,
    Rumble,
    Cockpit,
    Sways,
    Shakes,
    Back,
    Wide,
    Plays,
    Watches,
    Size,
    Cards,
    Pilots,
    Named,
    Worn,
    Routes,
    Calls,
    Posts,
    Hints,
    Ticker,
    Cutaways,
}
const N: usize = Is::Cutaways as usize + 1;

enum Kind {
    /// One of these.
    Pick(&'static [&'static str]),
    /// From, to, so much at a time, and what it is counted in.
    Slide(i32, i32, i32, &'static str),
}
use Kind::{Pick, Slide};

impl Kind {
    fn within(&self, v: i32) -> i32 {
        match self {
            Pick(l) => v.clamp(0, l.len() as i32 - 1),
            Slide(a, b, ..) => v.clamp(*a, *b),
        }
    }
}

struct Row {
    is: Is,
    tab: usize,
    name: &'static str,
    what: &'static str,
    kind: Kind,
    usual: i32,
}

pub const TABS: [&str; 8] = ["GRAPHICS", "LIGHTING", "PERFORMANCE", "SOUND", "CONTROLS", "KEYS", "CAMERA", "GAME"];
/// The page that only says which key does what ([`KEYS`]).
pub const KEYS_: usize = 5;
const SWITCH: Kind = Pick(&["OFF", "ON"]);
pub const CAPS: [u32; 11] = [0, 30, 60, 75, 90, 100, 120, 144, 165, 200, 240];

const fn row(is: Is, tab: usize, name: &'static str, kind: Kind, usual: i32, what: &'static str) -> Row {
    Row { is, tab, name, what, kind, usual }
}

const ROWS: [Row; N] = [
    row(Is::Quality, 0, "QUALITY", Pick(&["LOW", "MEDIUM", "HIGH", "ULTRA", "CUSTOM"]), 2, "Sets all graphics options at once. It shows CUSTOM when you change one of them yourself."),
    row(Is::Grass, 0, "GRASS", Pick(&["OFF", "LOW", "MEDIUM", "HIGH", "ULTRA"]), 3, "How many grass blades are drawn, and how far away. Costs the most performance."),
    row(Is::Crowd, 0, "CROWD", Pick(&["NOBODY", "THIN", "HALF", "FULL"]), 3, "How many people are in the stands."),
    row(Is::Shadows, 0, "SHADOWS", Pick(&["OFF", "LOW", "HIGH"]), 2, "Quality of the shadows from the sun and floodlights."),
    row(Is::Corners, 0, "AMBIENT OCCLUSION", SWITCH, 1, "Soft shading in corners and where objects touch."),
    row(Is::Clouds, 0, "CLOUDS", SWITCH, 1, "Clouds over the stadium, and their shadows on the grass."),
    row(Is::Hours, 1, "TIME OF DAY", Pick(&["DAY", "DUSK", "NIGHT"]), 0, "Which time of day the lighting options below change."),
    row(Is::Same, 1, "SAME AT ANY TIME", SWITCH, 0, "ON uses the same lighting options for day, dusk and night."),
    row(Is::Fog, 1, "HAZE", Slide(0, 200, 10, "%"), 100, "How thick the fog is, and the light beams in it."),
    row(Is::Bloom, 1, "BLOOM", Slide(0, 200, 10, "%"), 100, "How much bright objects glow."),
    row(Is::Glare, 1, "GLARE", Slide(0, 200, 10, "%"), 100, "The rays around floodlights and the sun."),
    row(Is::Smears, 0, "MOTION BLUR", Slide(0, 150, 10, "%"), 100, "Blurs fast movement. The player you follow stays sharp. 0 turns it off."),
    row(Is::Focus, 0, "DEPTH OF FIELD", Slide(0, 150, 10, "%"), 100, "Blurs the distant background, more in replays. 0 turns it off."),
    row(Is::Bright, 1, "BRIGHTNESS", Slide(-10, 10, 1, ""), 0, "How bright the field is."),
    row(Is::Contrast, 1, "CONTRAST", Slide(-10, 10, 1, ""), 0, "The difference between light and dark."),
    row(Is::Color, 1, "COLOR", Slide(0, 160, 10, "%"), 100, "How strong the colors are. 0 is black and white."),
    row(Is::Edges, 1, "VIGNETTE", Slide(0, 200, 10, "%"), 100, "Darkens the edges of the screen."),
    row(Is::Full, 2, "FULL SCREEN", SWITCH, 0, "Full screen or a window. Key: F11."),
    row(Is::Vsync, 2, "V-SYNC", Pick(&["OFF", "FAST", "ADAPTIVE", "ON"]), 3, "ON: no tearing. ADAPTIVE: no tearing unless the frame rate drops. FAST: no frame limit, no tearing. OFF: lowest delay, can tear."),
    row(Is::Cap, 2, "FRAME LIMIT", Pick(&["NONE", "30", "60", "75", "90", "100", "120", "144", "165", "200", "240"]), 0, "The highest frame rate allowed. Lower keeps the graphics card cooler and quieter."),
    row(Is::Quick, 2, "LOW LATENCY", SWITCH, 1, "Shortens the delay between your input and the screen."),
    row(Is::Dlss, 2, "NVIDIA DLSS", Pick(&["OFF", "PERFORMANCE", "BALANCED", "QUALITY", "DLAA"]), 0, "Higher frame rate with a sharp image, on NVIDIA RTX cards."),
    row(Is::Scale, 2, "RENDER SCALE", Pick(&["50%", "58%", "67%", "100%"]), 3, "The resolution the game world is drawn at. Lower is faster and blurrier. Menus stay sharp."),
    row(Is::Samples, 2, "ANTI-ALIASING", Pick(&["OFF", "2X", "4X", "8X"]), 2, "Smooths jagged edges. Higher is smoother and slower."),
    row(Is::Sharp, 2, "SHARPNESS", Slide(0, 100, 10, "%"), 30, "Sharpens the image."),
    row(Is::Detail, 2, "DISTANT DETAIL", Pick(&["LOW", "MEDIUM", "HIGH"]), 2, "How detailed distant objects are."),
    row(Is::Cameras, 2, "STADIUM SCREENS", Pick(&["SCORE ONLY", "LIVE CAMERAS"]), 1, "LIVE CAMERAS shows the game on the stadium screens and costs performance."),
    row(Is::Rate, 2, "SHOW FRAME RATE", SWITCH, 0, "Shows frames per second and frame time at the top of the screen."),
    row(Is::Sound, 3, "SOUND", SWITCH, 1, "Turns all sound on or off. Key: M."),
    row(Is::Loud, 3, "VOLUME", Slide(0, 100, 5, "%"), 80, "The volume of all sound."),
    row(Is::Air, 3, "STADIUM", Slide(0, 200, 10, "%"), 100, "Volume of the outdoor ambience in the stadium."),
    row(Is::Steps, 3, "FOOTSTEPS", Slide(0, 200, 10, "%"), 100, "Volume of footsteps."),
    row(Is::Hits, 3, "HITS", Slide(0, 200, 10, "%"), 100, "Volume of tackles, falls, slides and catches."),
    row(Is::Rooms, 3, "INDOORS", Slide(0, 200, 10, "%"), 100, "Volume of the ambience in garages and other rooms."),
    row(Is::Clicks, 3, "BUTTONS", Slide(0, 200, 10, "%"), 100, "Volume of menu clicks."),
    row(Is::Ears, 3, "LISTENING ON", Pick(&["SPEAKERS", "HEADPHONES"]), 1, "HEADPHONES adds sound from above, below and behind."),
    row(Is::Behind, 3, "SOUND IN BACKGROUND", Pick(&["OFF", "ON"]), 1, "Keep playing sound while another window is active."),
    row(Is::Mouse, 4, "MOUSE SPEED", Slide(-9, 9, 1, ""), 0, "How fast the mouse turns the camera. Keys: [ and ]."),
    row(Is::Stick, 4, "RIGHT STICK SPEED", Slide(30, 200, 10, "%"), 100, "How fast the right stick turns the camera."),
    row(Is::Loose, 4, "DEAD ZONE", Slide(4, 40, 2, "%"), 16, "How far a stick must move before it counts. Raise it if your stick drifts."),
    row(Is::Upside, 4, "INVERT LOOK", SWITCH, 0, "Reverses up and down for the mouse and the right stick."),
    row(Is::Rumble, 4, "RUMBLE", Slide(0, 100, 10, "%"), 100, "How strongly the controller vibrates on hits."),
    row(Is::Hints, 4, "CONTROL HINTS", SWITCH, 1, "Shows the controls at the bottom of the screen. Key: H."),
    row(Is::Plays, 6, "CAMERA WHEN YOU PLAY", Pick(&["BEHIND", "BROADCAST", "SIDELINE", "FIRST PERSON"]), 0, "The camera a game starts with when you play. C changes it during a game."),
    row(Is::Watches, 6, "CAMERA WHEN YOU WATCH", Pick(&["BEHIND", "BROADCAST", "SIDELINE", "FIRST PERSON"]), 1, "The camera a game starts with when you only watch."),
    row(Is::Cockpit, 6, "COCKPIT VIEW", Slide(80, 130, 5, ""), 120, "Field of view in first person, in degrees."),
    row(Is::Sways, 6, "COCKPIT ROLL", Slide(0, 100, 10, "%"), 100, "How much the first person view tilts with the unit's head."),
    row(Is::Shakes, 6, "CAMERA SHAKE", Slide(0, 150, 10, "%"), 100, "How much hits shake the camera."),
    row(Is::Back, 6, "CAMERA DISTANCE", Slide(70, 160, 5, "%"), 100, "How far the camera is behind your player."),
    row(Is::Wide, 6, "FIELD OF VIEW", Slide(80, 140, 5, "%"), 100, "Field of view in third person, in degrees."),
    row(Is::Size, 7, "INTERFACE SIZE", Slide(80, 130, 5, "%"), 100, "Size of the score, cards and hints during a game."),
    row(Is::Cards, 7, "PLAYER CARDS", SWITCH, 1, "Shows the player cards at the bottom right."),
    row(Is::Pilots, 7, "PILOTS IN THE CARDS", SWITCH, 1, "Shows the pilot live in each player card."),
    row(Is::Named, 7, "NAMES WITH PLAY ART", SWITCH, 1, "Shows player names while you hold SHIFT (RT) before the snap."),
    row(Is::Worn, 7, "DAMAGE INDICATOR", SWITCH, 1, "Shows the ball carrier's wear and tear at the bottom left."),
    row(Is::Routes, 7, "PLAY ART", SWITCH, 1, "Shows your play on the field while you hold SHIFT (RT) before the snap."),
    row(Is::Calls, 7, "PLAY SELECTION", Pick(&["WITH X", "ON OFFENSE", "ALWAYS"]), 2, "When the play menu opens by itself. On offense nobody lines up before you pick, and X opens the menu too."),
    row(Is::Posts, 7, "SOCIAL MEDIA POSTS", SWITCH, 1, "Shows fan posts at the top right during league games."),
    row(Is::Ticker, 7, "SCORE TICKER", SWITCH, 1, "Shows scores of other live games at the bottom of the screen."),
    row(Is::Cutaways, 7, "HIGHLIGHT CUTAWAYS", SWITCH, 1, "Shows big plays from other live games between two plays."),
];

#[cfg(not(test))]
static NOW: [AtomicI32; N] = [const { AtomicI32::new(i32::MIN) }; N];
#[cfg(not(test))]
fn now(is: Is) -> &'static AtomicI32 {
    &NOW[is as usize]
}
/// (Tests run side by side: each has its own.)
#[cfg(test)]
fn now(is: Is) -> &'static AtomicI32 {
    thread_local!(static OWN: &'static [AtomicI32; N] = Box::leak(Box::new([const { AtomicI32::new(i32::MIN) }; N])));
    &OWN.with(|o| *o)[is as usize]
}
/// Goes up with every change.
static TURN: AtomicU32 = AtomicU32::new(0);

// ---- What day, dusk and night have by themselves ----
/// Those that go by the time of day.
const LIGHTS: [Is; 7] = [Is::Fog, Is::Bloom, Is::Glare, Is::Bright, Is::Contrast, Is::Color, Is::Edges];
const HOURS: [&str; 3] = ["DAY", "DUSK", "NIGHT"];
/// By day everything is bright already; at night little is.
const GLOWS: [i32; 3] = [60, 100, 130];

type Apart = [[AtomicI32; LIGHTS.len()]; 3];
#[cfg(not(test))]
fn apart() -> &'static Apart {
    static ALL: Apart = [const { [const { AtomicI32::new(i32::MIN) }; LIGHTS.len()] }; 3];
    &ALL
}
#[cfg(test)]
fn apart() -> &'static Apart {
    thread_local!(static OWN: &'static Apart = Box::leak(Box::new([const { [const { AtomicI32::new(i32::MIN) }; LIGHTS.len()] }; 3])));
    OWN.with(|o| *o)
}
fn lights(is: Is) -> Option<usize> {
    LIGHTS.iter().position(|l| *l == is)
}
fn usual_at(is: Is, hour: usize) -> i32 {
    if is == Is::Bloom { GLOWS[hour] } else { row_of(is).usual }
}
fn usual(is: Is) -> i32 {
    if lights(is).is_some() { usual_at(is, hour()) } else { row_of(is).usual }
}
fn at(is: Is, k: usize, hour: usize) -> i32 {
    let v = apart()[hour][k].load(Relaxed);
    if v == i32::MIN { usual_at(is, hour) } else { v }
}
/// Which time of day it is about.
pub fn hour() -> usize {
    of(Is::Hours).clamp(0, 2) as usize
}
/// It is this one from now on (nothing has been changed by that).
pub fn at_hour(h: usize) {
    now(Is::Hours).store(h.min(2) as i32, Relaxed);
}

fn row_of(is: Is) -> &'static Row {
    ROWS.iter().find(|r| r.is == is).unwrap_or(&ROWS[0])
}

/// What it is set to: which one of the list, or how much.
pub fn of(is: Is) -> i32 {
    if let Some(k) = lights(is) {
        return at(is, k, hour());
    }
    let v = now(is).load(Relaxed);
    if v == i32::MIN { row_of(is).usual } else { v }
}
pub fn on(is: Is) -> bool {
    of(is) != 0
}
/// What one of those that are apart for each time of day is set to for this one (any other: what it is).
pub fn of_at(is: Is, hour: usize) -> i32 {
    lights(is).map_or_else(|| of(is), |k| at(is, k, hour))
}
/// As a share: 100 % is 1.
pub fn part(is: Is) -> f32 {
    of(is) as f32 * 0.01
}
pub fn turn() -> u32 {
    TURN.load(Relaxed)
}

pub fn put(is: Is, v: i32) {
    let v = row_of(is).kind.within(v);
    if let Some(k) = lights(is) {
        for h in (0..3).filter(|h| on(Is::Same) || *h == hour()) {
            if at(is, k, h) != v {
                apart()[h][k].store(v, Relaxed);
                TURN.fetch_add(1, Relaxed);
            }
        }
    } else if v != of(is) {
        now(is).store(v, Relaxed);
        TURN.fetch_add(1, Relaxed);
    }
}

/// The same at any time of day (`v`: what each has).
fn put_all(is: Is, v: impl Fn(usize) -> i32) {
    let Some(k) = lights(is) else { return put(is, v(0)) };
    for h in 0..3 {
        apart()[h][k].store(v(h), Relaxed);
    }
    TURN.fetch_add(1, Relaxed);
}

/// The settings each quality stands for: low, medium, high, ultra.
const SETS: [(Is, [i32; 4]); 11] = [
    (Is::Grass, [1, 2, 3, 4]),
    (Is::Crowd, [1, 2, 3, 3]),
    (Is::Shadows, [1, 1, 2, 2]),
    (Is::Corners, [0, 1, 1, 1]),
    (Is::Clouds, [0, 1, 1, 1]),
    (Is::Glare, [0, 100, 100, 100]),
    (Is::Smears, [0, 0, 100, 100]),
    (Is::Focus, [0, 0, 100, 100]),
    (Is::Samples, [1, 2, 2, 3]),
    (Is::Detail, [0, 1, 2, 2]),
    (Is::Cameras, [0, 1, 1, 1]),
];

/// Changes one, and whatever goes with it.
fn change(is: Is, v: i32) {
    put(is, v);
    if is == Is::Quality {
        let q = of(is) as usize;
        SETS.iter().filter(|_| q < 4).for_each(|(i, v)| put_all(*i, |_| v[q]));
    } else if SETS.iter().any(|s| s.0 == is) {
        put(Is::Quality, (0..4).find(|q| SETS.iter().all(|(i, v)| lights(*i).map_or(of(*i) == v[*q], |k| (0..3).all(|h| at(*i, k, h) == v[*q])))).unwrap_or(4) as i32);
    }
    if is == Is::Same && on(is) {
        LIGHTS.iter().for_each(|l| { let v = of(*l); put_all(*l, |_| v) });
    }
}

/// The same from somewhere else than the page, and kept.
pub fn choose(is: Is, v: i32) {
    change(is, v);
    save();
}

/// Has the graphics card do as is set. (The light over the field: [`crate::light::falls`].)
pub fn fit(r: &mut Renderer) {
    r.quality.grass = [0.0, 0.45, 0.7, 1.0, 1.6][of(Is::Grass) as usize];
    r.quality.shadow = if of(Is::Shadows) == 2 { 1.0 } else { 0.4 };
    r.quality.coarse = [3.0, 1.7, 1.0][of(Is::Detail) as usize];
    let with = dlss();
    // (DLSS leaves less to sharpen, and sees to the edges by itself.)
    r.sharpen = if with { part(Is::Sharp) } else { (2.5 * part(Is::Sharp)).min(1.0) };
    r.set_samples(if with { 1 } else { 1 << of(Is::Samples) });
    let how = if with { [Upscale::Speed, Upscale::Balanced, Upscale::Quality, Upscale::Native][of(Is::Dlss) as usize - 1] } else { [Upscale::Speed, Upscale::Balanced, Upscale::Quality, Upscale::Off][of(Is::Scale) as usize] };
    if with != r.with_dlss() || with && how != r.upscale() {
        crate::dlss::turns();
    }
    r.dlss(with);
    r.set_upscale(how);
    r.track(on(Is::Smears));
}

/// Whether DLSS makes the picture: it is wanted, and can be had.
pub fn dlss() -> bool {
    on(Is::Dlss) && crate::dlss::now() == crate::dlss::Is::Ready
}

/// How pictures meet the screen.
pub fn pacing() -> Pacing {
    Pacing { vsync: [Vsync::Off, Vsync::Fast, Vsync::Adaptive, Vsync::On][of(Is::Vsync) as usize], cap: CAPS[of(Is::Cap) as usize], low_latency: on(Is::Quick) }
}

/// The next one in the list or the next step; round again at the end if `round`.
fn step(is: Is, by: i32, round: bool) {
    let (least, most, each) = match row_of(is).kind {
        // (Nobody picks CUSTOM: it comes by itself.)
        Pick(l) => (0, l.len() as i32 - 1 - (is == Is::Quality) as i32, 1),
        Slide(a, b, s, _) => (a, b, s),
    };
    // (What isn't there can't be chosen; what fell can be asked for again.)
    if is == Is::Dlss && crate::dlss::word().is_some() {
        return crate::dlss::again();
    }
    let v = of(is) + by * each;
    change(is, if v > most { if round { least } else { most } } else if v < least { if round { most } else { least } } else { v });
}

/// What it says beside its name.
fn says(is: Is) -> String {
    let v = of(is);
    match is {
        Is::Dlss if let Some(w) = crate::dlss::word() => return w.into(),
        Is::Scale | Is::Samples if dlss() => return "BY DLSS".into(),
        _ => {}
    }
    named(is, v)
}

/// The same as the file has it.
fn named(is: Is, v: i32) -> String {
    match row_of(is).kind {
        Pick(l) => l[(v.max(0) as usize).min(l.len() - 1)].into(),
        Slide(a, _, _, "") if a < 0 && v != 0 => format!("{v:+}"),
        Slide(_, _, _, unit) => format!("{v}{unit}"),
    }
}

// ---- Kept in a file ----
fn file() -> Option<PathBuf> {
    russet_core::cache::folder().map(|f| f.with_file_name("margins-settings.txt"))
}

/// A line for each that isn't as usual.
fn written() -> String {
    let each = LIGHTS.iter().enumerate().flat_map(|(k, is)| (0..3).filter(move |h| at(*is, k, *h) != usual_at(*is, *h)).map(move |h| format!("{is:?} {} = {}\n", HOURS[h], at(*is, k, h))));
    ROWS.iter().filter(|r| r.is != Is::Hours && lights(r.is).is_none() && of(r.is) != r.usual).map(|r| match r.kind {
        // (By its word: the list may grow.)
        Pick(_) => format!("{:?} = {}\n", r.is, named(r.is, of(r.is))),
        Slide(..) => format!("{:?} = {}\n", r.is, of(r.is)),
    }).chain(each).collect()
}

fn read(text: &str, does: fn(Is, i32)) {
    for (name, v) in text.lines().filter_map(|l| l.split_once('=')) {
        // (With a time of day behind it, or for all of them.)
        let (name, when) = name.trim().split_once(' ').map_or((name.trim(), None), |(n, h)| (n, HOURS.iter().position(|x| x.eq_ignore_ascii_case(h.trim()))));
        let Some(r) = ROWS.iter().find(|r| format!("{:?}", r.is).eq_ignore_ascii_case(name)) else { continue };
        // (As some of them were called before build 43.)
        let v = match v.trim() { "QUIET" => "OFF", "GOES ON" => "ON", "YOUR OWN" => "CUSTOM", v => v };
        let v = match r.kind {
            Pick(l) => l.iter().position(|w| w.eq_ignore_ascii_case(v)).map(|k| k as i32),
            Slide(..) => v.parse().ok(),
        };
        let Some(v) = v else { continue };
        match (lights(r.is), r.kind.within(v)) {
            (None, _) => does(r.is, v),
            (Some(k), v) => {
                (0..3).filter(|h| when.is_none_or(|w| w == *h)).for_each(|h| apart()[h][k].store(v, Relaxed));
                TURN.fetch_add(1, Relaxed);
            }
        }
    }
}

/// Reads what was set the last time. (MARGINS_SET=Grass=LOW,Bright=3: for once.)
pub fn load() {
    if let Some(t) = file().and_then(|f| std::fs::read_to_string(f).ok()) {
        read(&t, put);
    } else if let Some(t) = russet_core::cache::folder().and_then(|f| std::fs::read_to_string(f.with_file_name("margins-mouse.txt")).ok()) {
        // (Before there was a page of them there were three.)
        let off = |w: &str| t.lines().any(|l| l.trim() == w);
        put(Is::Mouse, t.lines().next().and_then(|l| l.trim().parse().ok()).unwrap_or(0));
        [(Is::Smears, "no motion blur"), (Is::Focus, "no depth of field")].into_iter().filter(|x| off(x.1)).for_each(|x| change(x.0, 0));
    }
    once();
}
pub fn once() {
    if let Ok(t) = std::env::var("MARGINS_SET") {
        read(&t.replace(',', "\n"), change);
    }
}

pub fn save() {
    if let Some(f) = file() {
        let _ = f.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(f, written());
    }
}

// ---- The page ----
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Tab(usize),
    Row(usize),
    /// The next one, or the one before.
    By(usize, i32),
    /// Along the line of a slide: so many hundredths.
    To(usize, i32),
    /// This page as it usually is.
    Usual,
    Leave,
}

#[derive(Default)]
pub struct Settings {
    pub open: bool,
    /// Over a game that waits: what is changed shows at once beside the page.
    pub over: bool,
    tab: usize,
    /// Which row; the one after the last puts this page back.
    row: usize,
    places: Vec<([f32; 4], Does)>,
    /// The line of a slide that is held.
    held: Option<([f32; 4], usize)>,
    was: Hands,
    since: f32,
    watch: Watch,
}

fn rows(tab: usize) -> impl Iterator<Item = &'static Row> {
    ROWS.iter().filter(move |r| r.tab == tab)
}

impl Settings {
    pub fn show(&mut self, over: bool, hands: Hands) {
        *self = Settings { open: true, over, tab: self.tab, was: hands, ..Default::default() };
    }

    /// The page about the keys.
    pub fn keys(&mut self) {
        self.act(Does::Tab(KEYS_));
    }

    pub fn shut(&mut self) {
        (self.open, self.held) = (false, None);
        self.places.clear();
        // (The light goes back to the time of day it really is.)
        TURN.fetch_add(1, Relaxed);
        save();
    }

    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Does> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|(r, d)| match d {
            Does::To(k, _) => Does::To(*k, (100.0 * (m[0] - r[0]) / r[2]).round() as i32),
            d => *d,
        })
    }

    /// The mouse goes down on a line, along it, and up again.
    pub fn grabs(&mut self, m: Option<[f32; 2]>) {
        if let (Some(m), Some(Does::To(k, _))) = (m, self.under(m)) {
            self.held = self.places.iter().find(|(r, d)| matches!(d, Does::To(j, _) if *j == k) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| (x.0, k));
        }
    }
    pub fn drags(&mut self, m: Option<[f32; 2]>) {
        if let (Some((r, k)), Some(m)) = (self.held, m) {
            self.act(Does::To(k, (100.0 * (m[0] - r[0]) / r[2]).round().clamp(0.0, 100.0) as i32));
        }
    }
    pub fn lets_go(&mut self) {
        self.held = None;
    }

    /// What is new in the hands: up and down for the rows, to the sides for what they are at, the shoulders for the pages.
    pub fn asks(&mut self, h: Hands) -> Vec<Does> {
        use margins::{A, AGAIN, B, JUKE_LEFT, JUKE_RIGHT, LB, RB, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let fresh = h.buttons & !was.buttons;
        let n = rows(self.tab).count() as i32 + 1;
        let mut out = Vec::new();
        let page = (fresh & (JUKE_RIGHT | RB) != 0) as i32 - (fresh & (JUKE_LEFT | LB) != 0) as i32;
        if page != 0 {
            out.push(Does::Tab((self.tab as i32 + page).rem_euclid(TABS.len() as i32) as usize));
        }
        let by = step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]);
        if by != 0 {
            out.push(Does::Row((self.row as i32 - by.signum()).rem_euclid(n) as usize));
        }
        let to = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]);
        if to != 0 {
            out.push(Does::By(self.row, to.signum()));
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.push(if self.row as i32 == n - 1 { Does::Usual } else { Does::By(self.row, 2) });
        }
        if fresh & B != 0 {
            out.push(Does::Leave);
        }
        out
    }

    pub fn act(&mut self, d: Does) {
        let n = rows(self.tab).count();
        match d {
            Does::Tab(t) if t < TABS.len() => (self.tab, self.row, self.since) = (t, 0, self.since.min(0.1)),
            Does::Row(k) => self.row = k.min(n),
            Does::By(k, by) => {
                if let Some(r) = rows(self.tab).nth(k) {
                    self.row = k;
                    // (Two at once: the key that only goes on, round and round.)
                    step(r.is, by.signum(), by == 2);
                }
            }
            Does::To(k, at) => {
                if let Some(r) = rows(self.tab).nth(k) && let Slide(a, b, s, _) = r.kind {
                    self.row = k;
                    let v = a as f32 + (b - a) as f32 * at as f32 * 0.01;
                    change(r.is, a + ((v - a as f32) / s as f32).round() as i32 * s);
                }
            }
            Does::Usual => {
                self.row = n;
                for r in rows(self.tab).filter(|r| r.is != Is::Hours) {
                    if lights(r.is).is_some() { put_all(r.is, |h| usual_at(r.is, h)) } else { change(r.is, r.usual) }
                }
            }
            Does::Tab(_) => {}
            Does::Leave => self.shut(),
        }
    }

    pub fn draw(&mut self, out: &mut Out, size: (f32, f32), hot: Option<Does>, keys: bool, dt: f32) {
        let k = crate::ui::scale(size).min(size.0 / 1500.0);
        self.since += dt;
        self.watch.step(dt);
        self.places.clear();
        let since = self.since;
        let band = 172.0 * k;
        let (x, w) = (band + 56.0 * k, 860.0 * k);
        // (Beside it the game can be seen, or whoever stands in the dark.)
        rect(out, 0.0, 0.0, x + w + 56.0 * k, size.1, see(INK, if self.over { 0.90 } else { 0.96 }));
        banner(out, band, "SETTINGS", if self.over { "MARGINS / GAME PAUSED" } else { "MARGINS" }, size, k, since);
        // The pages.
        // (Each as wide as its word, and the same air for all of them.)
        let face = Face::Bold.at(13.0 * k);
        let words = TABS.map(|t| crate::kit::wide(face, t));
        let air = ((w - 6.0 * k * (TABS.len() - 1) as f32 - words.iter().sum::<f32>()) / TABS.len() as f32).max(0.0);
        let mut tx = x;
        let (ty, th) = (38.0 * k, 42.0 * k);
        for (i, name) in TABS.into_iter().enumerate() {
            let (one, act) = (words[i] + air, Does::Tab(i));
            let (own, over) = (i == self.tab, hot == Some(act));
            rect(out, tx, ty, one, th, see(if own { LIT } else if over { ROW } else { PANEL }, 1.0));
            center(out, face, name, tx + one * 0.5, ty + th * 0.5, see(if own { INK } else { BONE }, 1.0));
            self.places.push(([tx, ty, one, th], act));
            tx += one + 6.0 * k;
        }
        if self.tab == KEYS_ {
            let from = out.len();
            keys_page(out, [x, 108.0 * k, w, size.1 - 178.0 * k], k, keys);
            comes(out, from, [x, 108.0 * k, w, size.1 - 178.0 * k], since - 0.05, 9.0, k, LIT);
        } else {
            self.rows(out, size, hot, k, x, w);
        }
        self.below(out, size, hot, keys, k, x);
    }

    /// The rows of a page, and what the chosen one does.
    fn rows(&mut self, out: &mut Out, size: (f32, f32), hot: Option<Does>, k: f32, x: f32, w: f32) {
        let since = self.since;
        // A row each: what it is called, and what it is at.
        let list: Vec<&Row> = rows(self.tab).collect();
        let n = list.len();
        self.row = self.row.min(n);
        let head = 146.0 * k;
        let foot = 206.0 * k;
        let high = ((size.1 - head - foot) / (n + 1) as f32).min(52.0 * k).floor();
        heading(out, TABS[self.tab], n, x, head - 32.0 * k, w, k);
        let chose = self.watch.since("row", (self.tab * 100 + self.row) as u64);
        for i in 0..=n {
            let y = head + high * i as f32 + if i == n { 8.0 * k } else { 0.0 };
            let (h, own) = (high - 4.0 * k, i == self.row);
            let cy = y + h * 0.5;
            let from = out.len();
            let mut over = matches!(hot, Some(Does::Row(j) | Does::By(j, _) | Does::To(j, _)) if j == i) && i < n;
            let ink = |own: bool| if own { (INK, INK) } else { (BONE, DIM) };
            if i == n {
                over = hot == Some(Does::Usual);
                rect(out, x, y, w, h, see(if own { LIT } else if over { ROW } else { PANEL }, 1.0));
                mid(out, Face::Bold.at(14.0 * k), "RESET THIS PAGE", x + 24.0 * k, cy, see(ink(own).0, 1.0));
                self.places.push(([x, y, w, h], Does::Usual));
            } else {
                let r = list[i];
                rect(out, x, y, w, h, see(if own { LIT } else if over { ROW } else { PANEL }, 1.0));
                self.places.push(([x, y, w, h], Does::Row(i)));
                let (a, b) = ink(own);
                mid(out, Face::Bold.at(14.0 * k), r.name, x + 24.0 * k, cy, see(a, 1.0));
                if of(r.is) != usual(r.is) && r.is != Is::Hours {
                    // (Not as usual: a dot before it.)
                    rect(out, x + 9.0 * k, cy - 3.0 * k, 6.0 * k, 6.0 * k, see(a, 1.0));
                }
                let word = says(r.is);
                let turned = self.watch.since(r.name, word.bytes().fold(7u64, |h, b| h.wrapping_mul(31) + b as u64));
                let (cx, cw) = (x + 420.0 * k, w - 420.0 * k - 12.0 * k);
                let arrow = 44.0 * k;
                for (j, by) in [-1, 1].into_iter().enumerate() {
                    let act = Does::By(i, by);
                    let ax = cx + j as f32 * (cw - arrow);
                    let lit = hot == Some(act);
                    if lit {
                        rect(out, ax, y + 3.0 * k, arrow, h - 6.0 * k, see(if own { INK } else { LIT }, 1.0));
                    }
                    chevron(out, ax + arrow * 0.5, cy, 13.0 * k, by as f32, see(if lit { if own { LIT } else { INK } } else { b }, 1.0));
                    self.places.push(([ax, y, arrow, h], act));
                }
                match r.kind {
                    Pick(l) => {
                        center(out, Face::Bold.at(15.0 * k), &decode(&word, turned), cx + cw * 0.5, cy - if l.len() > 2 { 4.0 * k } else { 0.0 }, see(a, 1.0));
                        // (How many there are, and which one it is.)
                        if l.len() > 2 {
                            let (d, g) = (16.0 * k, 4.0 * k);
                            let x0 = cx + cw * 0.5 - (l.len() as f32 * (d + g) - g) * 0.5;
                            for j in 0..l.len() {
                                rect(out, x0 + j as f32 * (d + g), y + h - 8.0 * k, d, 3.0 * k, see(if j as i32 == of(r.is) { a } else if own { DIM } else { LINE }, 1.0));
                            }
                        }
                    }
                    Slide(least, most, ..) => {
                        let (lx, lw) = (cx + arrow + 12.0 * k, cw - 2.0 * arrow - 24.0 * k - 96.0 * k);
                        let u = (of(r.is) - least) as f32 / (most - least) as f32;
                        rect(out, lx, cy - 3.0 * k, lw, 6.0 * k, see(if own { DIM } else { LINE }, 1.0));
                        rect(out, lx, cy - 3.0 * k, lw * u, 6.0 * k, see(a, 1.0));
                        let was = lx + lw * (usual(r.is) - least) as f32 / (most - least) as f32;
                        rect(out, was - k, cy - 8.0 * k, 2.0 * k, 16.0 * k, see(b, 0.8));
                        rect(out, lx + lw * u - 5.0 * k, cy - 11.0 * k, 10.0 * k, 22.0 * k, see(a, 1.0));
                        right(out, Face::Bold.at(15.0 * k), &word, cx + cw - arrow - 12.0 * k, cy, see(a, 1.0));
                        self.places.push(([lx, y, lw, h], Does::To(i, 0)));
                    }
                }
            }
            if !own && over {
                frame(out, x, y, w, h, fine(k), see(BONE, 1.0));
            }
            let came = since - 0.05 - 0.02 * i as f32;
            comes(out, from, [x, y, w, h], if own { came.min(chose) } else { came }, 9.0, k, if own && came > chose { BONE } else { LIT });
        }
        // What the chosen one does.
        let y = size.1 - 150.0 * k;
        rect(out, x, y, w, 78.0 * k, see(PANEL, 1.0));
        rect(out, x, y, 6.0 * k, 78.0 * k, see(LIT, 1.0));
        let told = crate::dlss::what();
        let what = list.get(self.row).map_or("Puts everything on this page back to how it came.", |r| if r.is == Is::Dlss { &told } else { r.what });
        let s = Face::Mono.at(14.0 * k);
        let lines = wrap(s, what, w - 52.0 * k);
        for (j, l) in lines.iter().enumerate() {
            mid(out, s, l, x + 28.0 * k, y + 39.0 * k + 22.0 * k * (j as f32 - (lines.len() - 1) as f32 * 0.5), see(BONE, 1.0));
        }
    }

    /// The keys of the page itself.
    fn below(&mut self, out: &mut Out, size: (f32, f32), hot: Option<Does>, keys: bool, k: f32, x: f32) {
        let list = if keys { [("W S", "CHOOSE"), ("A D", "CHANGE"), ("Q E", "PAGE"), ("ESC", "DONE")] } else { [("LS", "CHOOSE"), ("LS", "CHANGE"), ("LB RB", "PAGE"), ("B", "DONE")] };
        let mut at = x;
        let (cy, high) = (size.1 - 38.0 * k, 28.0 * k);
        for (i, (key, does)) in list.into_iter().enumerate() {
            let l = crate::kit::does_wide(key, does, high);
            if i == 3 {
                let r = [at - 10.0 * k, cy - high * 0.5 - 6.0 * k, l + 20.0 * k, high + 12.0 * k];
                if hot == Some(Does::Leave) {
                    rect(out, r[0], r[1], r[2], r[3], see(ROW, 1.0));
                }
                self.places.push((r, Does::Leave));
            }
            crate::kit::does(out, key, does, at, cy, high, 1.0);
            at += l + 28.0 * k;
        }
    }
}

/// Which key does what, by when it is asked for: on the keyboard (and the mouse), on a controller, and what that is.
type Keys = (&'static str, &'static [(&'static str, &'static str, &'static str)]);
const KEYS: [Keys; 7] = [
    ("ANY TIME", &[
        ("ESC", "MENU", "PAUSE"),
        ("ENTER", "PAD UP", "ONE PLAY FORWARD"),
        ("C", "RS CLICK", "CAMERA"),
        ("WHEEL", "", "ZOOM"),
        ("B", "LS CLICK", "WEAR, SUBSTITUTES"),
        ("I", "PAD RIGHT", "AI PLAYS YOUR PLAYER"),
        ("O", "PAD LEFT", "TIME OUT"),
        ("H", "PAD DOWN", "CONTROL HINTS"),
        ("[ ]", "", "MOUSE SPEED"),
        ("M", "", "SOUND"),
        ("F11", "", "FULL SCREEN"),
        ("F8", "", "SAVE A REPORT"),
    ]),
    ("BEFORE THE SNAP", &[
        ("SHIFT", "RT", "HOLD: PLAY ART, NAMES"),
        ("X", "", "ALL PLAYS"),
        ("TAB", "Y", "IN IT: BY PLAYER"),
        ("Q E", "LB RB", "ANOTHER PLAY"),
        ("SPACE", "A", "SNAP"),
    ]),
    ("REPLAYS", &[
        ("C", "RS CLICK", "CAMERA"),
        ("V", "Y", "THEATER"),
        ("SPACE", "A", "CONTINUE"),
    ]),
    ("QUARTERBACK", &[
        ("1 TO 5", "A X Y B RB", "TAP BULLET, HOLD LOB"),
        ("SHIFT", "RT", "SCRAMBLE"),
        ("Q E", "LT RS", "JUKE"),
        ("SPACE", "LT Y", "JUMP"),
    ]),
    ("WITH THE BALL", &[
        ("SHIFT", "RT", "SPRINT"),
        ("Q E", "LT RS", "JUKE"),
        ("CLICK", "LT RS UP", "TRUCK"),
        ("RIGHT CLICK", "X", "STIFF ARM"),
        ("SPACE", "Y", "HURDLE"),
        ("F", "RB", "TUCK"),
        ("X", "LB", "TOSS IT TO AN ALLY"),
        ("T", "A", "DIVE"),
    ]),
    ("WITHOUT THE BALL", &[
        ("TAB", "LB", "SWITCH PLAYER"),
        ("CLICK", "LT RS UP", "HIT, HANDS UP"),
        ("RIGHT CLICK", "LT RS DOWN", "HIT LOW"),
        ("F", "RB", "WRAP UP, SWAT"),
        ("X", "B", "PUNCH THE BALL OUT"),
        ("T", "X", "DIVE"),
        ("SPACE", "Y", "JUMP"),
    ]),
    ("KICKS", &[
        ("SPACE", "A", "HOLD TO LOAD, LET GO"),
        ("MOUSE", "RS", "AIM"),
        ("F", "RB", "FAIR CATCH"),
    ]),
];

/// All of them, in two columns.
fn keys_page(out: &mut Out, [x, y, w, h]: [f32; 4], k: f32, typed: bool) {
    // (Three groups on the left, four on the right: about as many rows.)
    let half = (w - 24.0 * k) * 0.5;
    let sides = [&KEYS[..3], &KEYS[3..]];
    let most = sides.iter().map(|s| s.iter().map(|g| g.1.len() as f32 + 1.5).sum::<f32>()).fold(0.0, f32::max);
    let high = (h / most).min(38.0 * k);
    for (i, groups) in sides.into_iter().enumerate() {
        let (x, mut y) = (x + i as f32 * (half + 24.0 * k), y);
        for (name, list) in groups {
            mid(out, Face::Mono.at(12.0 * k), name, x, y + high * 0.62, see(LIT, 1.0));
            rect(out, x, y + high * 1.02, half, fine(k), see(BONE, 0.30));
            y += high * 1.12;
            // (Those of whatever is in the hands just now.)
            for (j, (key, what)) in list.iter().map(|l| (if typed { l.0 } else { l.1 }, l.2)).filter(|l| !l.0.is_empty()).enumerate() {
                rect(out, x, y, half, high - 2.0 * k, see(if j % 2 == 0 { PANEL } else { ROW }, 1.0));
                let c = y + high * 0.5 - k;
                let t = Face::Bold.at(high.min(32.0 * k) * 0.42);
                mid(out, t, key, x + 12.0 * k, c, see(LIT, 1.0));
                right(out, t, what, x + half - 12.0 * k, c, see(BONE, 1.0));
                y += high;
            }
            y += high * 0.38;
        }
    }
}

/// Pictures a second and how long one takes, at the upper edge.
#[derive(Default)]
pub struct Rate {
    n: u32,
    for_: f32,
    worst: f32,
    says: String,
}
impl Rate {
    pub fn draw(&mut self, out: &mut Out, size: (f32, f32), gone: f32) {
        (self.n, self.for_, self.worst) = (self.n + 1, self.for_ + gone, self.worst.max(gone));
        if self.for_ > 0.5 {
            self.says = format!("{:.0} FPS   {:.1} MS   SLOWEST {:.1}", self.n as f32 / self.for_, 1000.0 * self.for_ / self.n as f32, 1000.0 * self.worst);
            (self.n, self.for_, self.worst) = (0, 0.0, 0.0);
        }
        let k = crate::ui::scale(size);
        let t = Face::Mono.at(13.0 * k);
        let (w, h) = (wide(t, &self.says) + 24.0 * k, 26.0 * k);
        if !self.says.is_empty() {
            rect(out, (size.0 - w) * 0.5, 0.0, w, h, see(INK, 0.85));
            center(out, t, &self.says, size.0 * 0.5, h * 0.5, see(LIT, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Day, dusk and night keep what each has, in the file too, until they are to be the same.
    #[test]
    fn every_time_of_day_has_its_own_light() {
        at_hour(0);
        let day = of(Is::Bloom);
        change(Is::Bloom, 30);
        at_hour(2);
        assert!(of(Is::Bloom) > day && of(Is::Bloom) == GLOWS[2]);
        change(Is::Fog, 50);
        let text = written();
        assert!(text.contains("Bloom DAY = 30") && text.contains("Fog NIGHT = 50") && text.lines().count() == 2, "{text}");
        change(Is::Same, 1);
        at_hour(0);
        assert_eq!((of(Is::Bloom), of(Is::Fog)), (GLOWS[2], 50));
        change(Is::Same, 0);
        LIGHTS.iter().for_each(|l| put_all(*l, |h| usual_at(*l, h)));
        read(&text, put);
        assert_eq!((of(Is::Bloom), of(Is::Fog)), (30, 100));
        // (From before they were apart.)
        read("Bloom = 80", put);
        assert!([0, 1, 2].into_iter().all(|h| { at_hour(h); of(Is::Bloom) == 80 }));
        at_hour(0);
    }

    #[test]
    fn dlss_says_who_draws_and_the_file_keeps_what_was_set() {
        assert_eq!((says(Is::Dlss), says(Is::Samples), dlss()), ("OFF".into(), "4X".into(), false));
        put(Is::Dlss, 3);
        assert!(dlss() && says(Is::Dlss) == "QUALITY" && says(Is::Scale) == "BY DLSS" && says(Is::Samples) == "BY DLSS");
        put(Is::Samples, 3);
        assert!(written().contains("Dlss = QUALITY\n") && written().contains("Samples = 8X\n"), "{}", written());
        put(Is::Dlss, 0);
        assert_eq!((says(Is::Samples), dlss()), ("8X".into(), false));
    }

    #[test]
    fn every_setting_can_be_changed_kept_and_put_back() {
        // (All of them are the program's: one test for everything that changes them.)
        for (i, r) in ROWS.iter().enumerate() {
            assert!(ROWS.iter().position(|o| o.is == r.is) == Some(i) && r.tab < TABS.len() && !r.what.is_empty(), "{}", r.name);
            if let Slide(a, b, s, _) = r.kind {
                assert!((b - a) % s == 0 && (r.usual - a) % s == 0 && r.usual >= a && r.usual <= b, "{}", r.name);
            }
        }
        // As it comes, it is one of the qualities.
        assert!((0..4).any(|q| q == of(Is::Quality) as usize && SETS.iter().all(|(i, v)| of(*i) == v[q])));
        let mut s = Settings::default();
        s.show(false, Hands::default());
        for tab in 0..TABS.len() {
            s.act(Does::Tab(tab));
            let n = rows(tab).count();
            assert!((4..=16).contains(&n) || tab == KEYS_ && n == 0);
            for k in 0..n {
                let r = rows(tab).nth(k).unwrap();
                let was = of(r.is);
                s.act(Does::By(k, 2));
                assert_ne!(of(r.is), was, "{}", r.name);
                // All the way to one end, and no further.
                (0..60).for_each(|_| s.act(Does::By(k, -1)));
                let low = of(r.is);
                s.act(Does::By(k, -1));
                assert_eq!(of(r.is), low);
            }
        }
        // What the file says brings all of it back.
        at_hour(1);
        let (text, all) = (written(), ROWS.iter().map(|r| of(r.is)).collect::<Vec<_>>());
        for tab in 0..TABS.len() {
            s.act(Does::Tab(tab));
            s.act(Does::Usual);
        }
        assert!(written().is_empty(), "{}", written());
        read(&text, put);
        assert_eq!(ROWS.iter().map(|r| of(r.is)).collect::<Vec<_>>(), all);
        // A quality sets what belongs to it; one of those by itself, and it is nobody's but theirs.
        for (q, _) in ["LOW", "MEDIUM", "HIGH", "ULTRA"].into_iter().enumerate() {
            change(Is::Quality, q as i32);
            assert!(SETS.iter().all(|(i, v)| of(*i) == v[q]));
        }
        change(Is::Grass, 0);
        assert_eq!(of(Is::Quality), 4);
        change(Is::Grass, 4);
        assert_eq!(of(Is::Quality), 3);
        // Along a line with the mouse; nonsense in the file does nothing.
        s.act(Does::Tab(3));
        s.act(Does::To(1, 47));
        assert_eq!(of(Is::Loud), 45);
        read("Loud = loud\nNobody = 3\nGrass = PLASTIC\nLoud = 999\n", put);
        assert!(of(Is::Loud) == 100 && of(Is::Grass) == 4);
        for tab in 0..TABS.len() {
            s.act(Does::Tab(tab));
            s.act(Does::Usual);
        }
        s.open = false;
    }

    #[test]
    fn the_page_fits_on_every_screen() {
        for size in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1080.0), (1024.0, 768.0), (3840.0, 2160.0)] {
            let mut s = Settings { open: true, since: 9.0, ..Default::default() };
            for tab in 0..TABS.len() {
                s.act(Does::Tab(tab));
                let mut out = Vec::new();
                s.draw(&mut out, size, None, true, 0.0);
                assert!(s.places.iter().all(|(r, _)| r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1), "{size:?} {tab}");
                // The last row ends above what says what it does.
                let low = s.places.iter().filter(|p| p.1 == Does::Usual).map(|p| p.0[1] + p.0[3]).fold(0.0, f32::max);
                let k = crate::ui::scale(size).min(size.0 / 1500.0);
                assert!(low <= size.1 - 150.0 * k, "{size:?} {tab}: {low}");
            }
        }
    }
}
