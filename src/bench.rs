//! Wear and tear: how everybody of the person's club is, part by part, what that takes from them, and who comes in for
//! whom on the next play. B opens it, and the game waits meanwhile. The same figure hangs small in the corner during a
//! play, for whoever the person is.

use crate::letters::{width, write};
use crate::ui::{AMBER, WHITE, glass, see};
use margins::play::{self, Play};
use margins::traits::{self, STAMINA, TOUGHNESS};
use margins::wear::{self, HIGH, SEVERE, SLIGHT, Shop, ZONES};
use margins::{Athlete, seven};
use russet_core::grunge::Parts;
use russet_ecs::World;
use russet_render::UiShape;

/// Sound, slight, high, severe.
const COLORS: [[f32; 3]; 4] = [[150.0, 245.0, 205.0], [255.0, 236.0, 150.0], [255.0, 170.0, 84.0], [255.0, 92.0, 84.0]];

/// The color of a part worn so far.
fn color(w: f32) -> [u8; 3] {
    let at = [0.0, 0.30, HIGH + 0.10, SEVERE + 0.08];
    let k = at.iter().rposition(|x| w >= *x).unwrap_or(0).min(3);
    let u = if k < 3 { ((w - at[k]) / (at[k + 1] - at[k])).clamp(0.0, 1.0) } else { 0.0 };
    let (a, b) = (COLORS[k], COLORS[(k + 1).min(3)]);
    [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * u) as u8)
}

fn word(w: f32) -> &'static str {
    match w {
        w if w >= 1.0 => "BROKEN",
        w if w >= SEVERE => "SEVERE",
        w if w >= HIGH => "HIGH",
        w if w >= SLIGHT => "SLIGHT",
        _ => "FINE",
    }
}

/// Short names of the traits, for what a part costs.
const SHORT: [&str; traits::COUNT] = ["STR", "SPD", "AGI", "AWR", "PWR", "ACC", "REL", "HND", "BLK", "COV", "RSH", "TKL", "VIS", "KPW", "KAC", "TGH", "INT", "TUP", "SEC", "RTE", "STA", "ARM"];

/// A figure from behind, `h` high with the top of its head at (`x`, `y`): each part in the color of how worn it is; a
/// broken one is only an outline. `zaps`: parts that have just been hit are white for a moment.
pub fn figure(out: &mut Vec<UiShape>, x: f32, y: f32, h: f32, worn: &[f32; ZONES], zaps: &[f32; ZONES], show: f32) {
    let c = |z: usize| {
        let (c, u) = (color(worn[z]), (zaps[z] * 1.5).min(1.0));
        see(c.map(|x| (x as f32 + (255.0 - x as f32) * u) as u8), show * if worn[z] >= 1.0 { 0.55 } else { 0.95 })
    };
    let rim = |z: usize| if worn[z] >= 1.0 { 0.011 * h } else { 0.0 };
    let panel = |out: &mut Vec<UiShape>, z: usize, r: [f32; 4], round: f32| out.push(UiShape { rim: rim(z), ..UiShape::panel(x + r[0] * h, y + r[1] * h, r[2] * h, r[3] * h, round * h, c(z)) });
    panel(out, wear::SKULL, [-0.065, 0.0, 0.13, 0.13], 0.035);
    panel(out, wear::TRUNK, [-0.115, 0.155, 0.23, 0.25], 0.04);
    panel(out, wear::TRUNK, [-0.085, 0.42, 0.17, 0.075], 0.025);
    for side in 0..2 {
        // (Its right is on the right, as it is seen from behind.)
        let s = if side == 0 { 1.0 } else { -1.0 };
        let mut limb = |z: usize, a: [f32; 2], b: [f32; 2], thick: f32| {
            // (What only hangs there hangs a little apart.)
            let off = if worn[z] >= 1.0 { 0.018 } else { 0.0 };
            out.push(UiShape { rim: rim(z), ..UiShape::line([x + s * (a[0] + off) * h, y + (a[1] + off) * h], [x + s * (b[0] + off) * h, y + (b[1] + off) * h], thick * h, c(z)) });
        };
        limb(wear::an_arm(side), [0.165, 0.185], [0.195, 0.32], 0.075);
        limb(wear::an_arm(side), [0.205, 0.39], [0.215, 0.50], 0.065);
        limb(wear::a_leg(side), [0.058, 0.555], [0.068, 0.70], 0.088);
        limb(wear::a_leg(side), [0.072, 0.785], [0.078, 0.945], 0.072);
    }
}

/// A bar that is so full.
fn bar(out: &mut Vec<UiShape>, x: f32, y: f32, w: f32, thick: f32, full: f32, show: f32) {
    out.push(UiShape::line([x, y], [x + w, y], thick, see(WHITE, 0.16 * show)));
    if full > 0.01 {
        out.push(UiShape::line([x, y], [x + w * full.min(1.0), y], thick, see(color((1.0 - full) * 0.85), 0.95 * show)));
    }
}

/// In the corner during a play: the figure and what there is to run on.
pub fn corner(out: &mut Vec<UiShape>, a: &Athlete, p: &Play, size: (f32, f32), k: f32) {
    let throws = p.club == p.mine && a.job == traits::Job::Passer as u32;
    let (w, h) = (112.0 * k, if throws { 216.0 } else { 194.0 } * k);
    let (x, y) = (28.0 * k, size.1 - h - 28.0 * k);
    glass(out, x, y, w, h, k, 1.0);
    figure(out, x + w * 0.5, y + 16.0 * k, 138.0 * k, &a.worn, &a.zaps, 1.0);
    bar(out, x + 20.0 * k, y + 174.0 * k, w - 40.0 * k, 7.0 * k, a.wind, 1.0);
    if throws {
        write(out, "ARM", x + 18.0 * k, y + 190.0 * k, 10.0 * k, see(WHITE, 0.7));
        bar(out, x + 50.0 * k, y + 195.0 * k, w - 70.0 * k, 7.0 * k, a.arm, 1.0);
    }
}

/// Somebody of the club, as they are now.
struct One {
    k: usize,
    number: String,
    job: &'static str,
    /// Which place it fills, if any.
    place: Option<usize>,
    worn: [f32; ZONES],
    wind: f32,
    arm: f32,
    throws: u32,
    tough: f32,
    has: f32,
    fit: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Row(usize),
    Take,
    Leave,
}

#[derive(Default)]
pub struct Bench {
    pub open: bool,
    row: usize,
    /// Who is to change places with the next one chosen.
    taken: Option<usize>,
    rows: usize,
    places: Vec<([f32; 4], Does)>,
    was: crate::pads::Hands,
    said: &'static str,
}

const PLACE: [&str; 11] = ["LINE", "LINE", "BACK", "QB", "WR", "WR", "WR", "LINE", "LINE", "LINE", "END"];
const SITS: [&str; 4] = ["LINE", "BACK", "QB", "WR"];

/// How the person's club is, in the order of their places and then the bench.
fn all(w: &World, p: &Play) -> Vec<One> {
    let Some(shop) = w.query_ref::<&Shop>().next().copied() else { return Vec::new() };
    let Some(parts) = w.try_resource::<Parts>().map(|p| p.0.clone()) else { return Vec::new() };
    let (club, places) = (p.mine as usize & 1, if p.eleven != 0 { 11 } else { 7 });
    let bench = play::squad(&parts, club as u32).count().saturating_sub(places);
    let mut out: Vec<One> = wear::there(places, bench).filter_map(|k| {
        let part = play::robot(&parts, club as u32, k, places)?;
        let mut now = Athlete::default();
        shop.send(&mut now, club, k);
        // (Whoever is out there is as they are there.)
        if let Some(a) = w.query_ref::<&Athlete>().find(|a| wear::club(p, a) == club && a.which as usize == k) {
            now = *a;
        }
        let (_, top, gap) = seven::drawn(p, club as u32, k);
        let mut s = shop;
        (s.worn[club][k], s.wind[club][k]) = (now.worn, now.wind);
        Some(One {
            k,
            number: parts[part].name.rsplit('_').next().unwrap_or("").into(),
            job: if k < 11 { PLACE[k] } else { SITS[(k - 11) % 4] },
            place: shop.fills[club][..places].iter().position(|f| *f as usize == k),
            worn: now.worn,
            wind: now.wind,
            arm: now.arm,
            throws: now.threw,
            tough: top[TOUGHNESS] - 0.5 * gap[TOUGHNESS],
            has: top[STAMINA] - 0.5 * gap[STAMINA],
            fit: s.fit(club, k),
        })
    }).collect();
    out.sort_by_key(|o| o.place.map_or(100 + o.k, |p| p));
    out
}

impl Bench {
    pub fn shut(&mut self) {
        (self.open, self.taken, self.said) = (false, None, "");
        self.places.clear();
    }

    pub fn show(&mut self) {
        *self = Bench { open: true, ..Default::default() };
    }

    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Does> {
        let m = m?;
        self.places.iter().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands: up and down, and the one that takes.
    pub fn asks(&mut self, h: crate::pads::Hands) -> Vec<Does> {
        use margins::{A, AGAIN, B, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let (by, fresh) = (step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]), h.buttons & !was.buttons);
        let mut out = Vec::new();
        if by != 0 && self.rows > 0 {
            out.push(Does::Row((self.row as i32 - by).rem_euclid(self.rows as i32) as usize));
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.push(Does::Take);
        }
        if fresh & B != 0 {
            out.push(Does::Leave);
        }
        out
    }

    /// Does it. What the shop is to be from then on, if somebody changes places.
    pub fn act(&mut self, d: Does, w: &World, p: &Play) -> Option<Shop> {
        match d {
            Does::Row(k) => self.row = k,
            Does::Leave if self.taken.is_some() => self.taken = None,
            Does::Leave => self.shut(),
            Does::Take => {
                let men = all(w, p);
                let one = men.get(self.row)?;
                let Some(first) = self.taken.and_then(|k| men.iter().find(|m| m.k == k)) else {
                    self.said = "";
                    self.taken = Some(one.k);
                    return None;
                };
                let (a, b) = (first, one);
                if a.k == b.k {
                    self.taken = None;
                    return None;
                }
                let mut shop = w.query_ref::<&Shop>().next().copied()?;
                let club = p.mine as usize & 1;
                (shop.worn[club][a.k], shop.worn[club][b.k]) = (a.worn, b.worn);
                // (One of them has a place on the field, and the other one has to be able to play.)
                let done = match (a.place, b.place) {
                    (Some(place), _) => shop.swap(club, place, b.k),
                    (None, Some(place)) => shop.swap(club, place, a.k),
                    _ => false,
                };
                self.said = if done { "IN FROM THE NEXT PLAY ON" } else if a.place.is_none() && b.place.is_none() { "BOTH SIT ON THE BENCH" } else { "TOO BROKEN TO PLAY" };
                self.taken = None;
                return done.then_some(shop);
            }
        }
        None
    }

    pub fn draw(&mut self, out: &mut Vec<UiShape>, w: &World, p: &Play, size: (f32, f32), hot: Option<Does>, keys: bool) {
        let k = (size.1 / 1080.0).max(0.45);
        let men = all(w, p);
        self.rows = men.len();
        self.row = self.row.min(men.len().saturating_sub(1));
        self.places.clear();
        out.push(UiShape::panel(0.0, 0.0, size.0, size.1, 0.0, see([0, 0, 0], 0.50)));
        let high = 42.0 * k;
        let on = men.iter().filter(|m| m.place.is_some()).count();
        let (wide, tall) = (1240.0 * k, (170.0 * k + high * men.len() as f32 + 60.0 * k).max(760.0 * k));
        let (x, y) = ((size.0 - wide) * 0.5, (size.1 - tall) * 0.5);
        glass(out, x, y, wide, tall, k * 1.4, 1.0);
        write(out, "WEAR AND TEAR", x + 40.0 * k, y + 36.0 * k, 28.0 * k, see(WHITE, 1.0));
        // Everybody, in a row each.
        let s = 15.0 * k;
        let (rx, rw) = (x + 28.0 * k, 560.0 * k);
        for (z, name) in ["H", "B", "RA", "LA", "RL", "LL"].into_iter().enumerate() {
            write(out, name, rx + (176.0 + 30.0 * z as f32) * k - width(name, 11.0 * k) * 0.5, y + 84.0 * k, 11.0 * k, see(WHITE, 0.55));
        }
        write(out, "STAMINA", rx + 376.0 * k, y + 84.0 * k, 11.0 * k, see(WHITE, 0.55));
        write(out, "FIT", rx + 492.0 * k, y + 84.0 * k, 11.0 * k, see(WHITE, 0.55));
        for (i, m) in men.iter().enumerate() {
            let gap = if i >= on { 50.0 * k } else { 0.0 };
            let ry = y + 98.0 * k + gap + high * i as f32;
            if i == on {
                write(out, "BENCH", rx + 14.0 * k, ry - 26.0 * k, 12.0 * k, see(WHITE, 0.55));
            }
            let ty = ry + (high - s) * 0.5;
            let (own, taken) = (i == self.row, self.taken == Some(m.k));
            if own || hot == Some(Does::Row(i)) {
                out.push(UiShape::panel(rx, ry + 2.0 * k, rw, high - 4.0 * k, 10.0 * k, see(WHITE, if own { 0.15 } else { 0.07 })));
            }
            if taken {
                out.push(UiShape { rim: 2.0 * k, ..UiShape::panel(rx, ry + 2.0 * k, rw, high - 4.0 * k, 10.0 * k, see(AMBER, 1.0)) });
            }
            let out_of_it = wear::done_for(&m.worn);
            let c = see(WHITE, if out_of_it { 0.35 } else { 1.0 });
            write(out, &m.number, rx + 14.0 * k, ty, s, c);
            write(out, m.place.map_or(m.job, |p| PLACE[p]), rx + 62.0 * k, ty, s, see(WHITE, if out_of_it { 0.30 } else { 0.60 }));
            for (z, wz) in m.worn.iter().enumerate() {
                let at = [rx + (176.0 + 30.0 * z as f32) * k, ry + high * 0.5];
                let spot = UiShape::line(at, at, 15.0 * k, see(color(*wz), if *wz >= 1.0 { 0.8 } else { 0.95 }));
                out.push(if *wz >= 1.0 { UiShape { rim: 2.4 * k, ..spot } } else { spot });
            }
            if out_of_it {
                write(out, "OUT", rx + 372.0 * k, ty, s, see(color(1.0), 0.9));
            } else {
                bar(out, rx + 376.0 * k, ry + high * 0.5, 90.0 * k, 8.0 * k, m.wind, 1.0);
                write(out, &format!("{:.0}%", m.fit * 100.0), rx + 492.0 * k, ty, s, c);
            }
            self.places.push(([rx, ry, rw, high], Does::Row(i)));
        }
        // The one that is looked at.
        let Some(m) = men.get(self.row) else { return };
        let fx = x + 28.0 * k + rw + 40.0 * k;
        let (mid, top, h) = (fx + 285.0 * k, y + 104.0 * k, 440.0 * k);
        figure(out, mid, top, h, &m.worn, &[0.0; ZONES], 1.0);
        // What each part takes, beside it.
        let at: [(f32, f32); ZONES] = [(0.40, 0.02), (-0.62, 0.02), (0.40, 0.27), (-0.62, 0.27), (0.40, 0.66), (-0.62, 0.66)];
        for z in 0..ZONES {
            let (lx, ly) = (mid + at[z].0 * h, top + at[z].1 * h);
            let c = see(color(m.worn[z]), 1.0);
            write(out, wear::NAMES[z], lx, ly, 13.0 * k, see(WHITE, 0.75));
            write(out, word(m.worn[z]), lx, ly + 19.0 * k, 13.0 * k, c);
            let mut costs: Vec<(usize, f32)> = wear::costs(&m.worn, z).filter(|c| c.1 >= 0.5).collect();
            costs.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (i, (t, x)) in costs.iter().take(3).enumerate() {
                write(out, &format!("-{:.0} {}", x, SHORT[*t]), lx, ly + (40.0 + 18.0 * i as f32) * k, 13.0 * k, see(WHITE, 0.9));
            }
        }
        let by = top + h + 34.0 * k;
        for (i, (name, text, full)) in [("STAMINA", format!("OF {:.0}", m.has), m.wind), ("ARM", if m.throws == 1 { "1 THROW".into() } else { format!("{} THROWS", m.throws) }, m.arm), ("TOUGHNESS", format!("{:.0}", m.tough), m.tough / 99.0)].into_iter().enumerate() {
            let y = by + 34.0 * i as f32 * k;
            write(out, name, fx + 40.0 * k, y, 13.0 * k, see(WHITE, 0.75));
            bar(out, fx + 180.0 * k, y + 6.5 * k, 200.0 * k, 8.0 * k, full, 1.0);
            write(out, &text, fx + 405.0 * k, y, 13.0 * k, see(WHITE, 0.9));
        }
        // What to press.
        let line = y + tall - 40.0 * k;
        let said = if !self.said.is_empty() { self.said } else if self.taken.is_some() { "NOW WHOM IT CHANGES PLACES WITH" } else { "CHOOSE TWO TO CHANGE PLACES" };
        write(out, said, x + 40.0 * k, line, 14.0 * k, see(AMBER, 1.0));
        let (key, back) = if keys { ("SPACE", "B") } else { ("A", "B") };
        let mut at = x + wide - 40.0 * k;
        for (text, c) in [("BACK", WHITE), (back, AMBER), ("CHOOSE", WHITE), (key, AMBER)] {
            at -= width(text, 14.0 * k);
            write(out, text, at, line, 14.0 * k, see(c, 1.0));
            at -= if c == AMBER { 26.0 * k } else { 10.0 * k };
        }
    }
}
