//! Plays as they are drawn on paper: who stands where, the ways they run, and where the ball goes.

use crate::kit::{BONE, DIM, LIT, Out, RED, see};
use margins::books;
use margins::cover::{DEEP, MAN};
use margins::design::{Design, Does};
use margins::eleven;
use margins::play::Play;
use margins::seven::{self, RUNNER, YARD};
use margins::traits::Job;
use russet_render::UiShape;

/// A way somebody runs, or where they are to stay: places as (across, upfield) from the ball (m).
#[derive(Clone, Default)]
pub struct Art {
    pub ways: Vec<(Vec<[f32; 2]>, bool)>,
    /// Who stands where: theirs or not, and whether it is the one the ball goes to.
    pub men: Vec<([f32; 2], bool, bool)>,
    /// Zones: their middle, how wide, and whether it is a deep one.
    pub zones: Vec<([f32; 2], f32, bool)>,
    /// Who goes from where to where before the snap, and from whom the ball goes to whom after it (whether through the air).
    pub moves: Vec<[[f32; 2]; 2]>,
    pub gives: Vec<([f32; 2], [f32; 2], bool)>,
}

/// What the play `k` of theirs looks like.
pub fn art(p: &Play, k: u32, flip: bool, defends: bool) -> Art {
    let mut q = *p;
    if defends { q.cover = k } else { q.call = books::nth(&q, k) }
    of(q, flip, defends)
}
fn of(mut q: Play, flip: bool, defends: bool) -> Art {
    (q.kick, q.tries) = (0, 0);
    // (In the middle of the field: the same picture wherever they are.)
    (q.line, q.first) = (-10.0 * YARD, 0.0);
    q.flip = (q.flip ^ flip as u32) & 1;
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
    if let Some(d) = eleven::called(&q).design.filter(|_| !defends) {
        return drawn(d, q.flip != 0);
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
                a.ways.push((vec![me, [me[0] * 0.55, -3.6]], !seven::RUSHERS.contains(&l.slot) && !eleven::ENDS.contains(&l.slot)));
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

/// The one that is called, as it is.
pub fn called(p: &Play) -> Art {
    of(*p, false, false)
}

/// A play that was drawn, as it was.
pub fn drawn(d: &Design, flip: bool) -> Art {
    let f = if flip { -1.0 } else { 1.0 };
    let at = |q: [f32; 2]| [f * q[1], q[0]];
    let mut a = Art::default();
    let runs = !d.steps.iter().any(|s| s.throws);
    let last = d.steps.last().map(|s| s.who as usize);
    for (k, m) in d.men.iter().enumerate() {
        let has = if runs { last == Some(k) } else { d.first == Some(k as u8) };
        let from = m.moves.unwrap_or(m.at);
        a.men.push((at(m.at), false, has));
        if m.moves.is_some() {
            a.moves.push([at(m.at), at(from)]);
        }
        // (Whoever clears the way goes a way too, but there is no pass for him.)
        if !m.way.is_empty() && (m.does == Does::Runs || d.steps.iter().any(|s| s.who as usize == k) || runs) {
            let mut way = vec![at(from)];
            way.extend(m.way.iter().map(|q| at(*q)));
            a.ways.push((way, has));
        }
    }
    let stands = |k: u8| d.men.get(k as usize).map(|m| at(m.moves.unwrap_or(m.at)));
    for w in d.steps.windows(2) {
        if let (Some(x), Some(y)) = (stands(w[0].who), stands(w[1].who)) {
            a.gives.push((x, y, w[0].tosses));
        }
    }
    a
}

/// How a kick is brought back, as whoever has it sees it: he runs up the picture.
pub fn back(k: u32) -> Art {
    use margins::bring::{BLOCK, LEFT, MIDDLE, REVERSE, RIGHT, SAFE};
    let mut a = Art::default();
    let mut dot = |x: f32, y: f32, has: bool| a.men.push(([x, y], false, has));
    dot(0.0, -7.0, true);
    let s = if k == LEFT { -1.0 } else { 1.0 };
    match k {
        LEFT | RIGHT => (0..5).for_each(|n| dot(s * (7.6 - 0.3 * n as f32), -2.0 + 3.6 * n as f32, false)),
        REVERSE => { (1..5).for_each(|n| dot(8.0, -2.0 + 3.6 * n as f32, false)); dot(8.0, -3.0, false) }
        BLOCK => (0..8).for_each(|n| dot(-7.0 + 2.0 * n as f32, 12.0, false)),
        _ => [[0.0, -3.4], [-2.4, -2.0], [2.4, -2.0], [-1.1, 0.0], [1.1, 0.0]].iter().for_each(|q| dot(q[0], q[1], false)),
    }
    let way: &[[f32; 2]] = match k {
        MIDDLE => &[[0.0, -7.0], [0.0, 3.0], [1.5, 15.0]],
        LEFT => &[[0.0, -7.0], [-9.5, -2.0], [-12.0, 2.0], [-12.0, 16.0]],
        RIGHT => &[[0.0, -7.0], [9.5, -2.0], [12.0, 2.0], [12.0, 16.0]],
        REVERSE => &[[0.0, -7.0], [-5.0, -4.6]],
        _ => &[],
    };
    if !way.is_empty() {
        a.ways.push((way.to_vec(), true));
    }
    match k {
        REVERSE => a.ways.push((vec![[8.0, -3.0], [-5.0, -6.6], [-8.0, -5.0], [3.0, 0.0], [12.0, 4.0], [12.0, 16.0]], false)),
        BLOCK => (0..8).for_each(|n| a.ways.push((vec![[-7.0 + 2.0 * n as f32, 12.0], [(-7.0 + 2.0 * n as f32) * 0.35, 17.0]], false))),
        SAFE => a.zones.push(([0.0, -7.0], 4.0, false)),
        _ => {}
    }
    a
}
/// Where a kick goes, as whoever kicks it sees it. (`u32::MAX`: a short one.)
pub fn away(k: u32) -> Art {
    use margins::bring::{SKY, SQUIB};
    let mut a = Art { men: (0..10).map(|n| ([-13.5 + 3.0 * n as f32, -4.0], false, false)).collect(), ..Default::default() };
    a.men.push(([0.0, -7.0], false, true));
    let way: &[[f32; 2]] = match k {
        u32::MAX => &[[0.0, -3.0], [6.0, 3.0]],
        SQUIB => &[[0.0, -3.0], [1.0, 6.0], [-1.0, 9.0], [1.5, 12.0]],
        SKY => &[[0.0, -3.0], [0.0, 11.0]],
        _ => &[[0.0, -3.0], [0.0, 18.0]],
    };
    a.ways.push((way.to_vec(), true));
    a
}

pub fn line(out: &mut Out, a: [f32; 2], b: [f32; 2], thick: f32, c: [u8; 4]) {
    out.push(UiShape::line(a, b, thick, c));
}

/// The same in short pieces.
pub fn dots(out: &mut Out, a: [f32; 2], b: [f32; 2], thick: f32, piece: f32, c: [u8; 4]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = ((d[0].hypot(d[1]) / piece.max(0.5)) as usize / 2 * 2 + 1).min(99);
    let at = |i: usize| [a[0] + d[0] * i as f32 / n as f32, a[1] + d[1] * i as f32 / n as f32];
    (0..n).step_by(2).for_each(|i| line(out, at(i), at(i + 1), thick, c));
}

/// All of it: into `[x, y, w, h]`, the ball at `c`, so large that a metre is `s`.
pub fn ways(out: &mut Out, a: &Art, [x, y, w, h]: [f32; 4], [cx, cy]: [f32; 2], s: f32, k: f32) {
    let to = |p: [f32; 2]| [cx + p[0] * s, cy - p[1] * s];
    for m in &a.moves {
        dots(out, to(m[0]), to(m[1]), 2.2 * k, 5.0 * k, see(DIM, 1.0));
    }
    for (p, q, _) in &a.gives {
        dots(out, to(*p), to(*q), 2.0 * k, 3.2 * k, see(BONE, 0.9));
    }
    for (at, r, deep) in &a.zones {
        let c = to(*at);
        let (hw, hh) = (r * s, if *deep { 2.6 } else { 2.0 } * s);
        out.push(UiShape::panel(c[0] - hw, c[1] - hh, 2.0 * hw, 2.0 * hh, hh, see(if *deep { BONE } else { DIM }, 0.30)));
    }
    let room = [x + 5.0 * k, y + 5.0 * k, x + w - 5.0 * k, y + h - 4.0 * k];
    for (way, first) in a.ways.iter().map(|w| (w, false)).filter(|w| !w.0.1).chain(a.ways.iter().map(|w| (w, true)).filter(|w| w.0.1)) {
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
    for (at, theirs, has) in &a.men {
        let c = to(*at);
        let r = 5.2 * k;
        if *theirs {
            // A cross.
            for e in [-1.0f32, 1.0] {
                line(out, [c[0] - r * 0.8, c[1] - e * r * 0.8], [c[0] + r * 0.8, c[1] + e * r * 0.8], 2.4 * k, see(LIT, 1.0));
            }
        } else {
            let fill = if *has { RED } else { LIT };
            let dim = if a.zones.is_empty() && !a.men.iter().any(|m| m.1) { 1.0 } else { 0.35 };
            out.push(UiShape::panel(c[0] - r, c[1] - r, 2.0 * r, 2.0 * r, r, see(fill, dim)));
        }
    }
}
