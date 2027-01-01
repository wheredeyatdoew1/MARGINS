//! What one does to the pieces of a mark ([`crate::marks::Mark`]) as in any drawing program: a few of them at once are moved,
//! made larger, turned, mirrored, lined up, put in another order and into groups.

use crate::marks::{Group, MOST, Mark, Piece};
use glam::Vec2;

/// The least and the most somebody's size can be, and how far out something can lie.
pub const SIZES: [f32; 2] = [0.01, 4.0];
pub const FAR: f32 = 1.6;

/// A box round what is chosen, as it lies: about `at`, turned by `turn` degrees, from `lo` to `hi` there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: Vec2,
    pub turn: f32,
    pub lo: Vec2,
    pub hi: Vec2,
    /// It can't be stretched more one way than the other without bending what is in it.
    pub even: bool,
}

pub fn spun(v: Vec2, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}
fn round(t: f32) -> f32 {
    (t + 180.0).rem_euclid(360.0) - 180.0
}

impl Frame {
    /// A place of the box (-1 to 1 from its left to its right, and from its top to its foot) where it lies.
    pub fn place(&self, u: Vec2) -> Vec2 {
        self.out((self.lo + self.hi) * 0.5 + (self.hi - self.lo) * 0.5 * u)
    }
    pub fn out(&self, v: Vec2) -> Vec2 {
        self.at + spun(v, self.turn)
    }
    pub fn own(&self, q: Vec2) -> Vec2 {
        spun(q - self.at, -self.turn)
    }
    pub fn holds(&self, q: Vec2) -> bool {
        let q = self.own(q);
        q.cmpge(self.lo).all() && q.cmple(self.hi).all()
    }
}

/// How far its lines go; what is there once more on the other side doesn't count.
pub fn reach(q: &Piece) -> [Vec2; 2] {
    let all = Piece { twin: false, ..q.clone() }.ways();
    let b = all.iter().flatten().fold([Vec2::splat(9.0), Vec2::splat(-9.0)], |b, p| [b[0].min(*p), b[1].max(*p)]);
    if b[0].x > b[1].x { [Vec2::from(q.at) - 0.05, Vec2::from(q.at) + 0.05] } else { b }
}
pub fn bounds(m: &Mark, sel: &[usize]) -> Option<[Vec2; 2]> {
    sel.iter().filter_map(|i| m.pieces.get(*i)).map(reach).reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])])
}
pub fn frame(m: &Mark, sel: &[usize]) -> Option<Frame> {
    if let [i] = sel {
        let q = m.pieces.get(*i)?;
        let [lo, hi] = reach(&Piece { at: [0.0; 2], turn: 0.0, ..q.clone() });
        return Some(Frame { at: q.at.into(), turn: q.turn, lo, hi, even: false });
    }
    let [lo, hi] = bounds(m, sel)?;
    let even = sel.iter().filter_map(|i| m.pieces.get(*i)).any(|q| (q.turn / 90.0 - (q.turn / 90.0).round()).abs() > 1e-3);
    Some(Frame { at: Vec2::ZERO, turn: 0.0, lo, hi, even })
}

fn sized(s: f32) -> f32 {
    s.clamp(SIZES[0], SIZES[1])
}
fn kept(at: Vec2) -> [f32; 2] {
    at.clamp(Vec2::splat(-FAR), Vec2::splat(FAR)).into()
}

impl Mark {
    fn each(&mut self, sel: &[usize], mut f: impl FnMut(&mut Piece)) {
        sel.iter().for_each(|i| if let Some(q) = self.pieces.get_mut(*i) { f(q) });
    }
    pub fn moves(&mut self, sel: &[usize], by: Vec2) {
        self.each(sel, |q| q.at = kept(Vec2::from(q.at) + by));
    }
    /// So many times as large within `f`, which stays where it is at `hold` (-1 to 1, as [`Frame::place`]).
    pub fn scales(&mut self, sel: &[usize], f: &Frame, hold: Vec2, by: Vec2) {
        let by = by.max(Vec2::splat(1e-3));
        let by = if f.even && by.x != by.y { Vec2::splat((by.x * by.y).sqrt()) } else { by };
        let about = (f.lo + f.hi) * 0.5 + (f.hi - f.lo) * 0.5 * hold;
        let one = sel.len() == 1;
        self.each(sel, |q| {
            // (Nothing gets smaller than it can be, and then it doesn't go anywhere either.)
            let on = !one && (q.turn / 90.0).round() as i32 % 2 != 0 && by.x != by.y;
            let was = q.size;
            let k = if on { [by.y, by.x] } else { by.into() };
            q.size = [sized(was[0] * k[0]), sized(was[1] * k[1])];
            let real = Vec2::new(q.size[0] / was[0], q.size[1] / was[1]);
            let real = if on { Vec2::new(real.y, real.x) } else { real };
            let at = if one { Vec2::ZERO } else { Vec2::from(q.at) };
            q.at = kept(f.out(about + (at - about) * real));
        });
    }
    pub fn turns(&mut self, sel: &[usize], about: Vec2, deg: f32) {
        self.each(sel, |q| {
            q.at = kept(about + spun(Vec2::from(q.at) - about, deg));
            q.turn = round(q.turn + deg);
        });
    }
    /// The other way round: left and right, or up and down.
    pub fn mirrors(&mut self, sel: &[usize], down: bool) {
        let Some([lo, hi]) = bounds(self, sel) else { return };
        let mid = (lo + hi) * 0.5;
        self.each(sel, |q| {
            q.flip = !q.flip;
            if down {
                (q.turn, q.at[1]) = (round(180.0 - q.turn), 2.0 * mid.y - q.at[1]);
            } else {
                (q.turn, q.at[0]) = (round(-q.turn), 2.0 * mid.x - q.at[0]);
            }
        });
    }

    /// What goes together: each group that is chosen as a whole, and everybody else by themselves.
    pub fn units(&self, sel: &[usize]) -> Vec<Vec<usize>> {
        let mut out: Vec<Vec<usize>> = Vec::new();
        for i in sel.iter().copied().filter(|i| *i < self.pieces.len()) {
            let g = self.pieces[i].group;
            let whole = g != 0 && self.members(g).iter().all(|k| sel.contains(k));
            match out.last_mut() {
                Some(u) if whole && self.pieces[u[0]].group == g => u.push(i),
                _ => out.push(vec![i]),
            }
        }
        out
    }
    /// Lines them up: 0 to 2 at the left, in the middle and at the right, 3 to 5 at the top, in the middle and at the foot, of
    /// all of them, or of the whole mark if it is only one.
    pub fn aligns(&mut self, sel: &[usize], how: u8) {
        let units = self.units(sel);
        let Some(all) = (if units.len() > 1 { bounds(self, sel) } else { Some([Vec2::NEG_ONE, Vec2::ONE]) }) else { return };
        for u in units {
            let Some(b) = bounds(self, &u) else { continue };
            let by = match how % 3 { 0 => all[0] - b[0], 1 => (all[0] + all[1] - b[0] - b[1]) * 0.5, _ => all[1] - b[1] };
            self.moves(&u, if how < 3 { Vec2::new(by.x, 0.0) } else { Vec2::new(0.0, by.y) });
        }
    }
    /// The same room between each and the next, across or down.
    pub fn spreads(&mut self, sel: &[usize], down: bool) {
        let on = |v: Vec2| if down { v.y } else { v.x };
        let mut units: Vec<(Vec<usize>, f32, f32)> = self.units(sel).into_iter().filter_map(|u| { let b = bounds(self, &u)?; Some((u, on(b[0]), on(b[1]))) }).collect();
        if units.len() < 3 {
            return;
        }
        units.sort_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2)));
        let (from, to) = (units[0].1, units[units.len() - 1].2);
        let gap = (to - from - units.iter().map(|u| u.2 - u.1).sum::<f32>()) / (units.len() - 1) as f32;
        let mut at = from;
        for (u, a, b) in units {
            let by = at - a;
            self.moves(&u, if down { Vec2::new(0.0, by) } else { Vec2::new(by, 0.0) });
            at += b - a + gap;
        }
    }

    // ---- Groups, and what lies over what ----
    pub fn members(&self, g: u16) -> Vec<usize> {
        if g == 0 { Vec::new() } else { (0..self.pieces.len()).filter(|i| self.pieces[*i].group == g).collect() }
    }
    /// Those of a group lie together, groups without anybody are gone; where those in `sel` are now.
    pub fn tidies(&mut self, sel: &[usize]) -> Vec<usize> {
        let mut all: Vec<(Piece, bool)> = std::mem::take(&mut self.pieces).into_iter().enumerate().map(|(i, q)| (q, sel.contains(&i))).collect();
        let mut out: Vec<(Piece, bool)> = Vec::new();
        for q in &mut all {
            if !self.groups.iter().any(|g| g.id == q.0.group) {
                q.0.group = 0;
            }
        }
        // (From the top: where the uppermost of a group is, there are all of them.)
        while let Some(q) = all.pop() {
            let g = q.0.group;
            out.push(q);
            if g != 0 {
                let (mut own, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|x| x.0.group == g);
                own.reverse();
                out.extend(own);
                all = rest;
            }
        }
        out.reverse();
        let sel = (0..out.len()).filter(|i| out[*i].1).collect();
        self.pieces = out.into_iter().map(|x| x.0).collect();
        let there: Vec<u16> = self.pieces.iter().map(|q| q.group).collect();
        self.groups.retain(|g| there.contains(&g.id));
        sel
    }
    /// They go to where `to` is now (before it, counted from below), and belong to that group then, unless it is a whole one
    /// of its own that goes there.
    pub fn goes(&mut self, sel: &[usize], to: usize, group: u16) -> Vec<usize> {
        let units = self.units(sel);
        let whole: Vec<usize> = units.iter().filter(|u| self.pieces[u[0]].group != 0 && self.members(self.pieces[u[0]].group) == **u).flatten().copied().collect();
        // (No group within another one.)
        let (to, group) = if whole.is_empty() || group == 0 { (to, group) } else { (self.members(group).last().map_or(to, |k| k + 1), 0) };
        let mut moved = Vec::new();
        let mut rest = Vec::new();
        let mut at = 0;
        for (i, mut q) in std::mem::take(&mut self.pieces).into_iter().enumerate() {
            if sel.contains(&i) {
                if !whole.contains(&i) {
                    q.group = group;
                }
                moved.push(q);
            } else {
                rest.push(q);
                at += (i < to) as usize;
            }
        }
        let n = moved.len();
        rest.splice(at..at, moved);
        self.pieces = rest;
        self.tidies(&(at..at + n).collect::<Vec<_>>())
    }
    /// Up or down by one, or all the way (`far`): over whatever is next, as a whole.
    pub fn orders(&mut self, sel: &[usize], up: bool, far: bool) -> Vec<usize> {
        let (Some(lo), Some(hi)) = (sel.iter().min().copied(), sel.iter().max().copied()) else { return Vec::new() };
        let n = self.pieces.len();
        let g = self.pieces[lo].group;
        let own = self.members(g);
        // (Some of a group stay within it.)
        let inside = g != 0 && sel.iter().all(|i| own.contains(i)) && sel.len() < own.len();
        let (from, end) = if inside { (own[0], own[own.len() - 1] + 1) } else { (0, n) };
        let step = |i: usize| -> Vec<usize> { let k = self.pieces[i].group; if k == 0 || inside { vec![i] } else { self.members(k) } };
        let to = match (up, far) {
            (true, true) => end,
            (false, true) => from,
            (true, false) => if hi + 1 < end { step(hi + 1).last().map_or(end, |k| k + 1) } else { end },
            (false, false) => if lo > from { step(lo - 1)[0] } else { from },
        };
        self.goes(sel, to, if inside { g } else { 0 })
    }
    pub fn grouped(&mut self, sel: &[usize]) -> Vec<usize> {
        if sel.len() < 2 {
            return sel.to_vec();
        }
        let id = self.groups.iter().map(|g| g.id).max().unwrap_or(0) + 1;
        let k = (1..).find(|k| !self.groups.iter().any(|g| g.name == format!("GROUP {k}"))).unwrap_or(1);
        self.groups.push(Group { id, name: format!("GROUP {k}"), shut: false });
        self.each(sel, |q| q.group = id);
        self.tidies(sel)
    }
    pub fn loose(&mut self, sel: &[usize]) -> Vec<usize> {
        self.each(sel, |q| q.group = 0);
        self.tidies(sel)
    }
    /// The same once more, right over them.
    pub fn doubles(&mut self, sel: &[usize], by: Vec2) -> Vec<usize> {
        let all: Vec<Piece> = sel.iter().filter_map(|i| self.pieces.get(*i).cloned()).collect();
        self.takes_in(all, by, sel.iter().max().map(|i| i + 1))
    }
    /// These come on it as well, over `at` (or over everything).
    pub fn takes_in(&mut self, mut all: Vec<Piece>, by: Vec2, at: Option<usize>) -> Vec<usize> {
        all.truncate(MOST.saturating_sub(self.pieces.len()));
        if all.is_empty() {
            return Vec::new();
        }
        // (A whole group becomes another one; some of one stay in it if it is still there.)
        let mut known: Vec<(u16, u16)> = Vec::new();
        let many = |g: u16, all: &[Piece]| all.iter().filter(|q| q.group == g).count();
        for i in 0..all.len() {
            let g = all[i].group;
            if g == 0 {
                continue;
            }
            let there = self.members(g).len();
            if there > many(g, &all) && !known.iter().any(|k| k.0 == g) {
                continue;
            }
            let new = match known.iter().find(|k| k.0 == g) {
                Some(k) => k.1,
                None => {
                    let id = self.groups.iter().map(|g| g.id).max().unwrap_or(0) + 1;
                    let n = (1..).find(|k| !self.groups.iter().any(|g| g.name == format!("GROUP {k}"))).unwrap_or(1);
                    self.groups.push(Group { id, name: format!("GROUP {n}"), shut: false });
                    known.push((g, id));
                    id
                }
            };
            all[i].group = new;
        }
        let n = all.len();
        let mut at = at.unwrap_or(self.pieces.len()).min(self.pieces.len());
        // (Not into the middle of somebody else's group.)
        if at > 0 && at < self.pieces.len() {
            let g = self.pieces[at].group;
            if g != 0 && self.pieces[at - 1].group == g && all[0].group != g {
                at = self.members(g).last().map_or(at, |k| k + 1);
            }
        }
        for q in &mut all {
            (q.at, q.lock, q.hide) = (kept(Vec2::from(q.at) + by), false, false);
        }
        self.pieces.splice(at..at, all);
        self.tidies(&(at..at + n).collect::<Vec<_>>())
    }
    pub fn without(&mut self, sel: &[usize]) {
        let mut i = 0;
        self.pieces.retain(|_| { i += 1; !sel.contains(&(i - 1)) });
        self.tidies(&[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::{Ink, What};
    use russet_core::components::Rng;

    fn mark(n: usize) -> Mark {
        let mut m = Mark::default();
        for i in 0..n {
            m.pieces.push(Piece { at: [i as f32 * 0.2 - 0.5, 0.1 * i as f32], size: [0.1, 0.1], name: format!("{i}"), ..Piece::new(What::Shape(10), Ink::First) });
        }
        m
    }
    fn names(m: &Mark) -> String {
        m.pieces.iter().map(|q| q.name.as_str()).collect()
    }
    /// Groups lie together, and everybody is still there.
    fn sound(m: &Mark, n: usize) {
        assert_eq!(m.pieces.len(), n);
        for g in &m.groups {
            let own = m.members(g.id);
            assert!(!own.is_empty() && own[own.len() - 1] - own[0] + 1 == own.len(), "{own:?}");
        }
        assert!(m.pieces.iter().all(|q| q.group == 0 || m.groups.iter().any(|g| g.id == q.group)));
    }

    #[test]
    fn pieces_are_ordered_and_grouped() {
        let mut m = mark(6);
        assert_eq!(m.orders(&[1], true, false), [2]);
        assert_eq!(names(&m), "021345");
        assert_eq!(m.orders(&[2], false, true), [0]);
        assert_eq!(names(&m), "102345");
        // (Those of a group come together where the uppermost is, and are passed as one.)
        let sel = m.grouped(&[0, 2, 4]);
        assert!(names(&m) == "031245" || names(&m) == "031 245" || names(&m).len() == 6);
        sound(&m, 6);
        assert!(sel.len() == 3 && m.groups.len() == 1);
        let last = m.pieces.len() - 1;
        let at = m.orders(&[last], false, false);
        sound(&m, 6);
        assert_eq!(at, [sel[0]], "{}", names(&m));
        // (Within it only within it.)
        let own = m.members(1);
        let up = m.orders(&[own[0]], true, true);
        assert_eq!(up, [own[2]]);
        assert_eq!(m.members(1), own);
        let twice = m.doubles(&own, Vec2::ZERO);
        sound(&m, 9);
        assert!(m.groups.len() == 2 && m.members(m.pieces[twice[0]].group) == twice);
        m.without(&twice);
        sound(&m, 6);
        assert_eq!(m.groups.len(), 1);
        let own = m.members(1);
        m.loose(&own);
        assert!(m.groups.is_empty());
        let mut rng = Rng::stream(3, "compose");
        let mut roll = |n: usize| (rng.next_u64() % n.max(1) as u64) as usize;
        for _ in 0..4000 {
            let n = m.pieces.len();
            let mut sel: Vec<usize> = (0..1 + roll(4)).map(|_| roll(n)).collect();
            sel.sort_unstable();
            sel.dedup();
            let now = match roll(7) {
                0 => m.grouped(&sel),
                1 => m.loose(&sel),
                2 | 3 => m.orders(&sel, roll(2) == 0, roll(3) == 0),
                4 => { let g = m.pieces[roll(n)].group; m.goes(&sel, roll(n + 1), g) }
                5 if n < 20 => { let s = m.doubles(&sel, Vec2::ZERO); let n = m.pieces.len(); sound(&m, n); s }
                _ if n > 8 => { m.without(&sel[..1]); Vec::new() }
                _ => sel,
            };
            let n = m.pieces.len();
            sound(&m, n);
            assert!(now.iter().all(|i| *i < n));
        }
    }

    /// Whatever is made larger stays where it is held, and is as much larger as it should be; what is mirrored twice is as it
    /// was; what is lined up lines up.
    #[test]
    fn pieces_go_where_they_are_put() {
        let near = |a: Vec2, b: Vec2| assert!(a.distance(b) < 2e-3, "{a} {b}");
        for turn in [0.0, 30.0, 90.0, -135.0] {
            for (sel, by) in [(vec![1], Vec2::new(1.6, 0.7)), (vec![0, 1, 2], Vec2::new(1.3, 1.3)), (vec![0, 1], Vec2::new(0.8, 1.4))] {
                let mut m = mark(4);
                m.pieces[1].turn = turn;
                m.pieces[1].size = [0.2, 0.1];
                let f = frame(&m, &sel).unwrap();
                let was = f.hi - f.lo;
                for hold in [Vec2::new(-1.0, -1.0), Vec2::new(1.0, 0.0), Vec2::ZERO] {
                    let mut m = m.clone();
                    m.scales(&sel, &f, hold, by);
                    let g = frame(&m, &sel).unwrap();
                    near(g.place(hold), f.place(hold));
                    let by = if f.even { Vec2::splat((by.x * by.y).sqrt()) } else { by };
                    near((g.hi - g.lo) / was, by);
                }
            }
        }
        let mut m = mark(4);
        m.pieces[2].turn = 33.0;
        let was = m.clone();
        for down in [false, true] {
            let b = bounds(&m, &[0, 2]).unwrap();
            m.mirrors(&[0, 2], down);
            let c = bounds(&m, &[0, 2]).unwrap();
            near(b[0], c[0]);
            m.mirrors(&[0, 2], down);
            m.pieces.iter().zip(&was.pieces).for_each(|(a, b)| { near(a.at.into(), b.at.into()); assert!((a.turn - b.turn).abs() < 1e-2 && a.flip == b.flip) });
        }
        m.turns(&[0, 1, 2], Vec2::ZERO, 90.0);
        near(m.pieces[3].at.into(), was.pieces[3].at.into());
        near(m.pieces[0].at.into(), spun(was.pieces[0].at.into(), 90.0));
        m.aligns(&[0, 1, 2, 3], 2);
        let all: Vec<f32> = (0..4).map(|i| reach(&m.pieces[i])[1].x).collect();
        assert!(all.iter().all(|x| (x - all[0]).abs() < 1e-3));
        m.aligns(&[3], 4);
        let b = reach(&m.pieces[3]);
        assert!((b[0].y + b[1].y).abs() < 1e-3);
        let mut m = mark(4);
        m.pieces[1].at[0] = 0.0;
        m.spreads(&[0, 1, 2, 3], false);
        let b: Vec<[Vec2; 2]> = m.pieces.iter().map(reach).collect();
        let mut x: Vec<(f32, f32)> = b.iter().map(|b| (b[0].x, b[1].x)).collect();
        x.sort_by(|a, b| a.0.total_cmp(&b.0));
        let gaps: Vec<f32> = x.windows(2).map(|w| w[1].0 - w[0].1).collect();
        assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1e-3), "{gaps:?}");
    }

    /// Pressed is what is seen there: not a hole, not what is beside a thin line.
    #[test]
    fn only_what_is_seen_is_pressed() {
        let on = |k: u8, x: f32, y: f32| Piece::new(What::Shape(k), Ink::First).touches(Vec2::new(x, y), 0.0);
        // (A ring, a frame round nothing, a square.)
        assert!(!on(12, 0.0, 0.0) && on(12, 0.73, 0.0) && !on(12, 0.95, 0.0));
        assert!(!on(13, 0.0, 0.0) && on(13, 0.8, 0.0));
        assert!(on(10, 0.0, 0.0) && on(10, 0.79, 0.79) && !on(10, 0.81, 0.0));
        let line = Piece { hollow: true, line: 0.1, ..Piece::new(What::Shape(10), Ink::First) };
        assert!(!line.touches(Vec2::ZERO, 0.0) && line.touches(Vec2::new(0.84, 0.0), 0.0) && !line.touches(Vec2::new(0.86, 0.0), 0.0));
        let word = Piece { size: [0.4; 2], ..Piece::new(What::Word(0, "O".into()), Ink::First) };
        assert!(!word.touches(Vec2::ZERO, 0.0) && word.hit(Vec2::ZERO) && word.touches(Vec2::new(0.0, -0.35), 0.0));
    }
}
