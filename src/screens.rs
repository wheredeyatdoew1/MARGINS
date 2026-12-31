//! What the stadium's screens and its strip of light show ([`crate::bowl`]): three cameras of their own on the game as it
//! is just now, with the score under it, and the score all the way round.

use crate::kit::{BONE, C, Face, INK, LIT, Out, center, fit, logo, logo_to_left, mid, on, rect, right, see, wide};
use crate::lens::{FAR, Lens, ball, side};
use crate::ui::{club_of, down};
use glam::Vec3;
use margins::play::{MATCH, OVER, Play};
use margins::seven;
use russet_ecs::World;
use russet_render::{Board, View};

#[derive(Default)]
pub struct Screens {
    near: Lens,
    clock: f32,
}

impl Screens {
    /// They start anew: another match.
    pub fn cut(&mut self) {
        self.near.cut();
    }

    /// Who sees what: from the grass, close to whoever has the ball; from high behind the attack; from a drone over the middle.
    fn views(&mut self, w: &World, p: &Play, dt: f32) -> [Option<View>; 3] {
        let live = p.phase != OVER || p.clock < 0.7;
        let Some(b) = ball(w) else { return [None; 3] };
        let near = self.near.sideline(w, p.human, live, dt);
        let near = near.map(|v| View { fov_y_deg: (v.fov_y_deg * 0.72).max(11.0), near: 0.3, ..v });
        let x = b.x.clamp(-46.0, 46.0);
        let high = View { eye: Vec3::new((x - 25.0).max(-60.0), 12.5, b.z * 0.3), target: Vec3::new(x + 4.0, 0.6, b.z * 0.6), fov_y_deg: 40.0, near: 0.5, far: FAR };
        self.clock += dt;
        let a = self.clock * 0.07;
        let round = View { eye: Vec3::new(x + 22.0 * a.cos(), 8.0, -side(w) * (6.0 + 12.0 * a.sin().abs())), target: Vec3::new(x, 1.0, b.z), fov_y_deg: 36.0, near: 0.4, far: FAR };
        [near, Some(high), Some(round)]
    }

    pub fn show(&mut self, w: &World, dt: f32) -> Vec<Board> {
        let Some(p) = w.query_ref::<&Play>().next().copied() else { return Vec::new() };
        if w.query_ref::<&crate::bowl::Bowl>().next().is_none() {
            return Vec::new();
        }
        let views = if crate::settings::on(crate::settings::Is::Cameras) { self.views(w, &p, dt) } else { [None; 3] };
        let mut out: Vec<Board> = views.into_iter().zip(crate::bowl::BOARDS).enumerate().map(|(k, (view, size))| {
            let mut s = Vec::new();
            caption(&mut s, &p, k, size.map(|x| x as f32));
            Board { size, view, shapes: s }
        }).collect();
        let size = crate::bowl::BOARDS[3];
        let mut s = Vec::new();
        strip(&mut s, &p, size.map(|x| x as f32));
        out.push(Board { size, view: None, shapes: s });
        out
    }
}

/// The two clubs with their points along the lower edge of a screen.
fn caption(out: &mut Out, p: &Play, k: usize, [w, h]: [f32; 2]) {
    // (All of it by how high the screen is: as many pixels as there are.)
    let u = h / 432.0;
    let high = 74.0 * u;
    let y = h - high;
    if p.drill != MATCH {
        rect(out, 0.0, y, w, high, see(INK, 0.92));
        center(out, Face::Wide.at(22.0 * u), "PRACTICE", w * 0.5, y + high * 0.5, see(BONE, 1.0));
        return;
    }
    let mid_ = 150.0 * u;
    let half = (w - mid_) * 0.5;
    for i in 0..2 {
        let (short, c) = club_of(p, i as u32);
        let x = if i == 0 { 0.0 } else { half + mid_ };
        rect(out, x, y, half, high, see(c, 1.0));
        let ink = see(on(c), 1.0);
        let (t, n) = (Face::Wide.at(28.0 * u), Face::Big.at(50.0 * u));
        let score = p.score[i].to_string();
        // (The sign stands out over the bar: it is what one looks for.)
        let (sign, size) = (y + high * 0.36, 104.0 * u);
        if i == 0 {
            logo(out, p.clubs[0] as u8, x + 62.0 * u, sign, size, 1.0);
            mid(out, t, short, x + 122.0 * u, y + high * 0.5, ink);
            right(out, n, &score, x + half - 18.0 * u, y + high * 0.5, ink);
        } else {
            logo_to_left(out, p.clubs[1] as u8, w - 62.0 * u, sign, size, 1.0);
            right(out, t, short, w - 122.0 * u, y + high * 0.5, ink);
            mid(out, n, &score, x + 18.0 * u, y + high * 0.5, ink);
        }
    }
    rect(out, half, y, mid_, high, see(INK, 1.0));
    let left = p.left.ceil() as u32;
    center(out, Face::Bold.at(26.0 * u), &format!("{}:{:02}", left / 60, left % 60), w * 0.5, y + 28.0 * u, see(BONE, 1.0));
    center(out, Face::Mono.at(14.0 * u), &format!("QTR {}", p.quarter), w * 0.5, y + 56.0 * u, see(LIT, 1.0));
    // (Whose eye it is.)
    let name = ["SIDELINE", "END ZONE", "OVERHEAD"][k.min(2)];
    let t = Face::Mono.at(15.0 * u);
    rect(out, 18.0 * u, 18.0 * u, wide(t, name) + 44.0 * u, 32.0 * u, see(INK, 0.85));
    rect(out, 28.0 * u, 29.0 * u, 10.0 * u, 10.0 * u, see([255, 60, 48], 1.0));
    mid(out, t, name, 48.0 * u, 34.0 * u, see(BONE, 1.0));
    if let Some((word, c)) = shout(p) {
        rect(out, 0.0, h * 0.26, w, h * 0.38, see(c, 0.94));
        let sign = if c == INK { 0.0 } else { h * 0.46 };
        if sign > 0.0 {
            logo(out, p.clubs[p.club.min(1) as usize] as u8, sign * 0.60, h * 0.45, sign, 1.0);
        }
        center(out, fit(Face::Big.at(104.0 * u), word, w - 60.0 * u - sign * 1.1), word, w * 0.5 + sign * 0.55, h * 0.45, see(on(c), 1.0));
    }
}

/// What everybody should know right now.
fn shout(p: &Play) -> Option<(&'static str, C)> {
    let c = club_of(p, p.club).1;
    (p.phase == OVER && p.clock > 0.6).then_some(())?;
    match p.result {
        seven::TOUCHDOWN if p.tries != 0 => Some(("TWO POINTS", c)),
        seven::TOUCHDOWN | seven::RETURNED => Some(("TOUCHDOWN", c)),
        margins::play::INTERCEPTED => Some(("INTERCEPTED", INK)),
        _ => None,
    }
}

/// The strip: the score, how far there is to go, the clubs' names, and again.
fn strip(out: &mut Out, p: &Play, [w, h]: [f32; 2]) {
    rect(out, 0.0, 0.0, w, h, see(INK, 1.0));
    // (All of it by how high it is: as many pixels as there are.)
    let u = h / 40.0;
    let cy = h * 0.5;
    if p.drill != MATCH {
        (0..6).for_each(|k| center(out, Face::Wide.at(20.0 * u), "MARGINS", w * (k as f32 + 0.5) / 6.0, cy, see(LIT, 1.0)));
        return;
    }
    const TIMES: usize = 2;
    let part = w / TIMES as f32;
    for t in 0..TIMES {
        let x = t as f32 * part;
        if let Some((word, c)) = shout(p) {
            rect(out, x, 0.0, part, h, see(c, 1.0));
            (0..3).for_each(|k| center(out, Face::Wide.at(26.0 * u), word, x + part * (k as f32 + 0.5) / 3.0, cy, see(on(c), 1.0)));
            continue;
        }
        let tile = 330.0 * u;
        for i in 0..2 {
            let (short, c) = club_of(p, i as u32);
            let x = x + i as f32 * tile;
            rect(out, x, 0.0, tile - 6.0 * u, h, see(c, 1.0));
            let ink = see(on(c), 1.0);
            logo(out, p.clubs[i] as u8, x + 32.0 * u, cy, 39.0 * u, 1.0);
            mid(out, Face::Wide.at(22.0 * u), short, x + 64.0 * u, cy, ink);
            right(out, Face::Big.at(32.0 * u), &p.score[i].to_string(), x + tile - 26.0 * u, cy, ink);
        }
        let left = p.left.ceil() as u32;
        let own = Face::Bold.at(24.0 * u);
        let at = x + 2.0 * tile + 24.0 * u;
        let long = mid(out, own, &format!("Q{}  {}:{:02}", p.quarter, left / 60, left % 60), at, cy, see(BONE, 1.0));
        let to = down(p);
        rect(out, at + long + 28.0 * u, 4.0 * u, wide(own, &to) + 36.0 * u, h - 8.0 * u, see(LIT, 1.0));
        mid(out, own, &to, at + long + 46.0 * u, cy, see(INK, 1.0));
    }
}
