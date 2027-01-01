//! Two clubs against each other: black in the middle, each in its colour at its own edge, its sign, its best player before
//! it and their unit behind them. What is drawn is the same before a quick match ([`crate::menu`], [`crate::duel`]) and
//! before one of a league ([`crate::office`]).

use crate::kit::{BONE, C, DIM, Face, INK, LINE, LIT, Out, center, comes, decode, fine, fit, frame, mid, on, rect, right, see, wide, write};
use crate::stand::{self, Bot, Man};
use glam::{Mat4, Quat, Vec3};
use margins::forge::{Pose, SQUADS, Spec};
use margins::traits;
use margins::league::SHEET;
use margins::league::people::{Person, Pos};
use margins::play::Play;
use margins::wear::Size;
use margins::{decor, seven, unit::Bent};
use russet_render::inset::{Inset, Piece};
use russet_render::{UiShape, View};

/// Whoever stands for a club, and what is said of them: a trait, what it is as a rule, and how far they fall off it.
#[derive(Clone, Debug, Default)]
pub struct Hero {
    pub name: String,
    pub place: String,
    pub number: u32,
    pub worth: u32,
    /// What they are best at, and what can be relied on the most.
    pub best: (usize, f32, f32),
    pub sure: (usize, f32, f32),
}

impl Hero {
    /// Out of what counts where they play (a trait and its weight), and what they have of each: as a rule, and the gap.
    pub fn new(name: String, place: String, number: u32, worth: u32, counts: &[(usize, f32)], has: impl Fn(usize) -> (f32, f32)) -> Hero {
        let all: Vec<(usize, f32, f32)> = counts.iter().filter(|c| c.1 >= 1.0).map(|c| { let (v, g) = has(c.0); (c.0, v, g) }).collect();
        let best = all.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default();
        let sure = all.iter().copied().filter(|x| x.0 != best.0).min_by(|a, b| a.2.total_cmp(&b.2)).unwrap_or(best);
        Hero { name, place, number, worth, best, sure }
    }

    /// Somebody of a league, as they are seen by whoever looks (off by up to `blur`).
    pub fn of(q: &Person, blur: f32) -> Hero {
        Hero::new(q.brief(), q.pos.name().into(), q.number, q.seen_overall(blur).round() as u32, q.pos.weights(), |k| (q.seen(k, blur), q.seen_gap(k, blur)))
    }

    /// The best one of a club in a match that begins with this seed, and what their unit is made of. `k`: which side.
    pub fn drawn(club: usize, k: usize, scene: u64, eleven: bool) -> (Hero, Spec) {
        let squad = &SQUADS[club % SQUADS.len()];
        // (The first seven are from the heaviest to the lightest: `play::robot`.)
        let mut order: Vec<usize> = (0..squad.len()).collect();
        let n = order.len().min(7);
        let heavy: Vec<f32> = squad[..n].iter().map(|m| margins::forge::weighs(m.1)).collect();
        order[..n].sort_by(|a, b| heavy[*b].total_cmp(&heavy[*a]));
        let p = Play { seed: seven::lots(scene), clubs: [club as u32; 2], ..Default::default() };
        // (How many there are to change says who plays what: `wear::Size`.)
        let size = Size::of(eleven, SQUADS.iter().map(|q| q.len()).min().unwrap_or(0));
        let all = size.places().filter_map(|i| {
            let i = size.place(i);
            let pos = if size.full { SHEET[i] } else { [Pos::Guard, Pos::Guard, Pos::Runner, Pos::Passer, Pos::Receiver, Pos::Receiver, Pos::Receiver, Pos::Center, Pos::Tackle, Pos::Tackle, Pos::Tight][i % 11] };
            if matches!(pos, Pos::Kicker | Pos::Punter) {
                return None;
            }
            let (_, top, gap) = seven::drawn(&p, None, k as u32, i, size.full);
            let has = |t: usize| (top[t] - 0.42 * gap[t], gap[t]);
            let w = pos.weights();
            let worth = w.iter().map(|(t, x)| has(*t).0 * x).sum::<f32>() / w.iter().map(|x| x.1).sum::<f32>();
            let (number, spec) = squad[*order.get(i)?];
            Some((worth, Hero::new(String::new(), pos.name().into(), number, worth.round() as u32, w, has), spec))
        });
        all.max_by(|a, b| a.0.total_cmp(&b.0)).map_or_else(|| (Hero::default(), squad[0].1), |x| (x.1, x.2))
    }
}

/// How high the picture is where they stand (m), and how high its middle.
const HIGH: f32 = 1.86;
const MID: f32 = 1.20;
const FAR: f32 = 9.0;
/// Where the pilot and the unit stand: before the wall, and from the middle of their half outwards (m).
const PILOT: [f32; 2] = [1.10, 0.20];
const UNIT: [f32; 2] = [-0.55, -0.16];

fn ease(u: f32) -> f32 {
    let u = 1.0 - u.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// Which side it is, left first; how long it has been there, and how long the screen: they come in from outside.
#[derive(Clone, Copy)]
pub struct Side {
    pub k: usize,
    pub since: f32,
    /// How long those who stand there have been on their way out (0: they stay).
    pub out: f32,
    pub clock: f32,
}

/// How long it takes to leave (s).
pub const LEAVES: f32 = 0.16;

/// Those who stand on one side: its half of the picture, and where on it (pixels) the pilot's chest is.
pub fn half(s: Side, size: [f32; 2], color: C, wall: Option<u32>, bot: Option<(u32, &Bot, &Pose)>, man: Option<(u32, &Man)>) -> (Inset, Option<[f32; 2]>) {
    // (Left on the screen is +z.)
    let to = if s.k == 0 { 1.0 } else { -1.0 };
    let t = s.clock + s.k as f32 * 1.7;
    let (a, b) = ((s.clock * 0.45).sin(), (s.clock * 0.31).cos());
    let aspect = size[0] / size[1].max(1.0);
    // (However narrow it is, as much of them is there.)
    let high = HIGH.max(1.30 / aspect);
    let fov = 2.0 * (high * 0.5 / (FAR - PILOT[0])).atan();
    let eye = Vec3::new(FAR, MID + 0.03 * b, 0.10 * a);
    let view = View { eye, target: Vec3::new(0.0, MID + 0.012 * b, 0.03 * a), fov_y_deg: fov.to_degrees(), near: 1.0, far: 40.0 };
    let mut pieces = Vec::new();
    if let Some(model) = wall {
        // (Its outer edge is the picture's; it is behind them, so that it moves less than they do.)
        let x = -2.2;
        let (up, across) = { let h = (fov * 0.5).tan() * (FAR - x); (h, h * aspect) };
        let size = (2.0 * up + 0.10) / decor::FADE[1];
        let z = to * (across + 0.05 - decor::FADE[0] * 0.5 * size.max(1.0)) + to * 0.5 * (1.0 - ease(s.since / 0.7));
        pieces.push(Piece { model, part: [0, u32::MAX], at: Vec3::new(x, MID, z), ..Default::default() });
    }
    let m = Mat4::perspective_rh(fov, aspect, view.near, view.far) * Mat4::look_at_rh(view.eye, view.target, Vec3::Y);
    let on = |p: Vec3| { let c = m * p.extend(1.0); [(0.5 + 0.5 * c.x / c.w) * size[0], (0.5 - 0.5 * c.y / c.w) * size[1]] };
    let mut spot = None;
    // (The unit first, then its pilot.)
    let from = |late: f32| to * (1.9 * (1.0 - ease((s.since - late) / 0.5)) + 2.6 * (s.out / LEAVES).powi(2));
    if let Some((model, b, pose)) = bot {
        let at = Vec3::new(UNIT[0], 0.0, to * UNIT[1] + from(0.06));
        let places = b.unit.places(&Bent::posed(&b.kit, pose, t), at, Quat::from_rotation_y(to * 0.22));
        pieces.extend(b.unit.pieces(model, &places));
    }
    if let Some((model, p)) = man {
        let at = Vec3::new(PILOT[0], 0.0, to * PILOT[1] + from(0.20));
        spot = Some(on(at + Vec3::new(0.1, 0.99, 0.0)));
        pieces.extend(p.pieces(model, at, to * 0.16, 0, t));
    }
    let mut i = stand::lit(size, view, INK, pieces);
    // From the middle, a little; from behind, out of its colour, a lot.
    i.key = Vec3::new(0.74, 0.52, -0.52 * to);
    i.rim = Vec3::new(-0.34, 0.30, 0.89 * to);
    if let Some(r) = &mut i.real {
        let most = color.iter().copied().max().unwrap_or(1).max(1) as f32;
        let c = color.map(|c| (0.12 + 0.88 * c as f32 / most).powf(1.8));
        (r.mid, r.reach) = (Vec3::new(0.3, 1.0, 0.0), 1.9);
        r.key = [1.30, 1.24, 1.16];
        // (Brighter than the colour it stands before, so that it can be told from it.)
        r.rim = c.map(|c| 3.2 + c * 13.0);
        r.sky = std::array::from_fn(|k| 0.16 + 0.16 * c[k]);
        r.ground = c.map(|c| 0.10 * c);
    }
    (i, spot)
}

/// Over them: below it gets dark, so that they stand in nothing. (`w`, `h`: the picture.)
pub fn floor(out: &mut Out, w: f32, h: f32) {
    // (Three over each other: one alone would be nearly all light until just before its end.)
    for (soft, y) in [(0.30, 0.99), (0.24, 0.985), (0.14, 0.98)] {
        out.push(UiShape { soft: soft * h, ..UiShape::panel(-w, y * h, 3.0 * w, h, 0.0, see(INK, 1.0)) });
    }
}

/// The club's name, large, in its upper corner: what is over it, and what is said below.
#[allow(clippy::too_many_arguments)]
pub fn title(out: &mut Out, k: usize, w: f32, u: f32, name: &str, over: &str, under: &str, since: f32) -> f32 {
    let edge = 44.0 * u;
    let t = fit(Face::Big.at(136.0 * u), name, w * 0.5 - 250.0 * u);
    let long = wide(t, name);
    let x = |own: f32| if k == 0 { edge } else { w - edge - own };
    let small = Face::Mono.at(15.0 * u);
    let over = decode(over, since - 0.05);
    mid(out, small, &over, x(wide(small, &over)), 48.0 * u, see(BONE, 0.9));
    let from = out.len();
    let y = 74.0 * u;
    write(out, t, name, x(long), y, see(LIT, 1.0));
    comes(out, from, [x(long), y - 6.0 * u, long, t.high + 12.0 * u], since - 0.05, 9.0, u, BONE);
    let foot = y + t.high + 34.0 * u;
    if !under.is_empty() {
        let s = Face::Bold.at(15.0 * u);
        // (On a strip of its own: the sign is behind it.)
        let (px, long) = (x(wide(s, under)), wide(s, under));
        let show = ((since - 0.10) / 0.2).clamp(0.0, 1.0);
        rect(out, px - 14.0 * u, foot - 17.0 * u, long + 28.0 * u, 34.0 * u, see(INK, 0.72 * show));
        mid(out, s, &decode(under, since - 0.15), px, foot, see(LIT, 1.0));
    }
    foot
}

/// How long one of the two things about them is shown (s).
const TURNS: f32 = 4.2;

/// The mark on whoever it is about, the line from there, and the plate that goes to: who it is, and what they do best or
/// most surely, by turns. `at`: its upper corner towards the outside.
#[allow(clippy::too_many_arguments)]
pub fn tag(out: &mut Out, s: Side, hero: &Hero, color: C, spot: Option<[f32; 2]>, at: [f32; 2], u: f32) {
    let since = s.since - 0.75;
    if since < 0.0 || s.out > 0.0 || hero.name.is_empty() && hero.place.is_empty() {
        return;
    }
    let (w, strip, h) = (372.0 * u, 46.0 * u, 118.0 * u);
    let (x, y) = (if s.k == 0 { at[0] } else { at[0] - w }.round(), at[1].round());
    // The line: straight out from there, and down into the plate.
    let grow = ease(since / 0.35);
    let line = |a: [f32; 2], b: [f32; 2], t: f32, c, out: &mut Out| out.push(UiShape { round: 0.0, ..UiShape::line(a, b, t, c) });
    if let Some(p) = spot {
        let end = [(if s.k == 0 { x + w * 0.30 } else { x + w * 0.70 }).round(), y];
        let hook = [end[0], y - 70.0 * u];
        let tip = [p[0] + (hook[0] - p[0]) * grow, p[1] + (hook[1] - p[1]) * grow];
        line(p, tip, 5.0 * u, see(INK, 0.45), out);
        line(p, tip, 2.0 * u, see(LIT, 1.0), out);
        if grow > 0.99 {
            line(hook, end, 5.0 * u, see(INK, 0.45), out);
            line(hook, end, 2.0 * u, see(LIT, 1.0), out);
        }
        // (It closes in on them.)
        let d = (12.0 + 40.0 * (1.0 - grow)) * u;
        if grow > 0.99 {
            rect(out, p[0] - d * 0.5, p[1] - d * 0.5, d, d, see(INK, 1.0));
        }
        frame(out, p[0] - d * 0.5, p[1] - d * 0.5, d, d, 2.0 * u, see(LIT, 1.0));
    }
    let from = out.len();
    rect(out, x, y, w, strip, see(color, 1.0));
    let ink = on(color);
    let pad = 16.0 * u;
    let big = Face::Big.at(26.0 * u);
    let n = right(out, big, &format!("#{}", hero.number), x + w - pad, y + strip * 0.5, see(ink, 1.0));
    let name = if hero.name.is_empty() { &hero.place } else { &hero.name };
    mid(out, fit(Face::Wide.at(17.0 * u), name, w - n - 3.0 * pad), name, x + pad, y + strip * 0.5, see(ink, 1.0));
    let top = y + strip;
    rect(out, x, top, w, h, see(INK, 0.94));
    frame(out, x, top, w, h, fine(u), see(LINE, 1.0));
    let turn = (since / TURNS) as u32;
    let own = since - turn as f32 * TURNS;
    let (what, (k, v, gap)) = if turn.is_multiple_of(2) { ("BEST TRAIT", hero.best) } else { ("MOST CONSISTENT", hero.sure) };
    let small = Face::Mono.at(12.0 * u);
    mid(out, small, &decode(what, own), x + pad, top + 24.0 * u, see(DIM, 1.0));
    let of = if hero.name.is_empty() { format!("OVERALL {}", hero.worth) } else { format!("{} / {}", hero.place, hero.worth) };
    right(out, fit(small, &of, w - 3.0 * pad - crate::kit::wide(small, what)), &of, x + w - pad, top + 24.0 * u, see(DIM, 1.0));
    let t = Face::Big.at(44.0 * u);
    // (The number runs up to what it is.)
    let up = v * ease((own - 0.10) / 0.55);
    let n = right(out, t, &format!("{up:.0}"), x + w - pad, top + 60.0 * u, see(LIT, 1.0));
    let word = traits::NAMES[k % traits::COUNT];
    mid(out, fit(Face::Bold.at(20.0 * u), word, w - n - 3.0 * pad), &decode(word, own), x + pad, top + 60.0 * u, see(BONE, 1.0));
    // The range: from their worst day to their best one.
    let (many, rx, rw, ry) = (40, x + pad, w - 2.0 * pad, top + h - 12.0 * u);
    let (lo, hi) = ((v - 0.58 * gap) / 99.0, (v + 0.42 * gap) / 99.0);
    for i in 0..many {
        let q = (i as f32 + 0.5) / many as f32;
        if q > ease((own - 0.05) / 0.6) {
            break;
        }
        let there = (lo..=hi).contains(&q);
        let high = if there { 16.0 } else { 6.0 } * u;
        rect(out, rx + i as f32 / many as f32 * rw, ry - high, 3.0 * u, high, if there { see(LIT, 1.0) } else { see(BONE, if q < lo { 0.55 } else { 0.22 }) });
    }
    comes(out, from, [x, y, w, strip + h], since - 0.20, 9.0, u, LIT);
}

/// The middle: a line down it, as far as `foot`, that stops for the two letters at `y`.
pub fn between(out: &mut Out, w: f32, foot: f32, y: f32, u: f32, since: f32) {
    let x = (w * 0.5).round();
    let t = Face::Big.at(168.0 * u);
    let grow = ease((since - 0.1) / 0.6);
    let (a, b) = (y - t.high * 0.5 - 30.0 * u, y + t.high * 0.5 + 30.0 * u);
    let thin = fine(u).max(1.0);
    rect(out, x - thin * 0.5, a - a * grow, thin, a * grow, see(LIT, 0.55));
    rect(out, x - thin * 0.5, b, thin, (foot - b).max(0.0) * grow, see(LIT, 0.55));
    let from = out.len();
    let long = wide(t, "VS");
    center(out, t, "VS", x, y, see(LIT, 1.0));
    comes(out, from, [x - long * 0.5, y - t.high * 0.5, long, t.high], since - 0.22, 9.0, u, LIT);
}

/// Where the plate of a side is: its upper corner towards the outside.
pub fn corner(k: usize, size: (f32, f32), u: f32) -> [f32; 2] {
    [if k == 0 { 44.0 * u } else { size.0 - 44.0 * u }, size.1 - (164.0 + 104.0) * u]
}

#[cfg(test)]
mod tests {
    use super::*;
    use margins::Athlete;
    use russet_core::components::Name;

    /// Whoever is shown before a match is in it, and is what was said of them.
    #[test]
    fn the_one_who_is_shown_plays() {
        let one = |drill: u32, seed: u64| {
            let clubs = [3u32, 11];
            let mut app = crate::alone(seed, drill, [0; 2], clubs).unwrap();
            let heroes: Vec<Hero> = (0..2).map(|k| Hero::drawn(clubs[k] as usize, k, seed, drill == crate::ELEVEN).0).collect();
            let mut seen = [false; 2];
            // (A kick is first; whoever attacks comes on once their club has the ball, and a long drive takes its time.)
            for _ in 0..120 * 240 {
                app.frame(app.cfg.frame_ns);
                let (_, p) = crate::game(&app);
                for (n, a) in app.world.query_ref::<(&Name, &Athlete)>() {
                    let k = if a.team == 0 { p.club } else { 1 - p.club.min(1) } as usize;
                    let h = &heroes[k];
                    if n.0.rsplit('_').next() == Some(&h.number.to_string()[..]) {
                        let (t, v, g) = h.best;
                        assert!((a.top[t] - 0.42 * a.gap[t] - v).abs() < 0.01 && a.gap[t] == g, "{}: {} against {v}", n.0, a.top[t]);
                        seen[k] = true;
                    }
                }
                if seen == [true; 2] {
                    break;
                }
            }
            assert_eq!(seen, [true; 2], "{heroes:?}");
        };
        std::thread::scope(|s| [(crate::ELEVEN, 5), (crate::ELEVEN, 812), (margins::play::MATCH, 5), (margins::play::MATCH, 77)].map(|(d, n)| s.spawn(move || one(d, n))).map(|t| t.join().unwrap()));
    }
}
