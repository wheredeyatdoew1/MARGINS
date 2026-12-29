//! Wear and tear: how everybody of the person's club is, part by part, what that takes from them, and who comes in for
//! whom on the next play. B opens it, and the game waits meanwhile.

use crate::figure::{self, color, word};
use crate::kit::{BONE, DIM, Face, INK, LIME, LINE, Out, PANEL, RED, ROW, Watch, cells, center, comes, corners, decode, fine, frame, mid, plus, rect, right, see, write};
use crate::ui::{banner, heading};
use margins::play::{self, Play};
use margins::traits::{self, STAMINA, TOUGHNESS};
use margins::wear::{self, Shop, ZONES};
use margins::league::SHEET;
use margins::{Athlete, seven};
use russet_core::grunge::Parts;
use russet_core::hull::Hulls;
use russet_ecs::World;

/// Short names of the traits, for what a part costs.
const SHORT: [&str; traits::COUNT] = ["STR", "SPD", "AGI", "AWR", "PWR", "ACC", "REL", "HND", "BLK", "COV", "RSH", "TKL", "VIS", "KPW", "KAC", "TGH", "INT", "TUP", "SEC", "RTE", "STA", "ARM"];

/// Somebody of the club, as they are now.
struct One {
    k: usize,
    /// Which part of the scene it is.
    part: usize,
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
    /// Those who attack, those who defend, or those who kick.
    Unit(usize),
    Take,
    Leave,
}

#[derive(Default)]
pub struct Bench {
    pub open: bool,
    unit: usize,
    row: usize,
    /// Who is to change places with the next one chosen.
    taken: Option<usize>,
    rows: usize,
    places: Vec<([f32; 4], Does)>,
    was: crate::pads::Hands,
    said: &'static str,
    /// Since it opened, and since what changed.
    since: f32,
    watch: Watch,
}

/// What the parts of a squad are called.
const PARTS: [&str; 3] = ["OFFENSE", "DEFENSE", "SPECIAL TEAMS"];
const PLACE: [&str; 11] = ["LINE", "LINE", "BACK", "QB", "WR", "WR", "WR", "LINE", "LINE", "LINE", "END"];
const SITS: [&str; 4] = ["LINE", "BACK", "QB", "WR"];

/// How big the squads of a match are.
fn size_of(w: &World, p: &Play) -> wear::Size {
    let has = w.try_resource::<Parts>().map_or(0, |parts| [0, 1].map(|c| play::squad(&parts.0, c).count()).into_iter().min().unwrap_or(0));
    wear::Size::of(p.eleven != 0, has)
}

/// How the person's club is, in the order of their places and then the bench: those who attack (0), those who defend
/// (1), or those who kick and whoever brings a kick back (2). With so few of them that everybody does both, all of them.
fn all(w: &World, p: &Play, unit: usize) -> Vec<One> {
    let Some(shop) = w.query_ref::<&Shop>().next().copied() else { return Vec::new() };
    let Some(parts) = w.try_resource::<Parts>().map(|p| p.0.clone()) else { return Vec::new() };
    let cast = margins::cast::of(w);
    let (club, size) = (p.mine as usize & 1, size_of(w, p));
    let back = if size.full && unit == 2 { play::returner(p, &shop, cast.as_ref(), club, size) } else { None };
    let mut out: Vec<One> = size.all().filter(|k| !size.full || SHEET[*k].unit() == unit || back == Some(*k)).filter_map(|k| {
        let part = play::robot(&parts, cast.is_some(), club as u32, k, size)?;
        let mut now = Athlete::default();
        shop.send(&mut now, club, k);
        // (Whoever is out there is as they are there.)
        if let Some(a) = w.query_ref::<&Athlete>().find(|a| wear::club(p, a) == club && a.which as usize == k) {
            now = *a;
        }
        let (_, top, gap) = seven::drawn(p, cast.as_ref(), club as u32, k, size.full);
        let mut s = shop;
        let place = size.places().find(|q| shop.fills[club][*q] as usize == k);
        (s.worn[club][k], s.wind[club][k]) = (now.worn, now.wind);
        Some(One {
            k,
            part,
            number: parts[part].name.rsplit('_').next().unwrap_or("").into(),
            job: if back == Some(k) { "RET" } else if size.full { SHEET[place.unwrap_or(k)].short() } else if k < 11 { PLACE[place.unwrap_or(k)] } else { SITS[(k - 11) % 4] },
            place,
            worn: now.worn,
            wind: now.wind,
            arm: now.arm,
            throws: now.threw,
            tough: top[TOUGHNESS] - 0.5 * gap[TOUGHNESS],
            has: top[STAMINA] - 0.5 * gap[STAMINA],
            fit: s.fit(club, k),
        })
    }).collect();
    out.sort_by_key(|o| if back == Some(o.k) { 99 } else { o.place.unwrap_or(100 + o.k) });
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
        let to = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]);
        if to != 0 {
            out.push(Does::Unit((self.unit as i32 + to.signum()).clamp(0, 2) as usize));
        }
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
            Does::Unit(u) if size_of(w, p).full && u != self.unit => (self.unit, self.row, self.since, self.said) = (u, 0, 0.3, ""),
            Does::Unit(_) => {}
            Does::Leave if self.taken.is_some() => self.taken = None,
            Does::Leave => self.shut(),
            Does::Take => {
                let men = all(w, p, self.unit);
                let one = men.get(self.row)?;
                let whole: Vec<One> = [0, 1, 2].into_iter().flat_map(|u| all(w, p, u)).collect();
                let Some(first) = self.taken.and_then(|k| whole.iter().find(|m| m.k == k)) else {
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

    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, out: &mut Out, w: &World, p: &Play, size: (f32, f32), hot: Option<Does>, keys: bool, dt: f32) {
        let k = crate::ui::scale(size);
        self.since += dt;
        self.watch.step(dt);
        let since = self.since;
        let full = size_of(w, p).full;
        let men = all(w, p, self.unit);
        self.rows = men.len();
        self.row = self.row.min(men.len().saturating_sub(1));
        self.places.clear();
        rect(out, 0.0, 0.0, size.0, size.1, see(INK, 1.0));
        let band = 172.0 * k;
        banner(out, band, "WEAR AND TEAR", crate::ui::club_of(p, p.mine).0, size, k, since);
        // Everybody, in a row each.
        let on = men.iter().filter(|m| m.place.is_some()).count();
        let (x, wide_) = (band + 56.0 * k, 860.0 * k);
        let head = 96.0 * k;
        let foot = 84.0 * k;
        // (Eighteen have to fit as well as eleven.)
        let high = ((size.1 - head - foot - 64.0 * k) / men.len().max(1) as f32).min(58.0 * k).floor();
        if full {
            for (u, word) in PARTS.into_iter().enumerate() {
                let (tx, ty, tw, th) = (x + 250.0 * k * u as f32, head - 58.0 * k, 240.0 * k, 34.0 * k);
                let own = u == self.unit;
                rect(out, tx, ty, tw, th, see(if own { BONE } else if hot == Some(Does::Unit(u)) { LIME } else { PANEL }, 1.0));
                center(out, Face::Bold.at(14.0 * k), word, tx + tw * 0.5, ty + th * 0.5, see(if own || hot == Some(Does::Unit(u)) { INK } else { BONE }, 1.0));
                self.places.push(([tx, ty, tw, th], Does::Unit(u)));
            }
        } else {
            heading(out, "ON THE FIELD", on, x, head - 40.0 * k, wide_, k);
        }
        let (small, bold) = (Face::Mono.at(11.0 * k), Face::Bold.at(14.0 * k));
        let dots = x + 236.0 * k;
        let (wind, fit_) = (x + 540.0 * k, x + wide_ - 24.0 * k);
        for (z, name) in ["HD", "BD", "RA", "LA", "RL", "LL"].into_iter().enumerate() {
            center(out, small, name, dots + (15.0 + 42.0 * z as f32) * k, head - 6.0 * k, see(DIM, 1.0));
        }
        mid(out, small, "STAMINA", wind, head - 6.0 * k, see(DIM, 1.0));
        right(out, small, "FIT", fit_, head - 6.0 * k, see(DIM, 1.0));
        let chose = self.watch.since("row", self.row as u64);
        for (i, m) in men.iter().enumerate() {
            let y = head + 10.0 * k + high * i as f32 + if i >= on { 44.0 * k } else { 0.0 };
            if i == on {
                heading(out, "BENCH", men.len() - on, x, y - 30.0 * k, wide_, k);
            }
            let (own, taken) = (i == self.row, self.taken == Some(m.k));
            let out_of_it = wear::done_for(&m.worn);
            let from = out.len();
            let h = high - 4.0 * k;
            let cy = y + h * 0.5;
            rect(out, x, y, wide_, h, see(if own { LIME } else if taken { BONE } else if hot == Some(Does::Row(i)) || i % 2 == 1 { ROW } else { PANEL }, 1.0));
            let (ink, dim) = if own || taken { (INK, INK) } else if out_of_it { (LINE, LINE) } else { (BONE, DIM) };
            mid(out, small, &format!("{:02}", i + 1), x + 18.0 * k, cy, see(dim, 1.0));
            mid(out, Face::Big.at(24.0 * k), &m.number, x + 62.0 * k, cy, see(ink, 1.0));
            mid(out, bold, m.job, x + 124.0 * k, cy, see(dim, 1.0));
            for (z, wz) in m.worn.iter().enumerate() {
                let (bx, bw, bh) = (dots + 42.0 * k * z as f32, 30.0 * k, h - 18.0 * k);
                let by = cy - bh * 0.5;
                if own || taken {
                    rect(out, bx - 2.0 * k, by - 2.0 * k, bw + 4.0 * k, bh + 4.0 * k, see(INK, 1.0));
                }
                if *wz >= 1.0 {
                    frame(out, bx, by, bw, bh, 2.0 * k, see(RED, 1.0));
                    center(out, bold, "X", bx + bw * 0.5, cy, see(RED, 1.0));
                } else {
                    // (What is left of it, from below.)
                    let left = (1.0 - *wz).clamp(0.08, 1.0);
                    rect(out, bx, by, bw, bh, see(LINE, 0.55));
                    rect(out, bx, by + bh * (1.0 - left), bw, bh * left, see(color(*wz), 1.0));
                }
            }
            if out_of_it {
                mid(out, bold, "OUT", wind, cy, see(if own { INK } else { RED }, 1.0));
            } else {
                if own || taken {
                    rect(out, wind - 4.0 * k, cy - 9.0 * k, 188.0 * k, 18.0 * k, see(INK, 1.0));
                }
                cells(out, wind, cy - 5.0 * k, 180.0 * k, 10.0 * k, 16, m.wind, if m.wind < 0.25 { RED } else { BONE }, 1.0);
                right(out, Face::Big.at(20.0 * k), &format!("{:.0}%", m.fit * 100.0), fit_, cy, see(ink, 1.0));
            }
            let came = since - 0.08 - 0.018 * i as f32;
            comes(out, from, [x, y, wide_, h], if own { came.min(chose) } else { came }, 9.0, k, if own && came > chose { BONE } else { LIME });
            self.places.push(([x, y, wide_, high], Does::Row(i)));
        }
        // The one that is looked at.
        if let Some(m) = men.get(self.row) {
            self.close(out, w, m, x + wide_ + 56.0 * k, size, k, since.min(chose));
        }
        // What to press.
        let bar = 56.0 * k;
        let y = size.1 - bar;
        rect(out, band, y, size.0 - band, bar, see(PANEL, 1.0));
        rect(out, band, y, size.0 - band, fine(k), see(LINE, 1.0));
        let said = if !self.said.is_empty() { self.said } else if self.taken.is_some() { "NOW WHOM IT CHANGES PLACES WITH" } else { "CHOOSE TWO TO CHANGE PLACES" };
        let spoke = self.watch.since("said", said.len() as u64);
        rect(out, x, y + bar * 0.5 - 5.0 * k, 10.0 * k, 10.0 * k, see(LIME, 1.0));
        mid(out, bold, &decode(said, spoke), x + 26.0 * k, y + bar * 0.5, see(LIME, 1.0));
        let mut at = size.0 - 34.0 * k;
        for (key, does) in [("B", "BACK"), (if keys { "SPACE" } else { "A" }, "CHOOSE")] {
            at -= crate::kit::does_wide(key, does, 30.0 * k);
            crate::kit::does(out, key, does, at, y + bar * 0.5, 30.0 * k, 1.0);
            at -= 28.0 * k;
        }
    }

    /// Whoever is chosen, large, with what each part of them takes away beside it.
    #[allow(clippy::too_many_arguments)]
    fn close(&self, out: &mut Out, w: &World, m: &One, x: f32, size: (f32, f32), k: f32, since: f32) {
        let (Some(parts), Some(hulls)) = (w.try_resource::<Parts>(), w.try_resource::<Hulls>()) else { return };
        let wide_ = size.0 - x - 40.0 * k;
        let (y, h) = (56.0 * k, size.1 - 56.0 * k - 84.0 * k);
        let from = out.len();
        corners(out, x, y, wide_, h, 22.0 * k, 3.0 * k, see(BONE, 1.0));
        let one = (5.4 * k).round().max(1.0);
        let tall = (h * 0.66 / one).floor();
        let f = figure::of(&parts.0[m.part], &hulls.0, tall as usize);
        let (mid_, top) = (x + wide_ * 0.5, y + 96.0 * k);
        // (A grid of fine crosses behind it.)
        for i in 0..5 {
            for j in 0..6 {
                plus(out, x + wide_ * (i as f32 + 0.5) / 5.0, y + h * 0.82 * (j as f32 + 0.5) / 6.0, 5.0 * k, 1.0, see(LINE, 0.8));
            }
        }
        f.draw(out, mid_, top, one, &m.worn, &[0.0; ZONES], self.since, 1.0);
        write(out, Face::Big.at(44.0 * k), &m.number, x + 22.0 * k, y + 22.0 * k, see(LIME, 1.0));
        right(out, Face::Wide.at(16.0 * k), m.job, x + wide_ - 22.0 * k, y + 34.0 * k, see(BONE, 1.0));
        // What each part takes, beside it, with a line to it.
        let small = Face::Mono.at(11.0 * k);
        let bold = Face::Bold.at(14.0 * k);
        for z in 0..ZONES {
            // (Its right is on the right, as it is seen from behind; head and body have a side each.)
            let to_right = matches!(z, wear::SKULL) || z >= 2 && z % 2 == 0;
            let ty = top + [0.04, 0.04, 0.38, 0.38, 0.74, 0.74][z] * tall * one;
            let c = see(color(m.worn[z]), 1.0);
            let edge = if to_right { x + wide_ - 22.0 * k } else { x + 22.0 * k };
            let long = 118.0 * k;
            let mut line = |t, text: &str, y: f32, c| { if to_right { right(out, t, text, edge, y, c) } else { mid(out, t, text, edge, y, c) }; };
            line(small, wear::NAMES[z], ty - 14.0 * k, see(DIM, 1.0));
            line(bold, word(m.worn[z]), ty + 14.0 * k, c);
            let mut costs: Vec<(usize, f32)> = wear::costs(&m.worn, z).filter(|c| c.1 >= 0.5).collect();
            costs.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (i, (t, x)) in costs.iter().take(3).enumerate() {
                line(small, &format!("-{:.0} {}", x, SHORT[*t]), ty + (36.0 + 20.0 * i as f32) * k, see(BONE, 1.0));
            }
            // The line: along under the name, then to the middle of the part.
            let [mx, my] = f.mids[z];
            let (px, py) = (mid_ + (mx - f.wide as f32 * 0.5) * one, top + my * one);
            let inner = if to_right { edge - long } else { edge + long };
            rect(out, edge.min(inner), ty, long, fine(k), see(LINE, 1.0));
            rect(out, inner, ty.min(py), fine(k), (ty - py).abs(), see(LINE, 1.0));
            rect(out, inner.min(px), py, (inner - px).abs(), fine(k), see(LINE, 1.0));
            rect(out, px - 5.0 * k, py - 5.0 * k, 10.0 * k, 10.0 * k, see(INK, 1.0));
            frame(out, px - 5.0 * k, py - 5.0 * k, 10.0 * k, 10.0 * k, 2.0 * k, see(BONE, 1.0));
        }
        let by = y + h - 104.0 * k;
        rect(out, x + 22.0 * k, by - 24.0 * k, wide_ - 44.0 * k, fine(k), see(LINE, 1.0));
        for (i, (name, text, full)) in [("STAMINA", format!("OF {:.0}", m.has), m.wind), ("ARM", if m.throws == 1 { "1 THROW".into() } else { format!("{} THROWS", m.throws) }, m.arm), ("TOUGHNESS", format!("{:.0}", m.tough), m.tough / 99.0)].into_iter().enumerate() {
            let y = by + 32.0 * i as f32 * k;
            mid(out, small, name, x + 22.0 * k, y, see(DIM, 1.0));
            cells(out, x + 130.0 * k, y - 6.0 * k, wide_ - 270.0 * k, 12.0 * k, 20, full, if i == 2 { BONE } else if full < 0.25 { RED } else { LIME }, 1.0);
            right(out, bold, &text, x + wide_ - 22.0 * k, y, see(BONE, 1.0));
        }
        comes(out, from, [x, y, wide_, h], since - 0.05, 9.0, k, LIME);
    }
}
