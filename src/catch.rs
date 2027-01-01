//! How a pass is caught. Everybody who goes for one judges from the way it flies where it will come by, and from that
//! how to take it: both hands together out in front of it, thumbs and first fingers a triangle; against the body, hands
//! under it; or with the one hand that gets there. Above the head they go up for it with long arms, behind them they turn
//! the shoulders back to it, off their shoes they scoop it, and flat through the air both forearms go in under it. How well it is judged is up to their hands: a bad guess is put right
//! the nearer the ball comes, but whoever sees it too late has got ready for the wrong catch.

use crate::body::{CHEST, PELVIS, arm, fore, hand, sign};
use crate::flight::{self, LOOSE, THROWN};
use crate::play::{Man, Pig};
use crate::traits::HANDS;
use crate::{Athlete, DOWN, NOBODY};
use glam::{Quat, Vec3};
use russet_core::doll::DollShape;
use russet_core::muscle::level;

pub const TRIANGLE: u32 = 1;
pub const BODY: u32 = 2;
pub const ONE_HAND: u32 = 3;
/// Both hands long above the head, at the top of it.
pub const HIGH: u32 = 4;
/// Thrown behind them: the shoulders come round to it, both hands across.
pub const BACK: u32 = 5;
/// Off the shoes, palms up.
pub const SHOE: u32 = 6;
/// Flat through the air: both hands out and under it, so that it never gets to the ground.
pub const LAYOUT: u32 = 7;
/// Out to one side with both hands, the shoulders round to it and the ribs bent over that hip.
pub const SIDE: u32 = 8;
/// One hand over it and one under: for one that is there before anybody is ready.
pub const CLAP: u32 = 9;
/// Over the shoulder into both palms.
pub const BASKET: u32 = 10;
pub const KINDS: usize = 10;

/// Where a hand goes, where its palm faces and which way its fingers go.
#[derive(Clone, Copy, Debug)]
pub struct Goes {
    pub at: Vec3,
    pub palm: Vec3,
    pub along: Vec3,
}

/// What a body has to reach with (m): each robot's own, as long, as broad and as deep as it is built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// From the shoulder to the palm with the arm all out.
    pub arm: f32,
    /// From the middle of the chest out to a shoulder, up to it, and to the front of it.
    pub wide: f32,
    pub up: f32,
    pub deep: f32,
    /// How high that shoulder is over the ground when it stands.
    pub high: f32,
}

/// The usual one: what everything here was reckoned with first.
pub const USUAL: Size = Size { arm: 0.615, wide: 0.225, up: 0.12, deep: 0.154, high: 1.53 };

impl Default for Size {
    fn default() -> Self {
        USUAL
    }
}

impl Size {
    pub fn of(s: &DollShape) -> Size {
        let [a, f, h] = [arm(0), fore(0), hand(0)].map(|k| &s.limbs[k]);
        let c = &s.limbs[CHEST];
        Size { arm: a.at.distance(f.at) + f.at.distance(h.at) + h.at.distance(h.mid), wide: (a.at.z - c.mid.z).abs(), up: a.at.y - c.mid.y, deep: c.block.map_or(c.wide, |b| b.x), high: a.at.y + s.high }
    }
    /// How far it gets against the usual one.
    pub fn far(&self) -> f32 {
        self.arm / USUAL.arm
    }
    /// How high hands take a ball with both feet on the ground.
    pub fn stands(&self) -> f32 {
        self.high + 0.93 * self.arm
    }
}

/// So long before it is there nobody changes their mind any more (s).
const SURE: f32 = 0.16;
/// Hands are out all the way for it (s).
const OUT: f32 = 0.36;

/// By how much this one is out about where a ball will be that takes `t` seconds yet (m).
pub fn astray(a: &Athlete, t: f32) -> Vec3 {
    Vec3::from_array(a.reads_it) * (0.03 + 1.25 * (1.0 - a.live[HANDS] / 99.0)) * (t / 0.5).min(1.3)
}

/// Which catch is right for a ball that comes by there (as the chest sees it: ahead, up, to the right), for somebody
/// with such hands and others so near; `now`: what they have in mind already. And the hand, if it is one.
/// `size`: how far they get, each with their own arms and past their own chest; `t`: how soon it is there.
pub fn fits(there: Vec3, size: &Size, t: f32, good: f32, crowd: f32, free: [bool; 2], now: u32) -> (u32, usize) {
    let side = if there.z >= 0.0 { 0 } else { 1 };
    // (Nobody goes to and fro between two that are as good.)
    let keep = |k: u32| if now == k { 0.09 } else if now != 0 { -0.03 } else { 0.0 };
    // (Over the shoulder, or in front with thumbs together, they stay with too.)
    let stays = if matches!(now, BASKET | TRIANGLE) { 0.09 } else { 0.0 };
    match free {
        [true, false] => return (ONE_HAND, 0),
        [false, true] => return (ONE_HAND, 1),
        [false, false] => return (BODY, side),
        _ => {}
    }
    // (What a longer arm gets to, and what a broader chest has in the way of it.)
    let (far, broad, thick) = (size.far(), size.wide - USUAL.wide, size.deep - USUAL.deep);
    // Behind the hips: round to it with both, if it isn't a whole arm away.
    if there.x < 0.10 + thick + 2.0 * keep(BACK) && (0.22 + broad - keep(BACK)..0.62 * far + keep(BACK)).contains(&there.z.abs()) && (-0.40..0.62).contains(&there.y) {
        return (BACK, side);
    }
    if (0.46 + stays - keep(HIGH)..size.up + 1.40 * size.arm + keep(HIGH)).contains(&there.y) && there.z.abs() < 0.34 * far + keep(HIGH) && there.x < 0.62 * far {
        return (HIGH, side);
    }
    if there.y < -0.46 + keep(SHOE) && there.z.abs() < 0.40 + keep(SHOE) {
        return (SHOE, side);
    }
    // Further out than both hands get to, to the side or above: the far hand has the whole chest to come across.
    let both = 0.72 * far - 0.8 * broad;
    if there.z.abs() > both - keep(ONE_HAND) || there.y > size.up + 1.20 * size.arm - keep(ONE_HAND) {
        return (ONE_HAND, side);
    }
    if there.z.abs() > 0.34 + stays - keep(SIDE) {
        return (SIDE, side);
    }
    // No time to get both hands out in front of it: what is nearest to them closes on it from above and below.
    if t < 0.24 + keep(CLAP) && now == 0 || now == CLAP {
        return (CLAP, side);
    }
    // Into the belt or the ribs: those with good hands still take it out in front if it is high enough, and with
    // somebody at them they would rather have it against them.
    let high = 0.36 - 0.38 * good + 0.05 * crowd + keep(BODY);
    // (And not one that comes by out in front.)
    if there.x < 0.56 + thick + keep(BODY) && there.z.abs() < 0.24 + keep(BODY) && (-0.55..high).contains(&there.y) { (BODY, side) } else { (TRIANGLE, side) }
}

/// What the hands of `m` do about the ball just now, and how soon it is there; `own`: how deep its chest is, `free`: which arms it can use. `None`
/// while there is nothing to reach for.
pub fn plan(m: &mut Man, pig: &Pig, own: f32, free: [bool; 2], dt: f32) -> Option<([Option<Goes>; 2], f32)> {
    let (p, v) = (pig.t.pos, pig.v.lin);
    if pig.b.state == LOOSE && pig.b.dead == 0 && p.y < 0.7 && m.a.throws < 0.0 && m.chest().distance(p) < 1.25 {
        // On the ground: a hand on each side of it.
        let ahead = level(p - m.com).normalize_or(Vec3::X);
        let across = ahead.cross(Vec3::Y);
        return Some(([0, 1].map(|k| {
            let at = p + v * 0.03 + across * sign(k) * 0.075;
            Some(Goes { at, palm: (p - at).normalize_or(ahead), along: (Vec3::NEG_Y * 0.7 + ahead * 0.6).normalize() })
        }), 0.0));
    }
    let mine = pig.b.from == crate::grip::id(m.e) && pig.b.touched == 0;
    if m.o.leaves && pig.b.state == THROWN || !matches!(pig.b.state, THROWN | LOOSE) || pig.b.dead != 0 || m.a.mode == DOWN && !(crate::low::slides(&m.a) && m.a.clock < 0.7) || pig.b.state == THROWN && (mine || pig.b.from == NOBODY) {
        m.a.catch = 0;
        return None;
    }
    // (The chest, not the hips.)
    let ahead = Quat::from_axis_angle(Vec3::Y, m.o.turns) * Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    // When it is nearest to where hands are.
    // (Each stride goes quicker and slower: hands that went by that would never be still.)
    let vel = if m.a.mode == crate::UP { Vec3::new(m.a.runs[0], 0.0, m.a.runs[1]) } else { m.vel };
    // (Under a ball its chest comes down with it, and stops there; and the ground takes some of the way.)
    let slides = crate::low::slides(&m.a);
    let vel = if slides { level(vel) } else { vel };
    let (down, floor) = (m.vel.y, 0.58 - m.chest().y);
    // (Off the ground it falls as the ball does.)
    let air = if m.a.mode == crate::LEAP { 0.5 * crate::body::G } else { 0.0 };
    let jumps = m.o.hop;
    let hop = move |t: f32| Vec3::Y * jumps.map_or(-air * t * t, |[wait, up]| { let t = (t - wait).max(0.0); up * t - 0.5 * crate::body::G * t * t });
    let goes = move |t: f32| if slides { vel * t * (1.0 - 0.5 * t) + Vec3::Y * (down * t - 0.5 * crate::body::G * t * t).max(floor).min(0.0) } else { vel * t + hop(t) };
    let where_at = |t: f32| flight::at(p, v, t, dt) - goes(t);
    let past = |t: f32| v - vel - Vec3::Y * (crate::body::G - 2.0 * air) * t;
    let size = m.size;
    let hands = m.chest() + Vec3::Y * (size.up + 0.06) + ahead * (size.deep + 0.32 * size.arm);
    let (t, _) = (0..=60).map(|i| i as f32 / 60.0).map(|t| (t, where_at(t).distance(hands))).fold((9.0, 99.0f32), |b, x| if x.1 < b.1 { x } else { b });
    // (Between two of those: it goes a hand's length in one.)
    let t = (t - (where_at(t) - hands).dot(past(t)) / past(t).length_squared().max(1.0)).clamp((t - 0.017).max(0.0), t + 0.017);
    let d = where_at(t).distance(hands);
    // (Up as soon as they are asked to be, and in time in any case; too early slows a runner down.)
    let soon = t <= 0.60 && d < if m.o.swats { 1.3 } else { 1.0 };
    if !soon && (m.o.reach.is_none() || d > 1.35 || t > 0.95) {
        m.a.catch = 0;
        return None;
    }
    let good = m.a.live[HANDS] / 99.0;
    let there = where_at(t) - m.chest();
    let seen = Vec3::new(there.dot(ahead), there.y, there.dot(right));
    // From behind, over the shoulder: there is no chest in its way, only hands held out in front of the run.
    let over = past(t).normalize_or(-ahead).dot(ahead) > 0.35 && free == [true; 2];
    if m.a.catch == 0 || t > SURE {
        let (how, side) = fits(seen, &size, t, good, m.o.crowd.min(1.0), free, m.a.catch);
        // (Nor is there for one down low: the chest is over it.)
        let how = if (over || slides || m.a.dips > 0.25) && how == BODY { TRIANGLE } else { how };
        let how = match how {
            // (On its way down it can't choose any more.)
            TRIANGLE | BODY | HIGH | SHOE | BACK | SIDE | CLAP if m.a.dove == crate::low::DIVE && m.a.mode != crate::UP => LAYOUT,
            BACK | TRIANGLE | CLAP | SHOE if over => BASKET,
            _ => how,
        };
        (m.a.catch, m.a.catch_side) = (how, side as u32);
    }
    let (how, one) = (m.a.catch, m.a.catch_side.min(1) as usize);
    // Against the body it is there a little later.
    let into = -past(t).dot(ahead);
    let t = if how == BODY && into > 2.0 { (t + ((where_at(t) - m.chest()).dot(ahead) - own - crate::grip::BALL_WIDE - 0.02) / into).clamp(0.0, t + 0.12) } else { t };
    let meets = where_at(t) + m.vel * dt;
    let way = past(t).normalize_or(-ahead);
    // (Hands that were up already are steadier.)
    let miss = Vec3::from_array(m.a.miss) * (1.12 - 0.42 * (m.a.ready / 0.35).min(1.0)) * (1.0 + m.o.crowd * if m.a.team == 0 { 1.1 } else { 2.2 }) * (0.4 + (t / 0.42).min(1.0) * 0.6) * if how == ONE_HAND { 2.4 } else { 1.0 };
    // Out for it, the nearer it is; before that they wait in front, on its way.
    let u = ((0.95 - t) / (0.95 - OUT)).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    Some(([0, 1].map(|k| {
        let z = sign(k);
        let goes = match how {
            ONE_HAND if k != one => return None,
            ONE_HAND => {
                // All of the arm, the palm behind it, fingers on along the arm.
                let out = (meets - m.chest() - right * z * 0.2).normalize_or(Vec3::Y);
                // (High up the fingers hook over it from behind and bring it down; low down the palm goes in under it.)
                let (up, down) = (((meets.y - m.chest().y - 0.45) / 0.35).clamp(0.0, 1.0), ((m.chest().y - 0.25 - meets.y) / 0.35).clamp(0.0, 1.0));
                let palm = (-way + Vec3::NEG_Y * 0.45 * up + Vec3::Y * 0.9 * down).normalize_or(-way);
                let f = out + Vec3::Y * (0.4 - 0.7 * down) - way * 0.25 * up;
                Goes { at: meets - palm * 0.088 + miss, palm, along: (f - palm * f.dot(palm)).normalize_or(Vec3::Y) }
            }
            BODY => {
                // Under it, elbows in, the fingers of both towards each other; and up round it once it is there.
                let from_me = meets - m.chest();
                let c = m.chest() + ahead * (own + crate::grip::BALL_WIDE + 0.03) + Vec3::Y * from_me.y.clamp(-0.45, 0.16) + right * from_me.dot(right).clamp(-0.22, 0.22) + miss * 0.8;
                let round = 1.0 - (t / 0.07).min(1.0);
                let c = c.lerp(meets, round * round);
                let under = (Vec3::NEG_Y * (1.0 - 0.45 * round) + ahead * (0.10 + 0.75 * round) + right * z * (0.72 + 0.10 * round)).normalize() * (0.118 - 0.012 * round);
                Goes { at: c + under, palm: (-under.normalize() * 0.8 + Vec3::Y * 0.4 * (1.0 - round)).normalize_or(Vec3::Y), along: (ahead * 0.55 * (1.0 - round) - right * z * 0.80 + Vec3::Y * (0.10 + 0.7 * round)).normalize() }
            }
            CLAP => clap(meets + miss, way, ahead, right, k),
            HIGH => high(meets + miss, way, ahead, right, k),
            SHOE | LAYOUT => scoop(meets + miss, way, if how == LAYOUT { level(m.vel).normalize_or(ahead) } else { ahead }, how == LAYOUT, k),
            BASKET => basket(meets + miss, way, ahead, right, k),
            _ => triangle(meets + miss, way, m.b[CHEST].x.pos, ahead, right, k),
        };
        if u >= 1.0 {
            return Some(goes);
        }
        let wait = m.chest() + (goes.at - m.chest()) * if how == BODY { 0.9 } else { 0.62 } + ahead * if how == BODY { 0.10 } else { 0.05 };
        Some(Goes { at: wait.lerp(goes.at, u), ..goes })
    }), t))
}

/// The same for one that comes over the shoulder: out in front, little fingers together and palms up, so that it falls
/// into them.
fn basket(c: Vec3, way: Vec3, ahead: Vec3, right: Vec3, k: usize) -> Goes {
    let z = sign(k);
    let palm = (-way * 0.75 + Vec3::Y * 0.45 - right * z * 0.40).normalize_or(Vec3::Y);
    let f = ahead * 0.85 + Vec3::Y * 0.45 - right * z * 0.18;
    Goes { at: c + way * 0.070 - Vec3::Y * 0.020 + right * z * 0.066, palm, along: (f - palm * f.dot(palm)).normalize_or(ahead) }
}

/// Above the head: thumbs together behind it, fingers up and a little over it, so that it comes down with them.
fn high(c: Vec3, way: Vec3, ahead: Vec3, right: Vec3, k: usize) -> Goes {
    let z = sign(k);
    let palm = (-way * 0.85 - right * z * 0.50 + Vec3::NEG_Y * 0.18).normalize_or(ahead);
    let f = Vec3::Y * 0.95 - way * 0.22 - right * z * 0.16;
    Goes { at: c + way * 0.074 + right * z * 0.070 + Vec3::Y * 0.012, palm, along: (f - palm * f.dot(palm)).normalize_or(Vec3::Y) }
}

/// Under one that is nearly on the ground: palms up, little fingers together, fingers on along the grass; `flat`: from
/// a dive, further under it still.
fn scoop(c: Vec3, way: Vec3, ahead: Vec3, flat: bool, k: usize) -> Goes {
    let across = Vec3::new(-ahead.z, 0.0, ahead.x) * sign(k);
    // (The higher it comes, the more they are behind it and not under it.)
    let low = if flat { ((0.75 - c.y) / 0.45).clamp(0.0, 1.0) } else { 1.0 };
    let palm = (Vec3::Y * if flat { 0.30 + 0.80 * low } else { 0.8 } - level(way) * (1.0 - 0.5 * low) - across * 0.38).normalize_or(Vec3::Y);
    let f = ahead * 0.9 - across * 0.22 + Vec3::NEG_Y * if flat { 0.0 } else { 0.25 };
    Goes { at: c - palm * 0.074 + across * 0.052, palm, along: (f - palm * f.dot(palm)).normalize_or(ahead) }
}

/// One hand comes down on it and the other up under it, whichever is nearer to which.
fn clap(c: Vec3, way: Vec3, ahead: Vec3, right: Vec3, k: usize) -> Goes {
    let (z, over) = (sign(k), if k == 0 { 1.0 } else { -1.0 });
    let palm = (-way * 0.62 - Vec3::Y * over * 0.75 - right * z * 0.18).normalize_or(ahead);
    let f = -right * z * 0.80 + ahead * 0.55 + Vec3::Y * 0.15;
    Goes { at: c + way * 0.055 + Vec3::Y * over * 0.078 + right * z * 0.020, palm, along: (f - palm * f.dot(palm)).normalize_or(ahead) }
}

/// What the trunk does for a catch: how far the shoulders go round (rad), how the back bends at the waist (a lean in
/// the body's own frame: ahead, to the right), and how far all of it leans over from the feet (level). Hips stay with
/// the run, or the way they fly; the shoulders go to where the ball will be, so that both arms get there: down to a low
/// one, over the hip to a wide one, back for one behind the head. Off the ground it is the same about the hips as they
/// lie there.
pub fn trunk(m: &Man, (goes, t): &([Option<Goes>; 2], f32)) -> (f32, [f32; 2], Vec3) {
    let n = goes.iter().flatten().count();
    if n == 0 {
        return (0.0, [0.0; 2], Vec3::ZERO);
    }
    let at = goes.iter().flatten().map(|g| g.at).sum::<Vec3>() / n as f32;
    let feet = m.a.mode == crate::UP;
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    // From the waist, which stays where it is, and from the shoulders over it as they would be with a straight back.
    let waist = m.chest() - m.b[CHEST].r * Vec3::Y * WAIST;
    let d = at - waist;
    let high = WAIST + m.size.up;
    let d = if feet { Vec3::new(d.dot(ahead), d.y, d.dot(right)) } else { m.b[PELVIS].r.inverse() * d } - Vec3::Y * high;
    let (long, out) = (d.length().max(0.05), libm::sqrtf(d.x * d.x + d.z * d.z));
    // (One hand goes further with its own shoulder in front.)
    let one = m.a.catch == ONE_HAND;
    // How far round: all the way to it if it lies out there, hardly at all for one right over or under them.
    let much = ((out / long - 0.12) / 0.38).clamp(0.0, 1.0);
    let round = if m.a.catch == BACK { -1.05 * d.z.signum() } else { (-libm::atan2f(d.z, d.x.max(0.02)) * much + if one { -0.45 * d.z.signum() } else { 0.0 }).clamp(-1.05, 1.05) };
    // What both arms get to from there, square to it.
    let arm = 0.90 * m.size.arm;
    let gets = if one { arm + 0.8 * m.size.wide } else { libm::sqrtf((arm * arm - m.size.wide * m.size.wide).max(0.04)) };
    let short = (long - gets).max(0.0);
    let way = if out > 0.06 { [d.x / out, d.z / out] } else { [1.0, 0.0] };
    // (Nothing to bend for when it is straight up.)
    let helps = if d.y > 0.0 { (out / long) * (out / long) } else { (out / long).max(0.6) };
    // (On the knees it is low already, and would only go over on its face.)
    let most = if d.x < 0.0 { 0.45 } else if crate::low::slides(&m.a) { 0.35 } else if !feet { 0.45 } else { 0.90 };
    let b = (short * helps / high * 1.5).min(most);
    let left = (short - 0.7 * high * b).max(0.0) * helps;
    let lean = if feet { (ahead * way[0] + right * way[1]) * (0.9 * left + 0.25 * b).min(0.36) } else { Vec3::ZERO };
    // (Arms go up over the head from a back that gives way a little.)
    let back = 0.32 * ((d.y / long - 0.55) / 0.40).clamp(0.0, 1.0);
    // (The shoulders open up first; down for it only once it is about there.)
    let soon = |from: f32, all: f32| { let u = ((from - t) / (from - all)).clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) };
    let (turns, goes) = (soon(0.90, 0.40), soon(0.55, 0.24));
    // (In the air all of the body comes round already.)
    let round = if feet { round } else { 0.35 * round };
    (round * turns, [(way[0] * b - back) * goes, way[1] * b * goes], lean * goes)
}

/// From the middle of the chest down to where the back bends (m).
const WAIST: f32 = 0.24;

/// Whether a ball that was only just caught is looked after before anything else: off the ground, on the way down, or
/// with one of the others `near` (m).
pub fn fresh(a: &Athlete, near: f32) -> bool {
    let long = 1.0 + 0.5 * a.live[crate::traits::SECURITY] / 99.0;
    covers(a, near) && a.secure < long
}

/// Whether both arms go round it: then, and by whoever looks after a ball in every fall.
pub fn covers(a: &Athlete, near: f32) -> bool {
    let long = 1.0 + 0.5 * a.live[crate::traits::SECURITY] / 99.0;
    let falls = matches!(a.mode, crate::LEAP | crate::FALL | DOWN);
    a.carries != 0 && a.throws < 0.0 && a.hurdle < 0.0 && (falls && (a.secure < long || a.live[crate::traits::SECURITY] > 62.0) || near < 1.9 && a.secure < 0.9)
}

/// Behind a ball that comes by `c` going `way`, both hands together: thumbs and first fingers make a triangle, its tip up
/// for a high one; little fingers together and palms up for a low one or one over the shoulder.
fn triangle(c: Vec3, way: Vec3, chest: Vec3, ahead: Vec3, right: Vec3, k: usize) -> Goes {
    let z = sign(k);
    let across = way.cross(Vec3::Y).normalize_or(right);
    // (Which side of the ball is this hand's: its own.)
    let across = if across.dot(right * z) < 0.0 { -across } else { across };
    let high = c.y > chest.y - 0.12;
    let f = if high { Vec3::Y * 0.9 + ahead * 0.35 } else { Vec3::NEG_Y * 0.7 + ahead * 0.6 };
    let f = (f - way * f.dot(way)).normalize_or(ahead);
    Goes { at: c + way * 0.078 + across * 0.068, palm: (-way - across * 0.62).normalize_or(-way), along: (f - across * 0.38).normalize() }
}

/// Hands up for a ball that isn't on its way here (yet), towards `at`.
pub fn ready(m: &Man, at: Vec3, k: usize) -> Goes {
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let from = m.chest() + Vec3::Y * 0.20;
    let d = (at - from).normalize_or(ahead);
    // (No further round than arms go together.)
    let d = (d + ahead * (0.35 - d.dot(ahead)).max(0.0)).normalize_or(ahead);
    triangle(from + (d + Vec3::Y * 0.12).normalize_or(ahead) * 0.46, -d, m.chest(), ahead, right, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_ball_has_its_catch() {
        let both = [true; 2];
        let fits = |at: Vec3, good, crowd, free, now| super::fits(at, &USUAL, 0.5, good, crowd, free, now);
        assert_eq!(fits(Vec3::new(0.4, 0.45, 0.1), 0.8, 0.0, both, 0).0, TRIANGLE);
        assert_eq!(fits(Vec3::new(0.3, -0.25, 0.05), 0.8, 0.0, both, 0).0, BODY);
        assert_eq!(fits(Vec3::new(0.3, 0.1, 0.8), 0.8, 0.0, both, 0), (ONE_HAND, 0));
        assert_eq!(fits(Vec3::new(0.3, 0.1, -0.8), 0.8, 0.0, both, 0), (ONE_HAND, 1));
        assert_eq!(fits(Vec3::new(0.3, 0.7, 0.1), 0.8, 0.0, both, 0).0, HIGH);
        assert_eq!(fits(Vec3::new(-0.1, 0.1, 0.4), 0.8, 0.0, both, 0), (BACK, 0));
        assert_eq!(fits(Vec3::new(0.4, -0.6, 0.0), 0.8, 0.0, both, 0).0, SHOE);
        // With an arm held, the other one has to do.
        assert_eq!(fits(Vec3::new(0.4, 0.45, 0.1), 0.8, 0.0, [false, true], 0), (ONE_HAND, 1));
        // Those with good hands trust them; the others would rather have it against them.
        let ribs = Vec3::new(0.3, 0.08, 0.0);
        assert_eq!((fits(ribs, 0.95, 0.0, both, 0).0, fits(ribs, 0.5, 0.0, both, 0).0), (TRIANGLE, BODY));
    }

    #[test]
    fn a_ball_is_kept_from_the_ground() {
        let one = |mode, secure, keeps: f32| Athlete { mode, secure, carries: 1, throws: -1.0, hurdle: -1.0, live: [keeps; crate::traits::COUNT], ..Default::default() };
        assert!(fresh(&one(crate::LEAP, 0.2, 50.0), 9.0) && fresh(&one(crate::UP, 0.2, 50.0), 1.0));
        assert!(!covers(&one(crate::UP, 0.2, 90.0), 9.0) && !covers(&one(crate::FALL, 4.0, 50.0), 1.0));
        assert!(covers(&one(crate::FALL, 4.0, 90.0), 1.0) && !fresh(&one(crate::FALL, 4.0, 90.0), 1.0));
    }

    #[test]
    fn good_hands_judge_it_better() {
        let one = |x: f32| Athlete { live: [x; crate::traits::COUNT], reads_it: [1.0, 0.0, 0.0], ..Default::default() };
        assert!(astray(&one(95.0), 0.5).length() < 0.1 && astray(&one(55.0), 0.5).length() > 0.35);
        assert!(astray(&one(55.0), 0.05).length() < 0.1);
    }
}
