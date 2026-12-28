//! What comes before a match: the menu, over a match that plays itself, and the versus screen, where two clubs stand
//! against each other until both are chosen (`scenes/versus.ron`, from `tools/gen_versus.py`).

use crate::kit::{self, BONE, DIM, Face, INK, LIME, LINE, Out, PANEL, PLATE, ROW, Watch, barcode, center, chevron, comes, corners, decode, fit, frame, mid, plate, plus, rect, right, see, up, wide, write};
use crate::pads::Hands;
use crate::ui::{banner, heading};
use glam::{Quat, Vec3};
use margins::stage::{CLUBS, FIRST};
use russet_core::components::{Name, Transform};
use russet_ecs::World;
use russet_render::{UiShape, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Hub,
    Versus,
    /// Franchise mode ([`crate::office`]).
    Office,
    /// The game itself.
    Field,
}

/// What somebody asks for in a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// This row, and what is chosen; one of the tiles beside it.
    Row(usize),
    Tile(usize),
    Go,
    Back,
    /// Another club on this side: the next one, or the one before.
    Club(usize, i32),
}

/// What a tile does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Franchise,
    Match { eleven: bool },
    /// Something the window sees to: sound, full screen, the mouse.
    Set(Set),
    /// Nothing yet.
    Soon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    Sound,
    Full,
    Mouse,
}

/// A row of the menu: what it is called, whether it is one of the large ones, and the tiles beside it (a name, what it
/// is, where it leads).
struct Mode {
    name: &'static str,
    large: bool,
    tiles: &'static [(&'static str, &'static str, Way)],
}

const MODES: [Mode; 11] = [
    Mode { name: "FRANCHISE", large: true, tiles: &[("YOUR LEAGUES", "Eight clubs that run themselves: trades, contracts, sackings, the draft, the papers. Watch any game, let seasons go by, or take a club over.", Way::Franchise)] },
    Mode { name: "QUICK PLAY", large: true, tiles: &[("11 ON 11", "Full teams, runs and passes.", Way::Match { eleven: true }), ("7 ON 7", "Open field, passes, seven a side.", Way::Match { eleven: false })] },
    Mode { name: "SUPERSTAR", large: true, tiles: &[("ONE CAREER", "One pilot, one agon unit, from the draft to the last season.", Way::Soon)] },
    Mode { name: "HEAD TO HEAD", large: true, tiles: &[("TWO PEOPLE", "One club each, on one screen or two.", Way::Soon)] },
    Mode { name: "DREAM TEAM", large: true, tiles: &[("ANYBODY, TOGETHER", "The best of every league you have run, in one line-up.", Way::Soon)] },
    Mode { name: "TRAINING CAMP", large: false, tiles: &[("DRILLS", "Every move by itself, as often as you like. For now they are in a match: pause it and press P.", Way::Soon)] },
    Mode { name: "CREATION CENTER", large: false, tiles: &[("CLUBS OF YOUR OWN", "Names, colors, logos, a garage. For now every pilot and unit in a franchise can be made over.", Way::Soon)] },
    Mode { name: "NEWS", large: false, tiles: &[("NOTHING NEW", "What has changed, build by build.", Way::Soon)] },
    Mode { name: "EXTRAS", large: false, tiles: &[("THE SHELF", "Trophies, records, the best plays.", Way::Soon)] },
    Mode { name: "SETTINGS", large: false, tiles: &[("SOUND", "On or off. M does it too.", Way::Set(Set::Sound)), ("FULL SCREEN", "The whole screen or a window. F11 does it too.", Way::Set(Set::Full)), ("MOUSE", "How quickly it turns the view.", Way::Set(Set::Mouse))] },
    Mode { name: "ACCESSIBILITY", large: false, tiles: &[("EASIER TO SEE AND HOLD", "Colors, sizes, fewer keys.", Way::Soon)] },
];

/// A club that comes in while the one before it goes.
#[derive(Clone, Copy)]
struct Side {
    now: u32,
    before: u32,
    /// Seconds since it was chosen.
    since: f32,
}

pub struct Menu {
    pub at: Screen,
    row: usize,
    /// Which of its tiles is chosen, and whether the hands are on the tiles.
    tile: usize,
    beside: bool,
    /// What the settings are at just now: sound, full screen, the mouse.
    pub sets: [String; 3],
    /// Where somebody's portrait goes on the first screen (pixels), and who they are.
    pub star: Option<[f32; 4]>,
    pub who: (String, String),
    sides: [Side; 2],
    clock: f32,
    /// Since this screen came up.
    since: f32,
    /// Where something can be pressed: x, y, wide, high.
    places: Vec<([f32; 4], Act)>,
    /// What stands on the versus screen is there; and somebody already waits for it.
    pub ready: bool,
    /// Something to know, and the key that has to do with it (at the top of the first screen).
    pub news: Option<(&'static str, &'static str)>,
    waits: bool,
    /// How long ago what changed.
    watch: Watch,
    /// What goes on behind it, for the line under it.
    pub feed: String,
    /// The hands a frame ago, for what is new in them.
    was: Hands,
}

/// How long a club takes to come in (s).
const COMES: f32 = 0.55;
/// Half as wide as a wall, and where a robot and its pilot stand from the middle.
const WALL: f32 = 2.2;
const BOT: f32 = 1.28;
const PILOT: f32 = 2.08;

fn ease(u: f32) -> f32 {
    let u = 1.0 - u.clamp(0.0, 1.0);
    1.0 - u * u * u
}

impl Menu {
    pub fn new(at: Screen) -> Menu {
        let side = |now| Side { now, before: now, since: 9.0 };
        Menu { at, row: 0, tile: 0, beside: false, sets: Default::default(), star: None, who: Default::default(), sides: FIRST.map(side), clock: 0.0, since: 0.0, places: Vec::new(), ready: false, news: None, waits: false, watch: Watch::default(), feed: String::new(), was: Hands::default() }
    }

    pub fn clubs(&self) -> [u32; 2] {
        [self.sides[0].now, self.sides[1].now]
    }

    /// Whether it is to be eleven on each side.
    pub fn eleven(&self) -> bool {
        matches!(self.way(), Way::Match { eleven: true })
    }

    fn way(&self) -> Way {
        let t = MODES[self.row].tiles;
        t[self.tile.min(t.len() - 1)].2
    }

    pub fn show(&mut self, at: Screen) {
        (self.at, self.since) = (at, 0.0);
        self.places.clear();
    }

    /// What is under the mouse.
    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Act> {
        let m = m?;
        self.places.iter().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands: the left stick (or W A S D) for the rows and one's own club, the right one (or the
    /// arrows) for the other's.
    pub fn asks(&mut self, h: Hands) -> Vec<Act> {
        use margins::{A, AGAIN, B, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let mut out = Vec::new();
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let fresh = h.buttons & !was.buttons;
        match self.at {
            Screen::Hub => {
                let by = step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]);
                let aside = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]);
                let n = MODES[self.row].tiles.len() as i32;
                if aside > 0 && !self.beside {
                    out.push(Act::Tile(self.tile));
                } else if aside < 0 && self.beside {
                    out.push(Act::Row(self.row));
                } else if by != 0 && self.beside {
                    out.push(Act::Tile((self.tile as i32 - by).rem_euclid(n) as usize));
                } else if by != 0 {
                    out.push(Act::Row((self.row as i32 - by).rem_euclid(MODES.len() as i32) as usize));
                }
            }
            Screen::Versus => {
                for (side, now, was) in [(0, h.left[0], was.left[0]), (1, h.right[0], was.right[0])] {
                    let by = step(now, was);
                    if by != 0 {
                        out.push(Act::Club(side, by));
                    }
                }
            }
            Screen::Office | Screen::Field => {}
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.push(Act::Go);
        }
        if fresh & B != 0 {
            out.push(Act::Back);
        }
        out
    }

    /// Does it. True: a match between the chosen clubs begins.
    pub fn act(&mut self, a: Act) -> bool {
        match (self.at, a) {
            (Screen::Hub, Act::Row(k)) if k < MODES.len() => {
                if k != self.row {
                    self.tile = 0;
                }
                (self.row, self.beside) = (k, false);
            }
            (Screen::Hub, Act::Tile(k)) => (self.tile, self.beside) = (k.min(MODES[self.row].tiles.len() - 1), true),
            (Screen::Hub, Act::Back) => self.beside = false,
            (Screen::Hub, Act::Go) => match self.way() {
                Way::Match { .. } => {
                    // (`step` goes there once it is all there.)
                    self.waits = true;
                    self.step(0.0);
                }
                Way::Franchise => self.show(Screen::Office),
                _ => {}
            },
            (Screen::Versus, Act::Back) => self.show(Screen::Hub),
            (Screen::Versus, Act::Club(k, by)) if k < 2 => {
                let n = CLUBS.len() as i32;
                let other = self.sides[1 - k].now;
                let s = &mut self.sides[k];
                let mut to = s.now as i32;
                loop {
                    to = (to + by).rem_euclid(n);
                    if to as u32 != other {
                        break;
                    }
                }
                *s = Side { now: to as u32, before: s.now, since: 0.0 };
            }
            (Screen::Versus, Act::Go) if self.since > 0.3 => {
                self.show(Screen::Field);
                return true;
            }
            _ => {}
        }
        false
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        self.watch.step(dt);
        for s in &mut self.sides {
            s.since += dt;
        }
        if self.waits && self.ready {
            self.waits = false;
            self.show(Screen::Versus);
        }
    }

    /// Puts the chosen clubs in front of the camera, and those that go on their way out.
    pub fn stand(&self, w: &mut World) {
        let first = ease((self.since - 0.05) / 0.7);
        for (n, t) in w.query::<(&Name, &mut Transform)>() {
            let Some(cut) = n.0.find(|c: char| c.is_ascii_digit()) else { continue };
            let (what, club) = (&n.0[..cut], n.0[cut..].parse::<u32>().unwrap_or(99));
            if !matches!(what, "wall" | "bot" | "pilot") {
                continue;
            }
            // (Behind the camera.)
            let (mut x, mut z, mut yaw) = (40.0, 6.0 * club as f32, 0.0);
            for (k, s) in self.sides.iter().enumerate() {
                // (Left on the screen is +z.)
                let to = if k == 0 { 1.0 } else { -1.0 };
                let u = s.since / COMES;
                let come = ease(u) * first;
                let old = s.before == club && s.now != club && u < 1.0;
                if s.now != club && !old {
                    continue;
                }
                match what {
                    // The new wall comes over the old one, from outside.
                    "wall" => (x, z) = if old { (-1.96, to * WALL) } else { (-1.90, to * (WALL + 4.6 * (1.0 - come))) },
                    _ => {
                        let (at, near) = if what == "bot" { (BOT, -0.15) } else { (PILOT, 1.35) };
                        // (The robot first, then its pilot.)
                        let late = if what == "bot" { 0.0 } else { 0.18 };
                        let far = if old { 3.4 * (u * 2.4).powi(2) } else { 3.4 * (1.0 - ease((s.since - 0.12 - late) / 0.45) * ease((self.since - 0.12 - late) / 0.55)) };
                        (x, z) = if old && u > 0.6 { (40.0, 0.0) } else { (near, to * (at + far)) };
                        yaw = to * if what == "bot" { 0.40 } else { 0.32 };
                    }
                }
            }
            (t.pos.x, t.pos.z, t.rot) = (x, z, Quat::from_rotation_y(yaw));
        }
    }

    /// Where the versus screen is seen from: it never quite stands still.
    pub fn view(&self) -> View {
        let (a, b) = ((self.clock * 0.45).sin(), (self.clock * 0.31).cos());
        let push = 1.2 * (1.0 - ease(self.since / 0.9));
        View { eye: Vec3::new(9.0 + push, 1.22 + 0.05 * b, 0.16 * a), target: Vec3::new(0.0, 1.10, 0.0), fov_y_deg: 22.0, near: 0.12, far: 120.0 }
    }

    /// Where this takes one, if that is another screen: its name, for the way there.
    pub fn leads(&self, a: Act) -> Option<&'static str> {
        match (self.at, a) {
            (Screen::Hub, Act::Go) => match self.way() {
                Way::Franchise => Some("FRANCHISE"),
                Way::Match { eleven } => Some(if eleven { "11 ON 11" } else { "7 ON 7" }),
                _ => None,
            },
            (Screen::Versus, Act::Back) => Some("MARGINS"),
            (Screen::Versus, Act::Go) if self.since > 0.3 => Some("KICK OFF"),
            _ => None,
        }
    }

    /// What the window has to see to itself, if this is one of the settings.
    pub fn sets(&self, a: Act) -> Option<Set> {
        match self.way() {
            Way::Set(s) if self.at == Screen::Hub && a == Act::Go => Some(s),
            _ => None,
        }
    }

    pub fn draw(&mut self, size: (f32, f32), hot: Option<Act>, keys: bool) -> Out {
        let mut out = Vec::new();
        self.places.clear();
        let k = if self.at == Screen::Hub { (size.1 / 1080.0).min(size.0 / 1740.0).max(0.1) } else { crate::ui::scale(size) };
        match self.at {
            Screen::Hub => self.hub(&mut out, size, k, hot, keys),
            Screen::Versus => self.versus(&mut out, size, k, hot, keys),
            Screen::Office | Screen::Field => {}
        }
        out
    }

    fn hub(&mut self, out: &mut Out, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool) {
        let since = self.since;
        // The left is the menu's, the right one shows what goes on behind it.
        let band = 172.0 * k;
        let wall = (size.0 * 0.62).min(size.0 - 420.0 * k).max(band + 900.0 * k).min(size.0).round();
        rect(out, 0.0, 0.0, wall, size.1, see(INK, 1.0));
        rect(out, wall, 0.0, size.0 - wall, size.1, see(INK, 0.16));
        rect(out, wall, 0.0, kit::fine(k), size.1, see(LINE, 1.0));
        banner(out, band, "MARGINS", "ENGINE / RUSSET", size, k, since);
        for (px, py) in [(band + 26.0 * k, 26.0 * k), (wall - 26.0 * k, 26.0 * k), (band + 26.0 * k, size.1 - 90.0 * k), (wall - 26.0 * k, size.1 - 90.0 * k)] {
            plus(out, px, py, 9.0 * k, kit::fine(k), see(LINE, 1.0));
        }
        // The list: the large ones, then the small ones.
        let (x, w) = (band + 56.0 * k, 440.0 * k);
        let (high, low, gap) = (88.0 * k, 44.0 * k, 6.0 * k);
        let large = MODES.iter().filter(|m| m.large).count();
        let all = large as f32 * (high + gap) + (MODES.len() - large) as f32 * (low + gap) + 34.0 * k;
        let mut y = ((size.1 - 56.0 * k - all) * 0.5 + 16.0 * k).max(60.0 * k).round();
        let top = y;
        heading(out, "PLAY", large, x, y - 34.0 * k, w, k);
        let chose = self.watch.since("row", self.row as u64);
        for (i, m) in MODES.iter().enumerate() {
            if i == large {
                y += 34.0 * k;
            }
            let h = if m.large { high } else { low };
            let own = i == self.row;
            let there = m.tiles.iter().any(|t| t.2 != Way::Soon);
            let act = Act::Row(i);
            let from = out.len();
            let lit = own && !self.beside;
            rect(out, x, y, w, h, see(if lit { LIME } else if own { BONE } else if hot == Some(act) { ROW } else { PANEL }, 1.0));
            let ink = if own { INK } else if there { BONE } else { DIM };
            if m.large {
                write(out, fit(Face::Big.at(52.0 * k), m.name, w - 110.0 * k), m.name, x + 24.0 * k, y + 20.0 * k, see(ink, 1.0));
            } else {
                mid(out, Face::Bold.at(15.0 * k), m.name, x + 24.0 * k, y + h * 0.5, see(ink, 1.0));
            }
            if !there {
                right(out, Face::Mono.at(11.0 * k), "SOON", x + w - 18.0 * k, y + h * 0.5, see(if own { INK } else { DIM }, 1.0));
            } else if own {
                chevron(out, x + w - 26.0 * k, y + h * 0.5, 22.0 * k, 1.0, see(ink, 1.0));
            }
            let b = [x, y, w, h];
            let came = since - 0.06 - 0.03 * i as f32;
            comes(out, from, b, if lit { came.min(chose) } else { came }, 9.0, k, if lit && came > chose { BONE } else { LIME });
            self.places.push((b, act));
            y += h + gap;
        }
        // Beside it, what is behind the chosen one: a tile each.
        let mode = &MODES[self.row];
        let (tx, tw) = (x + w + 28.0 * k, wall - (x + w + 28.0 * k) - 48.0 * k);
        let n = mode.tiles.len() as f32;
        let whole = all - 6.0 * k;
        let th = if n > 1.0 { (whole - (n - 1.0) * 12.0 * k) / n } else { whole };
        for (i, (name, what, way)) in mode.tiles.iter().enumerate() {
            let ty = top + i as f32 * (th + 12.0 * k);
            let own = i == self.tile;
            let from = out.len();
            let there = *way != Way::Soon;
            let lit = own && self.beside && there;
            rect(out, tx, ty, tw, th, see(if lit { LIME } else if hot == Some(Act::Tile(i)) && there { ROW } else { PANEL }, 1.0));
            if own && !lit {
                frame(out, tx, ty, tw, th, 2.0 * k, see(if there { BONE } else { LINE }, 1.0));
            }
            let (ink, dim) = if lit { (INK, INK) } else if there { (BONE, DIM) } else { (DIM, DIM) };
            let p = 30.0 * k;
            mid(out, Face::Mono.at(11.0 * k), &format!("{:02} / {:02}", i + 1, mode.tiles.len()), tx + p, ty + 30.0 * k, see(dim, 1.0));
            let word = match way {
                Way::Set(s) => format!("{name}: {}", self.sets[*s as usize]),
                _ => name.to_string(),
            };
            let t = fit(Face::Big.at((74.0 * k).min(th * 0.34)), &word, tw - 2.0 * p);
            write(out, t, &word, tx + p, ty + 52.0 * k, see(ink, 1.0));
            let s = Face::Mono.at(14.0 * k);
            for (j, l) in kit::wrap(s, what, tw - 2.0 * p).iter().enumerate() {
                mid(out, s, l, tx + p, ty + 52.0 * k + t.high + (30.0 + 25.0 * j as f32) * k, see(dim, 1.0));
            }
            let foot = ty + th - 34.0 * k;
            if *way == Way::Franchise {
                // (Everybody who is in it.)
                let one = (tw - 2.0 * p) / 4.0;
                for c in 0..CLUBS.len().min(8) {
                    kit::logo(out, c as u8, tx + p + (c % 4) as f32 * one + one * 0.5, foot - 60.0 * k - one * (1.5 - (c / 4) as f32), one * 0.80, 1.0);
                }
            }
            if there {
                let key = if keys { "SPACE" } else { "A" };
                if own {
                    let l = kit::key(out, key, tx + p, foot, 34.0 * k, see(ink, 1.0));
                    mid(out, Face::Bold.at(13.0 * k), if matches!(way, Way::Set(_)) { "CHANGE" } else { "GO" }, tx + p + l + 12.0 * k, foot, see(ink, 1.0));
                }
                if self.waits && own {
                    for j in 0..3 {
                        let d = 9.0 * k;
                        rect(out, tx + tw - p - d - j as f32 * 16.0 * k, foot - d * 0.5, d, d, see(ink, if (self.clock * 5.0) as i32 % 3 == 2 - j { 1.0 } else { 0.25 }));
                    }
                } else {
                    barcode(out, tx + tw - p - 96.0 * k, foot - 10.0 * k, 96.0 * k, 20.0 * k, (self.row * 3 + i) as u32 + 5, see(ink, 1.0));
                }
            } else {
                right(out, Face::Bold.at(13.0 * k), "SOON", tx + tw - p, foot, see(DIM, 1.0));
            }
            let b = [tx, ty, tw, th];
            comes(out, from, b, (since - 0.18 - 0.05 * i as f32).min(chose - 0.03 * i as f32), 9.0, k, LIME);
            // (A press on the tile that is chosen goes there.)
            self.places.push((b, if own && self.beside { Act::Go } else { Act::Tile(i) }));
        }
        // What is seen on the right.
        let m = 30.0 * k;
        corners(out, wall + m, m, size.0 - wall - 2.0 * m, size.1 - 2.0 * m - 56.0 * k, 26.0 * k, 3.0 * k, see(BONE, 1.0));
        if !self.feed.is_empty() {
            let t = Face::Bold.at(12.0 * k);
            let long = wide(t, &self.feed) + 60.0 * k;
            let (fx, fy, fh) = (wall + m + 18.0 * k, m + 18.0 * k, 38.0 * k);
            plate(out, fx, fy, long, fh, k, 1.0);
            if (self.clock * 1.6).fract() < 0.6 {
                rect(out, fx + 16.0 * k, fy + fh * 0.5 - 5.0 * k, 10.0 * k, 10.0 * k, see(LIME, 1.0));
            }
            mid(out, t, &self.feed, fx + 40.0 * k, fy + fh * 0.5, see(BONE, 1.0));
        }
        // Somebody large, from the clubs that play there.
        let side = (size.0 - wall - 2.0 * m - 36.0 * k).min(520.0 * k).min(size.1 * 0.5);
        if side > 160.0 * k && !self.who.0.is_empty() {
            let (sx, sy) = ((size.0 - m - 18.0 * k - side).round(), (size.1 - m - 74.0 * k - side - 44.0 * k).round());
            let from = out.len();
            rect(out, sx, sy, side, side + 44.0 * k, see(INK, 1.0));
            let b = 5.0 * k;
            let r = [(sx + b).round(), (sy + b).round(), (side - 2.0 * b).round(), (side - 2.0 * b).round()];
            out.push(UiShape { picture: 1, ..UiShape::panel(r[0], r[1], r[2], r[3], 0.0, see(BONE, 1.0)) });
            self.star = Some(r);
            rect(out, sx, sy + side, side, 44.0 * k, see(BONE, 1.0));
            mid(out, Face::Wide.at(17.0 * k), &self.who.0, sx + 18.0 * k, sy + side + 22.0 * k, see(INK, 1.0));
            right(out, Face::Big.at(26.0 * k), &self.who.1, sx + side - 16.0 * k, sy + side + 22.0 * k, see(INK, 1.0));
            comes(out, from, [sx, sy, side, side + 44.0 * k], since.min(self.watch.since("star", self.who.0.bytes().chain(self.who.1.bytes()).fold(7, |h, b| h * 31 % 1_000_003 + b as u64))), 9.0, k, LIME);
        } else {
            self.star = None;
        }
        if let Some((what, does)) = self.news {
            let t = Face::Bold.at(13.0 * k);
            let (w, h) = (wide(t, what).max(kit::does_wide("F8", does, 32.0 * k)) + 60.0 * k, 104.0 * k);
            let (x, y) = (wall + m + 18.0 * k, m + 66.0 * k);
            let since = self.watch.since("news", what.len() as u64).min(since - 0.4);
            let from = out.len();
            plate(out, x, y, w, h, k, 1.0);
            rect(out, x, y, 8.0 * k, h, see(LIME, 1.0));
            mid(out, t, what, x + 30.0 * k, y + 32.0 * k, see(BONE, 1.0));
            kit::does(out, "F8", does, x + 30.0 * k, y + 70.0 * k, 32.0 * k, 1.0);
            comes(out, from, [x, y, w, h], since, 9.0, k, LIME);
        }
        // Along the lower edge: the keys.
        let bar = 56.0 * k;
        rect(out, band, size.1 - bar, size.0 - band, bar, see(PANEL, 1.0));
        rect(out, band, size.1 - bar, size.0 - band, kit::fine(k), see(LINE, 1.0));
        let mut at = x;
        for (key, does) in if keys { &[("WASD", "CHOOSE"), ("SPACE", "GO"), ("BACKSPACE", "QUIT")][..] } else { &[("LS", "CHOOSE"), ("A", "GO")][..] } {
            at += kit::does(out, key, does, at, size.1 - bar * 0.5, 30.0 * k, 1.0) + if does.is_empty() { -4.0 * k } else { 30.0 * k };
        }
        right(out, Face::Mono.at(12.0 * k), if self.waits { "LOADING" } else { "READY" }, size.0 - 34.0 * k, size.1 - bar * 0.5, see(DIM, 1.0));
    }

    fn versus(&mut self, out: &mut Out, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool) {
        let (w, h) = size;
        let since = self.since;
        // Where the two walls meet it leans as they do.
        let at = |y: f32| [w * 0.5 + 0.20 * (0.375 * h - y), y];
        let (a, b) = (at(h + 20.0), at(-20.0));
        out.push(UiShape { round: 0.0, ..UiShape::line(a, b, 26.0 * k, see(INK, 1.0)) });
        out.push(UiShape { round: 0.0, ..UiShape::line(a, b, 10.0 * k, see(LIME, 1.0)) });
        // In the middle, on a block.
        let (bw, bh) = (196.0 * k, 236.0 * k);
        let (bx, by) = ((w - bw) * 0.5, h * 0.375 - bh * 0.5);
        let from = out.len();
        rect(out, bx, by, bw, bh, see(LIME, 1.0));
        let t = Face::Big.at(124.0 * k);
        center(out, t, "VS", w * 0.5, by + 36.0 * k + t.high * 0.5, see(INK, 1.0));
        barcode(out, bx + 24.0 * k, by + bh - 48.0 * k, bw - 48.0 * k, 24.0 * k, self.sides[0].now * 8 + self.sides[1].now, see(INK, 1.0));
        for (x, y) in [(bx + 14.0 * k, by + 14.0 * k), (bx + bw - 14.0 * k, by + 14.0 * k)] {
            plus(out, x, y, 7.0 * k, 2.0 * k, see(INK, 1.0));
        }
        comes(out, from, [bx, by, bw, bh], since - 0.22, 9.0, k, BONE);
        for i in 0..2 {
            let Some(c) = CLUBS.get(self.sides[i].now as usize) else { continue };
            let back = self.sides[i].since;
            let (pw, ph) = (660.0 * k, 156.0 * k);
            let left = if i == 0 { 40.0 * k } else { w - 40.0 * k - pw };
            let y = h - ph - 124.0 * k;
            let b = [left, y, pw, ph];
            let from = out.len();
            plate(out, left, y, pw, ph, k, 1.0);
            // Its colour down the outer edge, its name big.
            let bar = 16.0 * k;
            rect(out, if i == 0 { left } else { left + pw - bar }, y, bar, ph, see(c.color, 1.0));
            let arrows = 74.0 * k;
            let (tx, room) = (left + if i == 0 { bar + 28.0 * k } else { 2.0 * arrows + 28.0 * k }, pw - bar - 2.0 * arrows - 56.0 * k);
            mid(out, Face::Mono.at(13.0 * k), &decode(&c.town, back - 0.1), tx, y + 30.0 * k, see(DIM, 1.0));
            let t = fit(Face::Big.at(66.0 * k), &c.name, room);
            write(out, t, &c.name, tx, y + 54.0 * k + (66.0 * k - t.high) * 0.5, see(BONE, 1.0));
            right(out, Face::Mono.at(11.0 * k), &format!("{:02} / {:02}", self.sides[i].now + 1, CLUBS.len()), tx + room, y + 30.0 * k, see(DIM, 0.8));
            comes(out, from, b, (since - 0.14 - 0.08 * i as f32).min(back), 9.0, k, c.color);
            // (The way to the others.)
            for (n, by) in [-1, 1].into_iter().enumerate() {
                let act = Act::Club(i, by);
                let lit = hot == Some(act) || back < 0.12;
                let ax = if i == 0 { left + pw - 2.0 * arrows } else { left } + n as f32 * arrows;
                let r = [ax, y, arrows, ph];
                rect(out, ax + 3.0 * k, y + 6.0 * k, arrows - 9.0 * k, ph - 12.0 * k, see(if lit { LIME } else { ROW }, if since > 0.5 { 1.0 } else { 0.0 }));
                let c = see(if lit { INK } else { BONE }, if since > 0.5 { 1.0 } else { 0.0 });
                let mx = ax + arrows * 0.5 - 1.5 * k;
                // (With its key under it.)
                let key = if !keys { "" } else if i == 0 { ["A", "D"][n] } else { ["LEFT", "RIGHT"][n] };
                chevron(out, mx, y + ph * 0.5 - if key.is_empty() { 0.0 } else { 16.0 * k }, 40.0 * k, by as f32, c);
                center(out, Face::Bold.at(11.0 * k), key, mx, y + ph - 34.0 * k, c);
                self.places.push((r, act));
            }
            // Whose it is.
            let who = if i == 0 { "YOU" } else { "AI" };
            let t = Face::Wide.at(14.0 * k);
            let (tw, th) = (wide(t, who) + 40.0 * k, 38.0 * k);
            let tx = if i == 0 { left } else { left + pw - tw };
            let from = out.len();
            rect(out, tx, y - th, tw, th, see(if i == 0 { LIME } else { BONE }, 1.0));
            center(out, t, who, tx + tw * 0.5, y - th * 0.5, see(INK, 1.0));
            comes(out, from, [tx, y - th, tw, th], since - 0.30, 9.0, k, LIME);
        }
        // Along the lower edge: back, and on with it.
        let bar = 84.0 * k;
        let y = h - bar;
        rect(out, 0.0, y, w, bar, see(INK, 1.0));
        rect(out, 0.0, y, w, kit::fine(k), see(LINE, 1.0));
        let cy = y + bar * 0.5;
        let lit = hot == Some(Act::Back);
        let high = 34.0 * k;
        let long = kit::does_wide(if keys { "ESC" } else { "B" }, "MENU", high) + 40.0 * k;
        let r = [20.0 * k, y + 12.0 * k, long, bar - 24.0 * k];
        if lit {
            rect(out, r[0], r[1], r[2], r[3], see(ROW, 1.0));
        }
        kit::does(out, if keys { "ESC" } else { "B" }, "MENU", 40.0 * k, cy, high, 1.0);
        self.places.push((r, Act::Back));
        let (key, word, t) = (if keys { "SPACE" } else { "A" }, "KICK OFF", Face::Wide.at(22.0 * k));
        let long = 460.0 * k;
        let (gx, gy, gh) = ((w - long) * 0.5, y + 10.0 * k, bar - 20.0 * k);
        let lit = hot == Some(Act::Go);
        let from = out.len();
        rect(out, gx, gy, long, gh, see(if lit { BONE } else { LIME }, 1.0));
        chevron(out, gx + 34.0 * k, cy, 26.0 * k, 1.0, see(INK, 1.0));
        mid(out, t, word, gx + 62.0 * k, cy, see(INK, 1.0));
        let kw = (wide(Face::Bold.at(high * 0.42), key) + high * 0.62).max(high);
        kit::key(out, key, gx + long - 24.0 * k - kw, cy, high, see(INK, 1.0));
        comes(out, from, [gx, gy, long, gh], since - 0.36, 9.0, k, BONE);
        if since > 0.8 && (self.clock * 1.4).fract() < 0.5 && !lit {
            frame(out, gx - 5.0 * k, gy - 5.0 * k, long + 10.0 * k, gh + 10.0 * k, 2.0 * k, see(LIME, 1.0));
        }
        self.places.push(([gx, gy, long, gh], Act::Go));
        let n = out.len();
        write(out, Face::Mono.at(11.0 * k), "MARGINS / VERSUS", 0.0, 0.0, see(BONE, 0.8));
        up(out, n, w - 30.0 * k, 34.0 * k + wide(Face::Mono.at(11.0 * k), "MARGINS / VERSUS"));
        let _ = PLATE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_the_menu_to_a_match() {
        let mut m = Menu::new(Screen::Hub);
        m.act(Act::Row(1));
        assert!(!m.act(Act::Go) && m.at == Screen::Hub, "it isn't loaded yet");
        m.ready = true;
        m.step(0.0);
        assert!(m.at == Screen::Versus);
        m.act(Act::Back);
        assert!(!m.act(Act::Go) && m.at == Screen::Versus && m.eleven());
        m.act(Act::Back);
        m.act(Act::Tile(1));
        assert!(!m.act(Act::Go) && m.at == Screen::Versus && !m.eleven());
        // What isn't there yet leads nowhere; a franchise does.
        m.act(Act::Back);
        m.act(Act::Row(2));
        assert!(m.leads(Act::Go).is_none() && !m.act(Act::Go) && m.at == Screen::Hub);
        m.act(Act::Row(0));
        assert!(m.leads(Act::Go).is_some() && !m.act(Act::Go) && m.at == Screen::Office);
        m.show(Screen::Hub);
        m.act(Act::Row(1));
        m.act(Act::Go);
        assert_eq!(m.clubs(), FIRST);
        // All the way round, never against itself.
        for by in [1, -1] {
            for k in [0, 1] {
                let from = m.clubs();
                for _ in 0..7 {
                    m.act(Act::Club(k, by));
                    assert_ne!(m.clubs()[0], m.clubs()[1]);
                }
                assert_eq!(m.clubs(), from);
            }
        }
        m.step(1.0);
        assert!(m.act(Act::Go) && m.at == Screen::Field);
    }

    #[test]
    fn a_stick_held_asks_once() {
        let mut m = Menu::new(Screen::Versus);
        let right = Hands { left: [1.0, 0.0], ..Default::default() };
        assert_eq!(m.asks(right), [Act::Club(0, 1)]);
        assert_eq!(m.asks(right), []);
        assert_eq!(m.asks(Hands { right: [-1.0, 0.0], ..Default::default() }), [Act::Club(1, -1)]);
    }
}
