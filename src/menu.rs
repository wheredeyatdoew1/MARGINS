//! What comes before a match: the menu, over a match that plays itself, and the versus screen, where two clubs stand
//! against each other until both are chosen (`scenes/versus.ron`, from `tools/gen_versus.py`).

use crate::letters::{scatter, width, write};
use crate::pads::Hands;
use crate::ui::{AMBER, INK, WHITE, glass, see};
use glam::{Quat, Vec3};
use margins::stage::{CLUBS, FIRST};
use russet_core::components::{Name, Transform};
use russet_ecs::World;
use russet_render::{UiShape, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Hub,
    Versus,
    /// The game itself.
    Field,
}

/// What somebody asks for in a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// This row, and what is chosen.
    Row(usize),
    Go,
    Back,
    /// Another club on this side: the next one, or the one before.
    Club(usize, i32),
}

/// The rows of the menu, and whether there is anything behind them yet.
const MODES: [(&str, bool); 2] = [("7 ON 7", true), ("11 ON 11", true)];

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
    /// How much each row is lit, and how rows and plates swing.
    lit: [f32; 2],
    knocks: [[f32; 2]; 2],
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
        Menu { at, row: 0, sides: FIRST.map(side), clock: 0.0, since: 0.0, places: Vec::new(), ready: false, news: None, waits: false, lit: [0.0; 2], knocks: [[0.0; 2]; 2], was: Hands::default() }
    }

    pub fn clubs(&self) -> [u32; 2] {
        [self.sides[0].now, self.sides[1].now]
    }

    /// Whether it is to be eleven on each side.
    pub fn eleven(&self) -> bool {
        self.row == 1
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
                if by != 0 {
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
            Screen::Field => {}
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
                    self.knocks[k][1] += 2.4;
                }
                self.row = k;
            }
            (Screen::Hub, Act::Go) => {
                if MODES[self.row].1 {
                    // (`step` goes there once it is all there.)
                    self.waits = true;
                    self.step(0.0);
                } else {
                    // (Shakes its head.)
                    self.knocks[self.row][1] += 5.0;
                }
            }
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
                self.knocks[k][1] += 3.0 * by as f32;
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
        for s in &mut self.sides {
            s.since += dt;
        }
        if self.waits && self.ready {
            self.waits = false;
            self.show(Screen::Versus);
        }
        // (Things on a thread: they swing out.)
        for q in &mut self.knocks {
            for _ in 0..4 {
                let h = dt.min(0.05) / 4.0;
                q[1] += (-q[0] * 120.0 - q[1] * 7.0) * h;
                q[0] += q[1] * h;
            }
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

    pub fn draw(&mut self, size: (f32, f32), hot: Option<Act>, keys: bool, dt: f32) -> Vec<UiShape> {
        let mut out = Vec::new();
        self.places.clear();
        let k = (size.1 / 1080.0).max(0.45);
        match self.at {
            Screen::Hub => self.hub(&mut out, size, k, hot, keys, dt),
            Screen::Versus => self.versus(&mut out, size, k, hot, keys, dt),
            Screen::Field => {}
        }
        out
    }

    fn hub(&mut self, out: &mut Vec<UiShape>, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool, dt: f32) {
        let come = ease(self.since / 0.8);
        out.push(UiShape::panel(0.0, 0.0, size.0, size.1, 0.0, see([4, 5, 12], 0.50)));
        // (Darker where the words are.)
        for i in 0..12 {
            out.push(UiShape { soft: 90.0 * k, ..UiShape::panel(-200.0 * k, -200.0 * k, (340.0 + 75.0 * i as f32) * k, size.1 + 400.0 * k, 0.0, see([4, 5, 12], 0.09)) });
        }
        let x = 120.0 * k;
        let big = 138.0 * k;
        let y = size.1 * 0.5 - 250.0 * k;
        // The name of the game: dots that don't quite keep their places.
        let loose = (3.2 + 1.6 * (self.clock * 0.8).sin() + 130.0 * (1.0 - come)) * k;
        scatter(out, "MARGINS", x, y, big, see(WHITE, come), loose, self.clock * 0.9);
        for (i, (name, there)) in MODES.iter().enumerate() {
            let on = i == self.row;
            let act = Act::Row(i);
            let to = if on { 1.0 } else if hot == Some(act) { 0.5 } else { 0.0 };
            self.lit[i] += (to - self.lit[i]) * (1.0 - (-14.0 * dt).exp());
            let lit = self.lit[i];
            let (w, h) = ((400.0 + 36.0 * lit) * k, 92.0 * k);
            let in_ = ease((self.since - 0.15 - 0.09 * i as f32) / 0.5);
            let (bx, by) = (x + self.knocks[i][0] * 60.0 * k - (1.0 - in_) * 260.0 * k, y + big + (92.0 + 112.0 * i as f32) * k);
            let show = in_ * if *there { 1.0 } else { 0.62 };
            glass(out, bx, by, w, h, k, show);
            if lit > 0.02 && *there {
                out.push(UiShape::panel(bx, by, w, h, 16.0 * k, see(WHITE, 0.10 * lit)));
                out.push(UiShape { rim: 2.4 * k, ..UiShape::panel(bx, by, w, h, 16.0 * k, see(AMBER, 0.95 * lit)) });
            }
            let s = 34.0 * k;
            let c = if *there { WHITE } else { [128, 132, 146] };
            scatter(out, name, bx + 32.0 * k, by + (h - s) * 0.5, s, see(c, show), if on && *there { 1.4 * k } else { 0.0 }, self.clock);
            if on && self.waits {
                // (Dots that come and go while it isn't there yet.)
                for j in 0..3 {
                    let a = [bx + w - (74.0 - 21.0 * j as f32) * k, by + h * 0.5];
                    crate::letters::dot(out, a, 9.0 * k, see(AMBER, 0.35 + 0.65 * (self.clock * 6.0 - j as f32 * 0.9).sin().max(0.0)));
                }
            }
            if !there {
                let s = 15.0 * k;
                write(out, "SOON", bx + w - 32.0 * k - width("SOON", s), by + (h - s) * 0.5, s, see(c, show));
            }
            // (A press on the row that is chosen goes there.)
            self.places.push(([bx, by, w, h], if on { Act::Go } else { act }));
        }
        if let Some((what, does)) = self.news {
            let s = 17.0 * k;
            let (w, h) = (width(what, s).max(width("F8", s) + 12.0 * k + width(does, s)) + 48.0 * k, 92.0 * k);
            let (x, y) = (size.0 - w - 48.0 * k, 48.0 * k - (1.0 - come) * 160.0 * k);
            glass(out, x, y, w, h, k, 1.0);
            write(out, what, x + 24.0 * k, y + 22.0 * k, s, see(WHITE, 1.0));
            write(out, "F8", x + 24.0 * k, y + 53.0 * k, s, see(AMBER, 1.0));
            write(out, does, x + 36.0 * k + width("F8", s), y + 53.0 * k, s, see(WHITE, 0.9));
        }
        let s = 15.0 * k;
        let y = size.1 - 76.0 * k;
        let mut x = x;
        for (key, does) in if keys { [("W S", "CHOOSE"), ("SPACE", "GO"), ("BACKSPACE", "QUIT")] } else { [("LS", "CHOOSE"), ("A", "GO"), ("", "")] } {
            if key.is_empty() {
                continue;
            }
            write(out, key, x, y, s, see(AMBER, come));
            x += width(key, s) + 12.0 * k;
            write(out, does, x, y, s, see(WHITE, 0.9 * come));
            x += width(does, s) + 40.0 * k;
        }
    }

    fn versus(&mut self, out: &mut Vec<UiShape>, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool, dt: f32) {
        let _ = dt;
        let come = ease((self.since - 0.10) / 0.6);
        let (w, h) = size;
        // Where the two walls meet it leans as they do.
        let at = |y: f32| [w * 0.5 + 0.20 * (0.375 * h - y), y];
        let (a, b) = (at(h + 20.0), at(-20.0));
        out.push(UiShape::line(a, b, 22.0 * k, see(INK, 0.92 * come)));
        out.push(UiShape::line(a, b, 3.0 * k, see(WHITE, 0.9 * come)));
        let big = 96.0 * k;
        let (vw, vh) = (width("VS", big) + 64.0 * k, big + 56.0 * k);
        let (vx, vy) = ((w - vw) * 0.5, h * 0.375 - vh * 0.5);
        glass(out, vx, vy, vw, vh, k * 1.3, come);
        scatter(out, "VS", vx + 32.0 * k, vy + 28.0 * k, big, see(WHITE, come), (2.6 + 1.4 * (self.clock * 1.1).sin() + 80.0 * (1.0 - come)) * k, self.clock);
        for i in 0..2 {
            let Some(c) = CLUBS.get(self.sides[i].now as usize) else { continue };
            let back = ease(self.sides[i].since / 0.35);
            let s = 46.0 * k;
            let small = 17.0 * k;
            let (pw, ph) = (560.0 * k, 128.0 * k);
            let mid = w * if i == 0 { 0.25 } else { 0.75 } + self.knocks[i][0] * 90.0 * k;
            let (px, py) = (mid - pw * 0.5, h - ph - 32.0 * k + (1.0 - come) * 240.0 * k);
            glass(out, px, py, pw, ph, k, 1.0);
            // Its color along the lower edge.
            out.push(UiShape::line([px + 26.0 * k, py + ph - 9.0 * k], [px + pw - 26.0 * k, py + ph - 9.0 * k], 5.0 * k, see(c.color, back)));
            // (A long name is written smaller.)
            let room = pw - 190.0 * k;
            let s = s.min(s * room / width(&c.name, s));
            scatter(out, &c.name, mid - width(&c.name, s) * 0.5, py + 52.0 * k + (46.0 * k - s) * 0.5, s, see(WHITE, 1.0), (1.0 - back) * 60.0 * k, self.clock);
            write(out, &c.town, mid - width(&c.town, small) * 0.5, py + 20.0 * k, small, see(AMBER, back));
            for by in [-1, 1] {
                let act = Act::Club(i, by);
                let at = [mid + by as f32 * (pw * 0.5 - 46.0 * k), py + ph * 0.5 - 4.0 * k];
                let lit = hot == Some(act);
                let r = [at[0] - 40.0 * k, py, 80.0 * k, ph];
                if lit {
                    out.push(UiShape::panel(r[0] + 6.0 * k, r[1] + 14.0 * k, r[2] - 12.0 * k, r[3] - 28.0 * k, 14.0 * k, see(WHITE, 0.16)));
                }
                let d = by as f32 * 9.0 * k;
                let c = see(if lit { AMBER } else { WHITE }, 1.0);
                // (With its key under it.)
                let key = if !keys { "" } else if i == 0 { if by < 0 { "A" } else { "D" } } else { "" };
                let y = at[1] - if key.is_empty() { 0.0 } else { 12.0 * k };
                out.push(UiShape::line([at[0] - d, y - 17.0 * k], [at[0] + d, y], 6.0 * k, c));
                out.push(UiShape::line([at[0] + d, y], [at[0] - d, y + 17.0 * k], 6.0 * k, c));
                if !key.is_empty() {
                    write(out, key, at[0] - width(key, small) * 0.5, y + 32.0 * k, small, see(WHITE, 0.55));
                }
                self.places.push((r, act));
            }
            // Whose it is.
            let who = if i == 0 { "YOU" } else { "AI" };
            let (tw, th) = (width(who, small) + 36.0 * k, 40.0 * k);
            glass(out, mid - tw * 0.5, py - th - 12.0 * k, tw, th, k * 0.8, 1.0);
            write(out, who, mid - width(who, small) * 0.5, py - th - 12.0 * k + (th - small) * 0.5, small, see(if i == 0 { AMBER } else { WHITE }, 1.0));
        }
        // On with it, and back.
        let s = 22.0 * k;
        let (key, word) = (if keys { "SPACE" } else { "A" }, "KICK OFF");
        let long = width(key, s) + 16.0 * k + width(word, s) + 60.0 * k;
        let (bx, by, bh) = ((w - long) * 0.5, h - 98.0 * k + (1.0 - come) * 160.0 * k, 66.0 * k);
        glass(out, bx, by, long, bh, k, 1.0);
        let lit = hot == Some(Act::Go);
        out.push(UiShape { rim: 2.4 * k, ..UiShape::panel(bx, by, long, bh, 16.0 * k, see(AMBER, if lit { 1.0 } else { 0.55 + 0.35 * (self.clock * 3.0).sin() })) });
        write(out, key, bx + 30.0 * k, by + (bh - s) * 0.5, s, see(AMBER, 1.0));
        write(out, word, bx + 46.0 * k + width(key, s), by + (bh - s) * 0.5, s, see(WHITE, 1.0));
        self.places.push(([bx, by, long, bh], Act::Go));
        let s = 15.0 * k;
        let key = if keys { "ESC" } else { "B" };
        let long = width(key, s) + 12.0 * k + width("MENU", s) + 36.0 * k;
        let (bx, by, bh) = (28.0 * k, 28.0 * k, 46.0 * k);
        glass(out, bx, by, long, bh, k, come);
        if hot == Some(Act::Back) {
            out.push(UiShape::panel(bx, by, long, bh, 14.0 * k, see(WHITE, 0.16)));
        }
        write(out, key, bx + 18.0 * k, by + (bh - s) * 0.5, s, see(AMBER, come));
        write(out, "MENU", bx + 30.0 * k + width(key, s), by + (bh - s) * 0.5, s, see(WHITE, come));
        self.places.push(([bx, by, long, bh], Act::Back));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_the_menu_to_a_match() {
        let mut m = Menu::new(Screen::Hub);
        assert!(!m.act(Act::Go) && m.at == Screen::Hub, "it isn't loaded yet");
        m.ready = true;
        m.step(0.0);
        assert!(m.at == Screen::Versus);
        m.act(Act::Back);
        m.act(Act::Row(1));
        assert!(!m.act(Act::Go) && m.at == Screen::Versus && m.eleven());
        m.act(Act::Back);
        m.act(Act::Row(0));
        assert!(!m.act(Act::Go) && m.at == Screen::Versus);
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
