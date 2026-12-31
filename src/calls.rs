//! All the plays there are, side by side, to scroll through and pick from: with the routes of each, where everybody
//! stands, and which one the coach would take. They come up on their own before the snap, and X brings them back.

use crate::kit::{BONE, DIM, Face, INK, LINE, LIT, Out, PANEL, PLATE, RED, ROW, Watch, center, clip, comes, fine, fit, frame, keys, mid, mix, rect, right, see, wide};
use crate::settings::{self, Is};
use margins::cover::{self, DEEP, MAN};
use margins::eleven::{self, Kind};
use margins::play::{MATCH, Play, SET};
use margins::seven::{self, RUNNER, YARD};
use margins::kicks;
use margins::traits::Job;
use russet_render::UiShape;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// This one of the list is looked at, and taken.
    Row(usize),
    Take,
    /// So many to the side; this group, or the next one.
    By(i32),
    Tab(usize),
    Next(i32),
    /// The other way round.
    Flip,
    Leave,
}

/// A way somebody runs, or where they are to stay: places as (across, upfield) from the ball (m).
#[derive(Clone, Default)]
struct Art {
    ways: Vec<(Vec<[f32; 2]>, bool)>,
    /// Who stands where: theirs or not, and whether it is the one the ball goes to.
    men: Vec<([f32; 2], bool, bool)>,
    /// Zones: their middle, how wide, and whether it is a deep one.
    zones: Vec<([f32; 2], f32, bool)>,
}

#[derive(Clone)]
struct Item {
    k: u32,
    name: &'static str,
    small: &'static str,
    kind: &'static str,
    tab: &'static str,
    art: Art,
}

#[derive(Default)]
pub struct Calls {
    pub open: bool,
    /// Which play of the match they last came up for, and what the coach said then.
    count: u32,
    coach: u32,
    defends: bool,
    flip: bool,
    made: Option<(u32, u32, bool, bool)>,
    items: Vec<Item>,
    tabs: Vec<&'static str>,
    tab: usize,
    /// Which one is looked at (of those the group has), and how far the row has moved.
    row: usize,
    slid: f32,
    was: crate::pads::Hands,
    places: Vec<([f32; 4], Does)>,
    since: f32,
    watch: Watch,
}

const KICKS: &str = "KICKS";
/// How wide a card is, next to its height; and how much of the screen all of it takes.
const CARD: f32 = 1.02;
const HIGH: f32 = 372.0;

/// What the play `k` of theirs looks like.
fn art(p: &Play, k: u32, flip: bool, defends: bool) -> Art {
    let mut q = *p;
    (q.kick, q.tries) = (0, 0);
    // (In the middle of the field: the same picture wherever they are.)
    (q.line, q.first) = (-10.0 * YARD, 0.0);
    q.flip = (q.flip ^ flip as u32) & 1;
    if defends { q.cover = k } else { q.call = k }
    let at = |x: f32, z: f32| [z, x - q.line];
    let mut a = Art::default();
    if q.eleven == 0 {
        let s = if q.flip == 0 { 1.0 } else { -1.0 };
        for (slot, x, z) in [(1u32, -0.7, -15.0), (2, -0.7, 15.0), (3, -1.6, 6.8 * s), (RUNNER, -4.6, -1.9 * s)] {
            let from = glam::Vec3::new(q.line + x, 0.0, z);
            let mut way = vec![[z, x]];
            way.extend(seven::route(&q, slot, from).iter().map(|w| at(w[0], w[1])));
            a.ways.push((way, eleven::first(&q, slot)));
            a.men.push(([z, x], false, eleven::first(&q, slot)));
        }
        a.men.extend([([0.0, -5.0], false, false), ([-1.05, -0.8], false, false), ([1.05, -0.8], false, false)]);
        return a;
    }
    let all = eleven::line_up(&q);
    let runs = eleven::only_runs(&q);
    for l in &all {
        let me = at(l.at.x, l.at.z);
        let theirs = l.team == 1;
        if theirs && !defends {
            continue;
        }
        let has = !defends && if runs { l.slot == RUNNER } else { eleven::first(&q, l.slot) };
        a.men.push((me, theirs, has));
        if defends {
            if !theirs {
                continue;
            }
            if l.job == Job::Rusher {
                a.ways.push((vec![me, [me[0] * 0.55, -3.6]], l.slot == seven::BACKER || l.slot == eleven::WILL));
            } else if l.duty == MAN {
                if let Some(m) = l.marks.and_then(|m| all.iter().find(|x| x.slot == m)) {
                    a.ways.push((vec![me, at(m.at.x + 0.8, m.at.z)], false));
                }
            } else {
                let to = [l.zone[1], l.zone[0]];
                a.ways.push((vec![me, to], false));
                a.zones.push((to, l.zone[2].min(11.0), l.duty == DEEP));
            }
        } else if !l.path.is_empty() && !(runs && l.slot != RUNNER) {
            let mut way = vec![me];
            way.extend(l.path.iter().map(|w| at(w[0], w[1])));
            a.ways.push((way, has));
        }
    }
    a
}

fn items(p: &Play, flip: bool, defends: bool) -> Vec<Item> {
    if defends {
        const WHAT: [&str; 5] = ["ONE DEEP", "TWO DEEP", "THREE DEEP", "SIX RUSH", "FOUR DEEP"];
        return cover::CALLS.iter().enumerate().map(|(k, name)| Item { k: k as u32, name, small: WHAT[k], kind: if k as u32 == cover::BLITZ { "BLITZ" } else if k as u32 == cover::MAN_FREE { "MAN" } else { "ZONE" }, tab: "", art: art(p, k as u32, false, true) }).collect();
    }
    let n = if p.eleven != 0 { eleven::PLAYS.len() } else { seven::PLAYS.len() } as u32;
    let mut out: Vec<Item> = (0..n).map(|k| {
        let art = art(p, k, flip, false);
        if p.eleven == 0 {
            return Item { k, name: seven::PLAYS[k as usize].0, small: "SPREAD", kind: "PASS", tab: "", art };
        }
        let c = &eleven::PLAYS[k as usize];
        let kind = match c.kind { Kind::Run => "RUN", Kind::Read => "OPTION", Kind::Rpo => "RPO", Kind::Pass => "PASS", Kind::Fake => "PLAY ACTION" };
        let from = eleven::FORMATIONS[c.from as usize];
        Item { k, name: c.name, small: from, kind, tab: from, art }
    }).collect();
    let kick = |k, name, small| Item { k, name, small, kind: "KICK", tab: KICKS, art: Art::default() };
    if p.tries != 0 {
        out.push(kick(n, "EXTRA POINT", "FOR ONE"));
    } else {
        out.extend([kick(n, "PUNT", "FOURTH DOWN"), kick(n + 1, "FIELD GOAL", "FOR THREE")]);
    }
    out
}

impl Calls {
    /// Whether whoever plays has something to choose just now, and for which side of the ball.
    fn can(p: &Play) -> Option<bool> {
        let set = p.drill == MATCH && p.phase == SET && p.auto == 0 && p.over == 0 && !matches!(p.kick, kicks::OFF | kicks::ONSIDE);
        (set && (p.side == 0 || p.eleven != 0 && p.kick == 0)).then_some(p.side != 0)
    }

    pub fn shut(&mut self) {
        self.open = false;
        self.places.clear();
    }

    /// Which call somebody looks at just now, of those for the attack.
    pub fn looks(&self) -> Option<u32> {
        let k = *self.list().get(self.row)?;
        self.items.get(k).filter(|_| self.open && !self.defends).map(|i| i.k)
    }

    /// Opens them, or puts them away.
    pub fn turn(&mut self, p: &Play, h: crate::pads::Hands) {
        if self.open {
            return self.shut();
        }
        let Some(defends) = Calls::can(p) else { return };
        let coach = if defends { p.cover } else { kicks::call(p) };
        *self = Calls { open: true, count: p.count, coach: if p.count == self.count { self.coach } else { coach }, defends, was: h, ..Default::default() };
        self.makes(p);
        self.row = self.list().iter().position(|k| self.items[*k].k == coach).unwrap_or(0);
        self.slid = self.row as f32;
    }

    /// Goes on by `dt`: up they come with a new play, and away once the ball is snapped.
    pub fn step(&mut self, p: &Play, h: crate::pads::Hands, dt: f32) {
        self.since += dt;
        self.watch.step(dt);
        self.slid += (self.row as f32 - self.slid) * (1.0 - (-13.0 * dt).exp());
        let can = Calls::can(p);
        if self.open && (can.is_none() || p.count != self.count) {
            self.shut();
        }
        if let Some(defends) = can.filter(|_| p.count != self.count) {
            self.count = p.count;
            self.coach = if defends { p.cover } else { kicks::call(p) };
            let when = settings::of(Is::Calls);
            if !self.open && (when == 2 || when == 1 && !defends) {
                self.turn(p, h);
            }
        }
    }

    fn makes(&mut self, p: &Play) {
        let now = (p.count, p.flip, self.flip, self.defends);
        if self.made == Some(now) {
            return;
        }
        self.made = Some(now);
        self.items = items(p, self.flip, self.defends);
        self.tabs = vec!["ALL"];
        for i in &self.items {
            if !i.tab.is_empty() && !self.tabs.contains(&i.tab) {
                self.tabs.push(i.tab);
            }
        }
    }

    /// Those the group has.
    fn list(&self) -> Vec<usize> {
        let tab = self.tabs.get(self.tab).copied().unwrap_or("ALL");
        (0..self.items.len()).filter(|i| self.tab == 0 || self.items[*i].tab == tab).collect()
    }

    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Does> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands.
    pub fn asks(&mut self, h: crate::pads::Hands) -> Vec<Does> {
        use margins::{A, B, JUKE_LEFT, JUKE_RIGHT, LB, RB, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let fresh = h.buttons & !was.buttons;
        let mut out = Vec::new();
        let by = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]) + (fresh & JUKE_RIGHT != 0) as i32 - (fresh & JUKE_LEFT != 0) as i32;
        if by != 0 {
            out.push(Does::By(by.signum()));
        }
        let to = -step(h.left[1], was.left[1]) - step(h.right[1], was.right[1]) + (fresh & LB != 0) as i32;
        if to != 0 {
            out.push(Does::Next(to.signum()));
        }
        if fresh & RB != 0 {
            out.push(Does::Flip);
        }
        if fresh & (SNAP | A) != 0 {
            out.push(Does::Take);
        }
        if fresh & B != 0 {
            out.push(Does::Leave);
        }
        out
    }

    /// Does it. What is to be played, if one is taken ([`Play::asks`]).
    pub fn act(&mut self, d: Does, p: &Play) -> Option<u32> {
        let n = self.list().len();
        match d {
            Does::Row(k) => {
                self.row = k.min(n.saturating_sub(1));
                return self.act(Does::Take, p);
            }
            Does::By(by) => self.row = (self.row as i32 + by).clamp(0, n as i32 - 1) as usize,
            Does::Tab(t) => {
                let on = self.list().get(self.row).copied();
                self.tab = t.min(self.tabs.len() - 1);
                self.row = self.list().iter().position(|k| Some(*k) == on).unwrap_or(0);
                self.slid = self.row as f32;
            }
            Does::Next(by) => return self.act(Does::Tab((self.tab as i32 + by).rem_euclid(self.tabs.len() as i32) as usize), p),
            Does::Flip => {
                if !self.defends && p.eleven != 0 {
                    self.flip = !self.flip;
                    self.makes(p);
                }
            }
            Does::Take => {
                let k = *self.list().get(self.row)?;
                self.shut();
                return Some(seven::asks(self.items[k].k, self.flip, self.defends));
            }
            Does::Leave => self.shut(),
        }
        None
    }

    /// All of it, along the lower edge. `hot`: what the mouse is on.
    pub fn draw(&mut self, out: &mut Out, p: &Play, size: (f32, f32), hot: Option<Does>, typed: bool) {
        if !self.open {
            return;
        }
        let k = crate::ui::scale(size);
        let list = self.list();
        let h = HIGH * k;
        let y = size.1 - h;
        // (It lets the field through, but not what else stands down there.)
        out.retain(|s| s.at[1] < y);
        let from = out.len();
        self.places.clear();
        rect(out, 0.0, y, size.0, h, see(INK, 0.66));
        rect(out, 0.0, y, size.0, 3.0 * k, see(LIT, 1.0));
        // ---- What it is for, and the groups.
        let (edge, top) = (28.0 * k, y + 32.0 * k);
        let small = Face::Mono.at(12.0 * k);
        let mut x = edge + mid(out, Face::Big.at(24.0 * k), if self.defends { "CHOOSE A DEFENSE" } else { "CHOOSE A PLAY" }, edge, top, see(LIT, 1.0)) + 26.0 * k;
        for (i, t) in self.tabs.iter().enumerate().filter(|_| self.tabs.len() > 1) {
            let long = wide(small, t) + 26.0 * k;
            let (on, over) = (i == self.tab, hot == Some(Does::Tab(i)));
            let b = [x, top - 14.0 * k, long, 28.0 * k];
            rect(out, b[0], b[1], b[2], b[3], see(if on { LIT } else if over { LINE } else { ROW }, 1.0));
            center(out, small, t, x + long * 0.5, top, see(if on { INK } else { BONE }, 1.0));
            self.places.push((b, Does::Tab(i)));
            x += long + 5.0 * k;
        }
        right(out, small, &format!("{} / {}", self.row + 1, list.len()), size.0 - edge, top, see(DIM, 1.0));
        let down = if p.tries != 0 { "TRY".to_string() } else { crate::ui::down(p) };
        right(out, Face::Bold.at(15.0 * k), &down, size.0 - edge - 92.0 * k, top, see(BONE, 1.0));
        // ---- The cards: the one that is looked at stays in the middle, but for the ends of the row.
        let (cy, ch) = (y + 60.0 * k, 254.0 * k);
        let (cw, gap) = (CARD * ch, 10.0 * k);
        let room = size.0 - 2.0 * edge;
        let all = list.len() as f32 * (cw + gap) - gap;
        let off = (self.slid * (cw + gap) + cw * 0.5 - room * 0.5).clamp(0.0, (all - room).max(0.0));
        // (A few of them stand in the middle.)
        let off = if all < room { (all - room) * 0.5 } else { off };
        let first = out.len();
        for (i, n) in list.iter().enumerate() {
            let x = edge + i as f32 * (cw + gap) - off;
            if x + cw < 0.0 || x > size.0 {
                continue;
            }
            let on = i == self.row;
            let over = hot == Some(Does::Row(i));
            card(out, &self.items[*n], [x, cy, cw, ch], k, on, over, self.items[*n].k == self.coach);
            self.places.push(([x, cy, cw, ch], Does::Row(i)));
        }
        clip(out, first, [0.0, cy - 4.0 * k, size.0, cy + ch + 4.0 * k]);
        // ---- How far along it is, and what there is to press.
        let bar = cy + ch + 12.0 * k;
        if all > room {
            rect(out, edge, bar, room, 3.0 * k, see(ROW, 1.0));
            rect(out, edge + room * off / all, bar, room * room / all, 3.0 * k, see(LIT, 1.0));
        }
        let mut list: Vec<(&str, &str)> = if typed { vec![("WHEEL", "SCROLL"), ("CLICK", "PICK"), ("X", "CLOSE")] } else { vec![("LS", "SCROLL"), ("A", "PICK"), ("B", "CLOSE")] };
        if self.tabs.len() > 1 {
            list.insert(1, (if typed { "W S" } else { "LB" }, "FORMATION"));
        }
        if !self.defends && p.eleven != 0 {
            list.insert(list.len() - 1, (if typed { "F" } else { "RB" }, "FLIP"));
        }
        for (b, l) in keys(out, &list, size.0 * 0.5, bar + 24.0 * k, 24.0 * k, k, 1.0).into_iter().zip(&list) {
            match l.1 { "FLIP" => self.places.push((b, Does::Flip)), "CLOSE" => self.places.push((b, Does::Leave)), "PICK" => self.places.push((b, Does::Take)), _ => {} }
        }
        comes(out, from, [0.0, y, size.0, h], self.since, 9.0, k, LIT);
    }
}

fn line(out: &mut Out, a: [f32; 2], b: [f32; 2], thick: f32, c: [u8; 4]) {
    out.push(UiShape::line(a, b, thick, c));
}

/// One of them: its picture, what it is called and where it is played from.
fn card(out: &mut Out, it: &Item, [x, y, w, h]: [f32; 4], k: f32, on: bool, over: bool, coach: bool) {
    let foot = 58.0 * k;
    rect(out, x, y, w, h, see(if over && !on { mix(PANEL, ROW, 0.7) } else { PANEL }, PLATE));
    let pic = h - foot;
    // (Eighteen metres to each side; the ball lies a third of the way up.)
    let s = w / 37.0;
    let (cx, cy) = (x + w * 0.5, y + pic * 0.68);
    let from = out.len();
    let to = |p: [f32; 2]| [cx + p[0] * s, cy - p[1] * s];
    for n in -1..=3 {
        rect(out, x, cy - n as f32 * 5.0 * YARD * s, w, fine(k * 0.7), see(LINE, if n == 0 { 0.0 } else { 0.45 }));
    }
    rect(out, x, cy, w, fine(k * 1.6), see(BONE, 0.65));
    if it.tab == KICKS {
        // The posts, or the foot: no routes.
        let (a, b) = (to([0.0, -3.0]), to([0.0, 9.0]));
        line(out, a, b, 3.0 * k, see(LIT, 1.0));
        if it.name != "PUNT" {
            let (l, r) = (to([-3.0, 9.0]), to([3.0, 9.0]));
            line(out, l, r, 3.0 * k, see(LIT, 1.0));
            line(out, l, [l[0], l[1] - 34.0 * k], 3.0 * k, see(LIT, 1.0));
            line(out, r, [r[0], r[1] - 34.0 * k], 3.0 * k, see(LIT, 1.0));
        } else {
            for d in [-1.0f32, 1.0] {
                line(out, b, [b[0] + d * 10.0 * k, b[1] + 13.0 * k], 3.0 * k, see(LIT, 1.0));
            }
        }
    }
    for (at, r, deep) in &it.art.zones {
        let c = to(*at);
        let (hw, hh) = (r * s, if *deep { 2.6 } else { 2.0 } * s);
        out.push(UiShape::panel(c[0] - hw, c[1] - hh, 2.0 * hw, 2.0 * hh, hh, see(if *deep { BONE } else { DIM }, 0.30)));
    }
    let room = [x + 5.0 * k, y + 5.0 * k, x + w - 5.0 * k, y + pic - 4.0 * k];
    for (way, first) in it.art.ways.iter().map(|w| (w, false)).filter(|w| !w.0.1).chain(it.art.ways.iter().map(|w| (w, true)).filter(|w| w.0.1)) {
        let c = see(if first { RED } else { LIT }, if first { 1.0 } else { 0.82 });
        let t = if first { 3.6 } else { 2.4 } * k;
        let mut pts: Vec<[f32; 2]> = way.0.iter().map(|p| to(*p)).collect();
        // (What goes on past the picture ends at its edge.)
        for i in 1..pts.len() {
            let (a, b) = (pts[i - 1], pts[i]);
            let mut u = 1.0f32;
            for d in 0..2 {
                let v = b[d] - a[d];
                if v > 0.0 && b[d] > room[d + 2] { u = u.min((room[d + 2] - a[d]) / v) }
                if v < 0.0 && b[d] < room[d] { u = u.min((room[d] - a[d]) / v) }
            }
            if u < 1.0 {
                pts[i] = [a[0] + (b[0] - a[0]) * u.max(0.0), a[1] + (b[1] - a[1]) * u.max(0.0)];
                pts.truncate(i + 1);
                break;
            }
        }
        for q in pts.windows(2) {
            line(out, q[0], q[1], t, c);
        }
        // An arrow head at the end of it.
        if let [.., a, b] = pts[..] {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.01);
            let (d, n) = ([d[0] / l, d[1] / l], 8.0 * k);
            for e in [-1.0f32, 1.0] {
                line(out, b, [b[0] - (d[0] * 0.8 - e * d[1] * 0.6) * n, b[1] - (d[1] * 0.8 + e * d[0] * 0.6) * n], t, c);
            }
        }
    }
    for (at, theirs, has) in &it.art.men {
        let c = to(*at);
        let r = 5.2 * k;
        if *theirs {
            // A cross.
            for e in [-1.0f32, 1.0] {
                line(out, [c[0] - r * 0.8, c[1] - e * r * 0.8], [c[0] + r * 0.8, c[1] + e * r * 0.8], 2.4 * k, see(LIT, 1.0));
            }
        } else {
            let fill = if *has { RED } else { LIT };
            let dim = if it.art.zones.is_empty() && !it.art.men.iter().any(|m| m.1) { 1.0 } else { 0.35 };
            out.push(UiShape::panel(c[0] - r, c[1] - r, 2.0 * r, 2.0 * r, r, see(fill, dim)));
        }
    }
    clip(out, from, [x, y, x + w, y + pic]);
    // ---- What it is called.
    let fy = y + pic;
    let (back, ink, faint) = if on { (LIT, INK, mix(INK, LIT, 0.35)) } else { (ROW, LIT, DIM) };
    rect(out, x, fy, w, foot, see(back, 1.0));
    let name = fit(Face::Big.at(20.0 * k), it.name, w - 24.0 * k);
    mid(out, name, it.name, x + 12.0 * k, fy + 21.0 * k, see(ink, 1.0));
    mid(out, Face::Mono.at(11.0 * k), it.small, x + 12.0 * k, fy + 43.0 * k, see(faint, 1.0));
    right(out, Face::Mono.at(11.0 * k), it.kind, x + w - 12.0 * k, fy + 43.0 * k, see(faint, 1.0));
    if coach {
        let t = Face::Mono.at(11.0 * k);
        let long = wide(t, "COACH'S PICK") + 16.0 * k;
        rect(out, x, y, long, 22.0 * k, see(LIT, 1.0));
        mid(out, t, "COACH'S PICK", x + 8.0 * k, y + 11.0 * k, see(INK, 1.0));
    }
    frame(out, x, y, w, h, if on { 3.0 * k } else { fine(k) }, see(if on { LIT } else { LINE }, if on { 1.0 } else { 0.8 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every play has a card with its own picture, one of them is the coach's, and whatever is taken is what is asked for.
    #[test]
    fn every_play_is_there_to_be_picked() {
        let app = crate::alone(3, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
        let mut p = crate::game(&app).1;
        (p.phase, p.auto, p.over, p.kick, p.then_kick, p.tries, p.side, p.count) = (SET, 0, 0, 0, 0, 0, 0, 7);
        let mut c = Calls::default();
        c.step(&p, Default::default(), 0.1);
        assert!(c.open && c.items.len() == eleven::PLAYS.len() + 2 && c.items[c.list()[c.row]].k == kicks::call(&p));
        for i in &c.items[..eleven::PLAYS.len()] {
            assert!(i.art.men.len() == 11 && !i.art.ways.is_empty(), "{}", i.name);
            let runs = matches!(eleven::PLAYS[i.k as usize].kind, Kind::Run);
            assert_eq!(i.art.ways.iter().filter(|w| w.1).count(), 1, "{}: one of them is the first to look at", i.name);
            assert!(!runs || i.art.ways.len() == 1);
        }
        // Drawn on a large screen and on a small one, all of it stays inside; every card is reached by going on.
        for size in [(2560.0, 1440.0), (1280.0, 720.0), (640.0, 360.0)] {
            c.act(Does::Tab(0), &p);
            c.act(Does::By(-99), &p);
            for n in 0..c.items.len() {
                (c.row, c.slid) = (n, n as f32);
                let mut out = Vec::new();
                c.draw(&mut out, &p, size, None, true);
                let r = c.places.iter().find(|x| x.1 == Does::Row(n)).unwrap().0;
                assert!(r[0] >= 0.0 && r[0] + r[2] <= size.0 + 1.0 && r[1] + r[3] <= size.1, "{n} at {size:?}: {r:?}");
            }
        }
        // Round the other way the picture is the other way round.
        let was: f32 = c.items[0].art.ways.iter().flat_map(|w| &w.0).map(|q| q[0]).sum();
        c.act(Does::Flip, &p);
        let now: f32 = c.items[0].art.ways.iter().flat_map(|w| &w.0).map(|q| q[0]).sum();
        assert!((was - now).abs() > 0.5);
        assert_eq!(c.act(Does::Row(4), &p), Some(seven::asks(4, true, false)));
        assert!(!c.open);
        // The next play is somebody else's ball.
        (p.side, p.count) = (1, 8);
        c.step(&p, Default::default(), 0.1);
        assert!(c.open && c.defends && c.items.len() == cover::CALLS.len() && c.items.iter().all(|i| i.art.men.len() == 22));
        p.phase = margins::play::LIVE;
        c.step(&p, Default::default(), 0.1);
        assert!(!c.open, "the ball is snapped");
    }
}
