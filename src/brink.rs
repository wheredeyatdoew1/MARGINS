//! Right behind the line with the ball still in hand: a passer knows where it is. His feet stay behind it while the rest of
//! him goes on into the throw, and once it is away he goes down after it. Whoever throws from beyond the line all the same,
//! or a second time, has a flag coming.

use crate::body::{CHEST, HEAD, Intent, PELVIS, arm, fore, hand};
use crate::flight::HELD;
use crate::play::{LIVE, MATCH, Man, Pig, Play};
use crate::traits::{AWARENESS, Job};
use crate::{UP, craft};
use glam::Vec3;
use russet_core::components::Rng;

/// From how far behind it he minds the line (m), and how far behind it his weight stays: a foot in front of it is over.
const MINDS: f32 = 1.9;
const STAYS: f32 = 0.42;
/// So far past it nothing of him is behind it any more.
const PAST: f32 = 0.45;

/// How much of him leans over it while he throws (0 to 1).
fn much(m: &Man, p: &Play) -> f32 {
    if p.drill != MATCH || p.kick != 0 || m.a.team != 0 || m.a.job != Job::Passer as u32 {
        return 0.0;
    }
    // (Where he will be if he stops now.)
    let left = p.line - m.com.x - 0.10 * m.vel.x.max(0.0);
    if p.line - m.com.x < -PAST { 0.0 } else { ((MINDS - left) / 0.9).clamp(0.0, 1.0) }
}

/// Between the call for a throw and the ball leaving the hand: feet behind it, chest over it.
pub fn leans(m: &mut Man, n: &mut Intent, p: &Play) {
    if m.a.throws < 0.0 || m.a.carries == 0 || m.a.mode != UP || p.phase != LIVE {
        if m.a.throws < 0.0 {
            m.a.brink = 0.0;
        }
        return;
    }
    let k = much(m, p);
    m.a.brink = m.a.brink.max(k);
    if k <= 0.0 {
        return;
    }
    let room = p.line - STAYS - (m.com.x + 0.10 * m.vel.x);
    n.go.x = n.go.x.min(room * 5.0);
    let u = (m.a.throws / crate::play::wind_up(&m.a)).clamp(0.0, 1.0);
    n.lean += Vec3::X * 0.34 * k * u * u;
    n.stance *= 1.0 - 0.6 * k;
    n.low = n.low.max(0.14 * k);
}

/// As long as somebody still makes up his mind whom it is for (a button is down) he keeps off the line, too.
pub fn keeps_off(m: &Man, p: &Play, go: Vec3) -> Vec3 {
    let room = p.line - STAYS - (m.com.x + 0.16 * m.vel.x);
    if p.drill != MATCH || room < -1.0 { go } else { Vec3::new(go.x.min(room * 5.0), go.y, go.z) }
}

/// It is away: nothing of him is behind his feet any more to hold him.
pub fn topples(m: &mut Man) {
    let k = std::mem::take(&mut m.a.brink);
    if k < 0.35 || m.a.mode != UP {
        return;
    }
    (m.a.footing, m.a.plant, m.a.air) = (0.0, 0.0, 1.0);
    for (l, b) in m.b.iter_mut().enumerate() {
        let share = match l {
            HEAD => 5.4,
            CHEST => 4.8,
            PELVIS => 2.6,
            _ if (0..2).any(|k| [arm(k), fore(k), hand(k)].contains(&l)) => 4.4,
            _ => 0.0,
        };
        b.v.lin += Vec3::X * share * k;
    }
}

/// Whether somebody who isn't told what to do would rather not throw from here: he would be over it before the ball is gone.
/// (Now and then somebody has lost track of where that is.)
pub fn knows(m: &Man, p: &Play) -> bool {
    if p.drill != MATCH || p.passed != 0 {
        return p.passed != 0;
    }
    let left = p.line - m.com.x;
    let over = left < 0.25 + 0.16 * m.vel.x.max(0.0);
    let slips = Rng::stream(((p.seed as u64) << 16) ^ p.count as u64, "past it").f32() > 0.62 + 0.40 * m.a.live[AWARENESS] / 99.0;
    over && !slips
}

/// A throw has just left the hand of `m`: a flag if it may not have.
pub fn watches(m: &Man, pig: &mut Pig, p: &mut Play) {
    if p.drill != MATCH || p.kick != 0 || m.a.team != 0 || pig.b.state == HELD {
        return;
    }
    if pig.v.lin.x < 0.0 && (p.passed != 0 || m.com.x > p.line + PAST) {
        // Backwards he may throw it from anywhere, and it is anybody's if nobody has it.
        pig.b.live = 1;
        return;
    }
    if (p.passed != 0 || m.com.x > p.line + PAST) && p.flag == 0 {
        craft::flag(p, craft::FORWARD, m.com.x, crate::grip::id(m.e));
    }
    p.passed += 1;
}
