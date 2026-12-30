//! Out of somebody's head means out of their pilot's seat: the dome's screen shows what the unit sees, and before it is
//! the dashboard with what the unit is, what it was asked for and what came of that. Nothing here changes the game; it only
//! looks at whoever it is about.

use crate::acting;
use crate::draft::{Player, players};
use crate::eye::{level, limb};
use crate::lens::{around, yaw_of};
use crate::light::Hour;
use crate::pilot::Crew;
use crate::stand::{self, Slot, key, lamp};
use glam::Vec3;
use margins::actor::{Act, ROUND};
use margins::clay::{Rgb, mix};
use margins::crew::Suit;
use margins::dash::{self, Dash, Entry, Moves, Says};
use margins::flight::{Ball, THROWN};
use margins::forge::Paint;
use margins::play::{LIVE, MATCH, OVER, Play};
use margins::traits;
use margins::wear::{self, ZONES};
use margins::{Athlete, FALL, Id, RISE, body};
use russet_core::components::Transform;
use russet_core::rigid::Shape;
use russet_ecs::{Entity, World};
use russet_render::inset::{Inset, Lamp, Model, Piece, Point, Real};
use russet_render::{Renderer, View};
use std::collections::VecDeque;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// How often the screens are written anew (Hz), and how many lines the log keeps.
const OFTEN: f32 = 12.0;
const KEEPS: usize = 40;
/// How much larger their body is than it stands elsewhere: here one looks out of it.
const GROWN: f32 = 0.98;

#[derive(Default)]
pub struct Cockpit {
    dash: Slot<Dash>,
    pilot: Slot<Player>,
    screens: Slot<()>,
    live: Option<u32>,
    made: Model,
    /// Where their neck is over their feet, as they sit.
    neck: Option<Vec3>,
    who: Option<Id>,
    was: Option<Athlete>,
    color: Rgb,
    clock: f32,
    log: VecDeque<Entry>,
    /// When the last line came, and the last one about where it goes.
    news: f32,
    way: (&'static str, f32),
    hits: [f32; ZONES],
    wave: VecDeque<f32>,
    waved: f32,
    /// What it shows, evened out.
    dials: [f32; 4],
    sticks: [[f32; 2]; 2],
    keys: [f32; 3],
    switches: u32,
    /// Which way it looked, and how far the seat lags behind.
    looked: Option<[f32; 2]>,
    lag: [f32; 2],
    shake: f32,
    bob: f32,
    says: Says,
    hour: Hour,
    pieces: Vec<Piece>,
    ready: bool,
}

/// Which part is to blame if a trait is not what it was, and how much of it is left (0 to 1).
fn left_of(worn: &[f32; ZONES], k: usize) -> (usize, f32) {
    let (mut worst, mut all) = ((0, 0.0f32), 0.0);
    for z in 0..ZONES {
        let lost = wear::costs(worn, z).filter(|c| c.0 == k).map(|c| c.1).sum::<f32>();
        all += lost;
        if lost > worst.1 {
            worst = (z, lost);
        }
    }
    (worst.0, (1.0 - all / 60.0).clamp(0.05, 1.0))
}

impl Cockpit {
    fn says(&mut self, what: &str, came: String, wrong: bool) {
        self.log.push_back(Entry { at: self.clock, what: what.into(), came, wrong });
        while self.log.len() > KEEPS {
            self.log.pop_front();
        }
        self.news = self.clock;
        self.keys[self.log.len() % 3] = 1.0;
        self.switches ^= 1 << (self.clock * 7.0) as u32 % 10;
    }

    /// Asked for something that needs this trait: what comes of it depends on what the parts still give.
    fn asks(&mut self, a: &Athlete, what: &str, k: usize) {
        let (z, left) = left_of(&a.worn, k);
        let much = (left * 100.0).round() as u32;
        if left < 0.84 {
            self.says(what, format!("ERROR {} {much}%", wear::NAMES[z]), true);
        } else {
            self.says(what, if much < 100 { format!("OK {much}%") } else { "OK".into() }, false);
        }
    }

    /// Everything since the last picture, out of this one's head.
    pub fn step(&mut self, w: &World, p: &Play, crew: &Crew, who: Id, view: &View, dt: f32) {
        let e = Entity { index: who[0], generation: who[1] };
        let Some(a) = w.get::<Athlete>(e).copied() else { return };
        let Some((hips, vel)) = limb(w, who, body::PELVIS) else { return };
        self.clock += dt;
        self.hour = w.try_resource::<Hour>().copied().unwrap_or_default();
        // ---- Whose it is ----
        if self.who != Some(who) {
            (self.who, self.was) = (Some(who), None);
            self.log.clear();
            self.wave.clear();
            let parts = &w.resource::<russet_core::grunge::Parts>().0;
            let name = w.get::<Shape>(e).and_then(|s| parts.get(s.hull_index())).map_or("", |x| x.name.as_str());
            let robot = margins::stage::who(name);
            let club = p.clubs[wear::club(p, &a)] as usize;
            let own = Paint::club(club, false);
            let sits = crew.who.iter().find(|s| s.robot == robot);
            let suit = sits.map_or(Suit([own.base, own.second, own.third]), |s| s.suit);
            self.color = suit.0[0];
            let paint = Paint { base: suit.0[0], second: suit.0[1], ..own };
            self.dash.ask(key(paint.base), move || { let (d, m) = dash::dash(&paint); (m, d) });
            if let Some(s) = sits.or(crew.who.first()) {
                let (look, club) = (s.look, s.club);
                self.pilot.ask(key((look, suit)), move || players(look, suit, club, 32));
            }
            let number = robot.rsplit('_').next().unwrap_or("");
            self.says(&format!("LINK UNIT {number}"), "OK".into(), false);
            self.says("SELF TEST", if a.worn.iter().any(|w| *w > wear::HIGH) { "ERROR WORN PARTS".into() } else { "OK".into() }, a.worn.iter().any(|w| *w > wear::HIGH));
        }
        self.inputs(&a, p, vel);
        // ---- What moves ----
        let way = (view.target - view.eye).normalize_or(Vec3::X);
        let (yaw, pitch) = (yaw_of(way), way.y.clamp(-1.0, 1.0).asin());
        let [y0, p0] = self.looked.replace([yaw, pitch]).unwrap_or([yaw, pitch]);
        let turns = [around(y0, yaw), pitch - p0];
        let cut = turns[0].abs() > 0.6;
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        for (l, d) in self.lag.iter_mut().zip(turns) {
            *l = if cut { 0.0 } else { (*l + d * 0.22).clamp(-0.055, 0.055) };
            *l -= *l * ease(9.0);
        }
        if a.jolt > self.shake + 0.8 {
            self.shake = a.jolt.min(5.0);
        }
        self.shake *= (-6.0 * dt).exp();
        let fast = level(vel).length();
        self.bob += fast * dt * 2.3;
        let (f, r) = (level(way).normalize_or(Vec3::X), Vec3::new(-way.z, 0.0, way.x).normalize_or(Vec3::Z));
        let push = Vec3::new(a.drives[0], 0.0, a.drives[1]);
        let near = |x: &mut f32, to: f32, rate: f32| *x += (to - *x) * ease(rate);
        let steer = [push.dot(f) / 9.0 + fast / 16.0, push.dot(r) / 7.0].map(|x| x.clamp(-1.0, 1.0));
        let busy = (a.throws >= 0.0 || a.boom >= 0.0 || a.juke >= 0.0) as u32 as f32;
        let looks = if dt > 0.0 && !cut { [turns[1] / dt * 0.5, turns[0] / dt * 0.35] } else { [0.0; 2] }.map(|x: f32| x.clamp(-1.0, 1.0));
        for (k, to) in [steer, [looks[0] + busy, looks[1]]].into_iter().enumerate() {
            for i in 0..2 {
                near(&mut self.sticks[k][i], to[i].clamp(-1.0, 1.0), 11.0);
            }
        }
        let strain = (push.length() / 14.0 + 0.55 * a.drag + 0.10 * (self.shake).min(3.0)).clamp(0.0, 1.0);
        for (d, to) in self.dials.iter_mut().zip([fast / 11.0, a.wind, strain, 0.12 + 0.70 * a.heat + 0.18 * wear::tired(a.wind)]) {
            near(d, to.clamp(0.0, 1.0), 7.0);
        }
        for k in &mut self.keys {
            *k -= *k * ease(2.6);
        }
        self.waved += dt;
        if self.waved > 0.09 {
            self.waved = 0.0;
            self.wave.push_back((0.18 + 0.72 * strain + 0.05 * (self.clock * 23.0).sin()).clamp(0.0, 1.0));
            while self.wave.len() > 56 {
                self.wave.pop_front();
            }
        }
        // ---- What the screens say ----
        let to = |at: Vec3| { let d = level(at - hips); [d.dot(r), d.dot(f)] };
        let mut blips: Vec<dash::Blip> = w.query_ref::<(Entity, &Athlete)>().filter(|x| x.0 != e).filter_map(|(o, x)| limb(w, [o.index, o.generation], body::PELVIS).map(|l| (to(l.0), (x.team != a.team) as u8))).collect();
        let ball = w.query_ref::<(&Ball, &Transform)>().next().map(|(b, t)| (*b, t.pos));
        blips.extend(ball.map(|b| (to(b.1), 2)));
        let ahead = hips.x.rem_euclid(4.572);
        let doing = if a.carries != 0 { "BALL SECURED" } else if a.mode == RISE { "GETTING UP" } else if a.mode >= FALL { "UNIT DOWN" } else if ball.is_some_and(|b| b.0.state == THROWN) && p.phase == LIVE { "BALL IN THE AIR" } else if p.phase == LIVE { if a.team == 0 { "OFFENSE" } else { "DEFENSE" } } else if p.phase == OVER { "PLAY OVER" } else { "STAND BY" };
        let left = p.left.max(0.0).ceil() as u32;
        self.says = Says {
            color: self.color, clock: self.clock, worn: a.worn, zaps: a.zaps,
            bars: [("ENERGY", a.wind), ("ARM", a.arm), ("BALANCE", a.footing.clamp(0.0, 1.0)), ("GRIP", if a.carries != 0 { a.secure.clamp(0.0, 1.0) } else { a.grasp[0].max(a.grasp[1]) })],
            log: self.log.iter().cloned().collect(), roll: ((self.clock - self.news) / 0.22).clamp(0.0, 1.0), blips,
            yards: [-(ahead) * 1.0, f.x, r.x],
            state: [if p.drill == MATCH { crate::ui::down(p) } else { "PRACTICE".into() }, format!("{}:{:02} Q{}", left / 60, left % 60, p.quarter.clamp(1, 4)), doing.into()],
            wave: self.wave.iter().copied().collect(),
        };
        self.was = Some(a);
    }

    /// What has been asked of it since the picture before.
    fn inputs(&mut self, a: &Athlete, p: &Play, vel: Vec3) {
        let Some(b) = self.was else { return };
        use traits::*;
        let starts = |now: f32, was: f32| now >= 0.0 && was < 0.0;
        if starts(a.juke, b.juke) {
            let ahead = Vec3::new(a.ahead[0], 0.0, a.ahead[1]);
            let side = ahead.cross(Vec3::Y).dot(Vec3::new(a.juked[0], 0.0, a.juked[1]));
            self.asks(a, if side > 0.0 { "JUKE RIGHT" } else { "JUKE LEFT" }, AGILITY);
        }
        if a.spin > 0.0 && b.spin <= 0.0 {
            self.asks(a, "SPIN", AGILITY);
        }
        if starts(a.hurdle, b.hurdle) {
            self.asks(a, "JUMP", AGILITY);
        }
        if starts(a.boom, b.boom) {
            self.asks(a, "HIT", TACKLING);
        }
        if a.dive_for > 0.0 && b.dive_for <= 0.0 {
            self.asks(a, "DIVE", STRENGTH);
        }
        if starts(a.throws, b.throws) {
            self.asks(a, "THROW", ACCURACY);
        }
        if starts(a.shove, b.shove) {
            self.asks(a, "PUSH", STRENGTH);
        }
        if starts(a.swaps, b.swaps) {
            self.asks(a, "SWITCH HANDS", SECURITY);
        }
        if a.ready > 0.0 && b.ready <= 0.0 {
            self.asks(a, "HANDS UP", HANDS);
        }
        for side in 0..2 {
            if a.grasp[side] > 0.5 && b.grasp[side] <= 0.5 && a.carries == 0 {
                self.asks(a, if side == 0 { "GRAB RIGHT" } else { "GRAB LEFT" }, TACKLING);
            }
        }
        if a.carries != 0 && b.carries == 0 {
            self.asks(a, "HOLD BALL", SECURITY);
        } else if a.carries == 0 && b.carries != 0 && b.throws < 0.0 && p.phase == LIVE {
            let (z, left) = left_of(&a.worn, SECURITY);
            self.says("HOLD BALL", if left < 0.84 { format!("ERROR {} LOST IT", wear::NAMES[z]) } else { "BALL OUT".into() }, left < 0.84);
        }
        if a.reel > 0.0 && b.reel <= 0.0 {
            let (z, left) = left_of(&a.worn, AGILITY);
            self.says("TURN", if left < 0.84 { format!("ERROR {} SLIPPED", wear::NAMES[z]) } else { "OUT OF BALANCE".into() }, left < 0.84);
        }
        if a.mode == RISE && b.mode != RISE {
            self.asks(a, "GET UP", STRENGTH);
        }
        for z in 0..ZONES {
            if a.worn[z] >= 1.0 && b.worn[z] < 1.0 {
                self.says(wear::NAMES[z], "ERROR NO SIGNAL".into(), true);
            } else if a.zaps[z] > 0.35 && b.zaps[z] <= 0.35 && self.clock - self.hits[z] > 1.2 {
                self.hits[z] = self.clock;
                self.says(&format!("IMPACT {}", wear::NAMES[z]), format!("{:.0}% LEFT", (1.0 - a.worn[z]).max(0.0) * 100.0), false);
            }
        }
        // Where it is to go, now and then: only what is new.
        let push = Vec3::new(a.drives[0], 0.0, a.drives[1]);
        let ahead = Vec3::new(a.ahead[0], 0.0, a.ahead[1]).normalize_or(Vec3::X);
        let fast = level(vel).length();
        let (on, side) = (push.dot(ahead), push.dot(Vec3::new(-ahead.z, 0.0, ahead.x)));
        let way = if a.mode >= FALL { self.way.0 } else if push.length() < 1.2 { if fast < 0.6 { "HOLD" } else { self.way.0 } } else if side.abs() > 1.4 * on.abs() { if side > 0.0 { "MOVE RIGHT" } else { "MOVE LEFT" } } else if on < 0.0 { if fast > 2.0 { "BRAKE" } else { "MOVE BACK" } } else if fast > 5.5 { "SPRINT" } else { "MOVE AHEAD" };
        if way != self.way.0 && self.clock - self.way.1 > 0.45 {
            self.way = (way, self.clock);
            self.asks(a, way, if way == "SPRINT" || way == "MOVE AHEAD" { SPEED } else { AGILITY });
        }
    }

    /// Hands over what has been made, and bends the pilot's arms for this picture. `all`: waits for the rest.
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        if self.who.is_none() {
            return;
        }
        let s = self.says.clone();
        self.screens.ask((self.clock * OFTEN) as u64 + 1, move || (dash::screens(&s), ()));
        self.dash.take(r, all);
        self.pilot.take(r, all);
        self.screens.take(r, all);
        let (Some((dm, d)), Some((_, p)), Some((sm, _))) = (self.dash.get(), self.pilot.get(), self.screens.get()) else { return };
        let blink = 0.5 + 0.5 * (self.clock * 7.0).sin();
        let bad = self.says.worn.iter().copied().fold(0.0, f32::max);
        let moves = Moves {
            dials: std::array::from_fn(|i| self.dials[i] + 0.006 * (self.clock * (17.0 + 5.0 * i as f32)).sin()), switches: 0b1011010110 ^ self.switches, sticks: self.sticks,
            alarm: if bad > wear::SEVERE { blink } else { (self.shake * 0.4).min(1.0) },
            keys: std::array::from_fn(|k| (self.keys[k] + 0.55 + 0.45 * (self.clock * [0.9, 1.7, 0.6][k] + k as f32 * 2.0).sin().signum()).min(1.0)),
        };
        let glow = mix(self.color, [255; 3], 0.30);
        let mut pieces = d.pieces(dm, &moves, glow);
        pieces.push(Piece { model: sm, part: [0, 6 * 10], ..Default::default() });
        // ---- The pilot: only what one sees of oneself. ----
        let act = |root: Vec3| {
            let hand = |side: usize, s: f32| {
                let (g, q) = dash::grip(side, self.sticks[side]);
                let to = (g - q * Vec3::Y * 0.012 - root) / GROWN;
                // (Fingers round it from outside, the back of the hand outward.)
                [to + v(-0.070, -0.012, 0.030 * s), v(-0.4, -0.8, 0.7 * s), v(0.88, 0.02, -0.40 * s), v(0.36, 0.20, 0.90 * s)]
            };
            Act { hands: [hand(1, 1.0), hand(0, -1.0)], grip: [ROUND; 2], chest: v(0.0, 0.0, -6.0), pelvis: v(0.0, 0.0, 2.0), ..acting::SIT }
        };
        let mut m = std::mem::take(&mut self.made);
        m.points.resize(p.actor.len(), Point::default());
        let neck = self.neck.unwrap_or_else(|| p.actor.bend(&act(Vec3::ZERO), &mut m.points).neck);
        // (The eye is over it, and a little ahead.)
        let root = v(0.105, -0.215, 0.0) - neck * GROWN;
        let a = act(root);
        p.actor.bend(&a, &mut m.points);
        if m.idx.is_empty() || m.idx.len() != p.actor.idx.len() {
            m.idx = p.actor.idx.clone();
        }
        let there = match self.live {
            None => { self.live = r.add_model(&m); self.live.is_some() }
            Some(old) => r.swap_model(old, &m),
        };
        pieces.extend(p.actor.pieces(&a, 0, Piece { model: self.live.unwrap_or(0), at: root, scale: GROWN, shine: stand::CLOTH, ..Default::default() }));
        (self.made, self.neck) = (m, Some(neck));
        if there {
            (self.pieces, self.ready) = (pieces, true);
        }
    }

    /// The picture of it: nothing where the dome's screen is.
    pub fn picture(&self, size: (f32, f32)) -> Option<Inset> {
        if !self.ready {
            return None;
        }
        let k = self.shake * 0.0022;
        let eye = v(0.0, k * (self.clock * 47.0).sin() + 0.0022 * (self.bob * 2.0).sin() * self.dials[0], k * (self.clock * 39.0).cos() + 0.0016 * self.bob.sin() * self.dials[0]);
        // (The seat comes after the head.)
        let to = crate::lens::toward(self.lag[0], self.lag[1]);
        let mut i = stand::lit([size.0, size.1], View { eye, target: eye + to, fov_y_deg: 66.0, near: 0.05, far: 8.0 }, [8, 9, 12], self.pieces.clone());
        i.through = true;
        i.fine = i.fine.min(1.5);
        let own = mix(self.color, [255; 3], 0.12);
        let day = [1.0f32, 0.62, 0.34][self.hour as usize];
        // (From the dome all round and above; from the screens, in the club's colour; a lamp overhead.)
        i.key = v(0.25, 0.92, 0.22).normalize();
        i.rim = v(0.86, 0.45, -0.22).normalize();
        let dim = |c: Rgb, by: f32| c.map(|c| (c as f32 / 255.0).powf(2.2) * by);
        i.real = Some(Real {
            key: [0.62 * day - 0.06, 0.63 * day - 0.06, 0.65 * day - 0.05],
            sky: [0.045 + 0.20 * day, 0.050 + 0.21 * day, 0.065 + 0.25 * day],
            ground: dim(own, 0.16).map(|x| x + 0.015),
            rim: [0.32 * day, 0.34 * day, 0.38 * day],
            lamps: [lamp(v(0.46, -0.16, -0.20), 1.7, own, 0.26), lamp(v(0.46, -0.16, 0.20), 1.7, own, 0.26), Lamp::default(), Lamp::default()],
            soft: 0.012,
            deep: [0.011, 0.012, 0.016],
            thick: 0.0,
            beams: 0.0,
            ..stand::real(v(0.50, -0.32, 0.0), 1.05)
        });
        Some(i)
    }

    /// Nobody looks out of it any longer.
    pub fn leaves(&mut self) {
        (self.who, self.was, self.looked, self.ready) = (None, None, None, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a unit is asked for stands in the log: as it should be while it is whole, and as an error once the part it
    /// needs is worn. Somebody who has just sat down has seen nothing yet.
    #[test]
    fn the_log_tells_what_wear_does() {
        for worn in [0.0f32, 0.8] {
            let mut app = crate::alone(31, crate::ELEVEN, [0; 2], margins::stage::FIRST).unwrap();
            let (mut c, crew) = (Cockpit::default(), Crew::new());
            for n in 0..3600 {
                app.frame(app.cfg.fixed_ns);
                let p = crate::game(&app).1;
                let e = Entity { index: p.human[0], generation: p.human[1] };
                if let Some(a) = app.world.get_mut::<Athlete>(e) {
                    a.worn = [worn; ZONES];
                }
                if n % 2 == 0 {
                    c.step(&app.world, &p, &crew, p.human, &crate::lens::first(Vec3::Y, Vec3::X, 60.0), 1.0 / 60.0);
                }
            }
            let asked: Vec<&Entry> = c.log.iter().filter(|e| ["MOVE", "SPRINT", "HANDS", "GET", "THROW", "PUSH", "GRAB", "BRAKE"].iter().any(|w| e.what.starts_with(w))).collect();
            assert!(asked.len() > 3 && c.log.len() <= KEEPS, "{:?}", c.log);
            if worn == 0.0 {
                assert!(asked.iter().all(|e| !e.wrong && e.came == "OK"), "{asked:?}");
            } else {
                assert!(asked.iter().all(|e| e.wrong && e.came.starts_with("ERROR")), "{asked:?}");
            }
            assert!(c.says.blips.len() >= 22 && c.says.wave.len() > 20 && c.dials.iter().all(|d| (0.0..=1.0).contains(d)));
        }
    }
}
