//! Seven against seven: who plays where, the plays, downs and points, and what everyone who isn't a runner or a
//! receiver has in mind.
//!
//! Whoever has the ball always goes the same way (+x) and is team 0; which club that is changes ([`Play::club`]). So
//! when the ball changes hands the field turns round, and everything else stays as it is.

use crate::body::top_speed;
use crate::cast::Cast;
use crate::wear::HOLDS;
use crate::flight::{self, LOOSE, THROWN};
use crate::grip::id;
use crate::mind::{self, Order, ahead_of};
use crate::play::{FRESH, FUMBLE, OVER, SET, INCOMPLETE, INTERCEPTED, LIVE, Man, NO_TIME, OUT, Pig, Play, TACKLED, WIDE};
use crate::traits::{self, BLOCKING, Job, RUSH, Row, VISION};
use crate::{Athlete, DOWN, UP, cover, craft, fight, kicks};
use glam::{Quat, Vec3};
use russet_core::components::Rng;
use russet_core::muscle::level;

pub const YARD: f32 = 0.9144;
/// From the middle of the field to a goal line, and to the end of it.
pub const GOAL: f32 = 50.0 * YARD;
pub const END: f32 = 60.0 * YARD;
/// Where a drive begins that nothing else decides.
pub(crate) const FROM: f32 = -25.0 * YARD;
/// A quarter, in seconds.
pub const QUARTER: f32 = 300.0;
/// Time outs a team has in a match.
pub const OUTS: u32 = 2;
/// How long they may stand there before the ball is snapped for them (s).
pub const SNAPS: f32 = 25.0;

// More ways for a play to end (after those in `play`).
pub const TOUCHDOWN: u32 = 8;
pub const SAFETY: u32 = 9;
pub const RETURNED: u32 = 10;

// Who is who on the field, by slot.
pub const RUNNER: u32 = 4;
const BLOCKERS: [u32; 2] = [5, 6];
pub const COVERS: [u32; 3] = [7, 8, 9];
pub const BACKER: u32 = 10;
pub const DEEP: u32 = 11;
pub const RUSHERS: [u32; 2] = [12, 13];

/// A way to run: places from where it starts, so far downfield and so far towards the middle (m).
pub(crate) type Route = &'static [[f32; 2]];

/// The plays: what they are called, and where these go: the wide one on the side of the slot, the wide one on the
/// other side, the slot, the runner.
pub const PLAYS: [(&str, [Route; 4]); 8] = [
    ("FOUR VERTS", [&[[42.0, 0.0]], &[[42.0, 0.0]], &[[42.0, 1.5]], &[[3.0, -5.0], [4.0, -6.0]]]),
    ("SLANTS", [&[[3.0, 0.0], [15.0, 10.0]], &[[3.0, 0.0], [15.0, 10.0]], &[[2.5, 0.0], [3.5, -8.0]], &[[-0.4, -2.6], [4.6, -2.2]]]),
    ("CURLS", [&[[11.5, 0.0], [9.0, 1.2]], &[[11.5, 0.0], [9.0, 1.2]], &[[7.0, 0.0], [5.4, 0.8]], &[[1.5, -7.0]]]),
    ("FLOOD", [&[[42.0, 0.0]], &[[12.0, 0.0], [32.0, 12.0]], &[[9.0, 0.0], [10.5, -11.0]], &[[2.0, -9.0], [3.0, -12.0]]]),
    ("MESH", [&[[13.0, 0.0], [28.0, 10.0]], &[[2.5, 1.0], [4.0, 24.0]], &[[4.0, 1.0], [5.5, 19.0]], &[[1.0, -7.0]]]),
    ("CORNERS", [&[[6.0, 0.0], [4.8, 0.8]], &[[13.0, 0.0], [13.8, 14.0]], &[[11.0, 0.0], [27.0, -11.0]], &[[-0.4, -2.6], [3.8, -1.8]]]),
    ("OUTS", [&[[8.5, 0.0], [9.2, -8.0]], &[[8.5, 0.0], [9.2, -8.0]], &[[11.0, 0.0], [32.0, 6.0]], &[[-0.4, -2.6], [4.0, -2.4]]]),
    ("SCREEN", [&[[24.0, 3.0]], &[[24.0, 0.0]], &[[9.0, 4.0]], &[[-1.6, -6.0], [-1.0, -9.0]]]),
];

/// Which of them the passer looks at first, play by play.
pub const FIRST: [usize; 8] = [2, 0, 0, 2, 2, 2, 0, 3];

/// A place in the lineup.
pub struct Place {
    pub slot: u32,
    pub team: u32,
    pub job: Job,
    /// Which place of its club's it is: those who attack from 0 on, those who defend from [`HOLDS`] on, then whoever is only
    /// there for some plays ([`crate::league::SHEET`]).
    pub which: usize,
    pub at: Vec3,
    pub path: Vec<[f32; 2]>,
    /// Whom it covers (slot), and what else it is there for ([`cover`]).
    pub marks: Option<u32>,
    pub duty: u32,
    pub zone: [f32; 3],
}

/// The ball belongs to club `club` now, at `spot`: four tries for ten yards.
pub(crate) fn series(p: &mut Play, club: u32, spot: f32) {
    let spot = spot.clamp(-GOAL + YARD, GOAL - YARD);
    (p.then_club, p.then_spot, p.then_down, p.then_first) = (club, spot, 1, (spot + 10.0 * YARD).min(GOAL));
    (p.then_kick, p.then_try) = (0, 0);
}

/// What everybody is drawn from in the first match of a scene with this seed ([`kick_off`]).
pub fn lots(scene: u64) -> u32 {
    Rng::stream(scene, "margins").next_u64() as u32
}

/// A new match.
pub fn kick_off(p: &mut Play, rng: &mut Rng) {
    (p.score, p.quarter, p.left, p.over) = ([0; 2], 1, long(p), 0);
    p.seed = rng.next_u64() as u32;
    p.opened = (rng.next_u64() >> 63) as u32;
    // (`opened`: who has it first. The others kick it to them.)
    kicks::next(p, 1 - p.opened, kicks::KICKS_FROM);
    (p.outs, p.runs) = ([OUTS; 2], 0);
    p.matches += 1;
}

/// The next play of a match: what the last one came to, and who lines up where.
pub fn line_up(p: &mut Play, rng: &mut Rng) -> Vec<Place> {
    if p.matches == 0 || p.over != 0 {
        kick_off(p, rng);
    }
    (p.club, p.line, p.down, p.first) = (p.then_club, p.then_spot, p.then_down, p.then_first);
    p.side = (p.club != p.mine) as u32;
    p.start = p.line;
    p.called = 0;
    let asked = kicks::wanted(p);
    let free = p.wants == 0;
    kicks::decide(p, rng);
    owes(p, free);
    crate::bring::choose(p);
    p.ran = 0;
    p.call = (rng.next_u64() % PLAYS.len() as u64) as u32;
    // The slot stands on the right or on the left.
    p.flip = (rng.next_u64() >> 63) as u32;
    p.cover = cover::pick(p, rng);
    (p.keeps, p.given, p.caller) = (0, 0, 0);
    (p.stage, p.staged, p.faked, p.moved) = (0, 0.0, 0, 0);
    if p.kick != 0 {
        // (Nobody is to take it for a run.)
        p.call = if p.eleven != 0 { crate::eleven::THROWS } else { 0 };
        return kicks::line_up(p, rng);
    }
    if p.eleven != 0 {
        p.call = crate::eleven::choose(p, rng);
        p.call = asked.map_or(p.call, |k| crate::books::nth(p, k));
        return crate::eleven::line_up(p);
    }
    p.call = asked.unwrap_or(p.call);
    let x = p.line;
    let mut out = Vec::new();
    let mut add = |slot: u32, team: u32, job: Job, which: usize, at: [f32; 2], marks: Option<u32>| out.push(Place { slot, team, job, which, at: Vec3::new((x + at[0]).min(END - 1.5), 0.0, at[1]), path: Vec::new(), marks, duty: cover::MAN, zone: [0.0; 3] });
    let s = if p.flip == 0 { 1.0 } else { -1.0 };
    let wide = [rng.range(13.5, 17.0), rng.range(13.5, 17.0)];
    let zs = [-wide[0], wide[1], s * rng.range(6.0, 7.5), -s * 1.9];
    add(0, 0, Job::Passer, 3, [-5.0, 0.0], None);
    for k in 0..3u32 {
        add(1 + k, 0, Job::Receiver, 6 - k as usize, [if k == 2 { -1.6 } else { -0.7 }, zs[k as usize]], None);
    }
    add(RUNNER, 0, Job::Runner, 2, [-4.6, zs[3]], None);
    add(BLOCKERS[0], 0, Job::Blocker, 0, [-0.8, -1.05], None);
    add(BLOCKERS[1], 0, Job::Blocker, 1, [-0.8, 1.05], None);
    // Now and then they play right up on them.
    let press = rng.f32() < if matches!(p.cover, cover::MAN_FREE | cover::BLITZ) { 0.10 + 0.50 * p.likes(1 - p.club.min(1))[crate::cast::PRESS] } else { 0.0 };
    for k in 0..3u32 {
        let off = if press { rng.range(1.6, 2.2) } else { rng.range(4.0, 6.5) };
        add(COVERS[k as usize], 1, Job::Cover, HOLDS + 6 - k as usize, [off, zs[k as usize] * 0.96], Some(1 + k));
    }
    // Now and then the one in the middle comes too.
    let blitz = p.cover == cover::BLITZ;
    add(BACKER, 1, if blitz { Job::Rusher } else { Job::Backer }, HOLDS + 2, [if blitz { 2.5 } else { 5.0 }, zs[3] * 0.8], Some(RUNNER));
    add(DEEP, 1, Job::Deep, HOLDS + 3, [rng.range(12.0, 15.0), s * 2.0], None);
    add(RUSHERS[0], 1, Job::Rusher, HOLDS, [0.95, -1.5], None);
    add(RUSHERS[1], 1, Job::Rusher, HOLDS + 1, [0.95, 1.5], None);
    cover::assign(p, &mut out);
    routes(p, &mut out);
    out
}

/// Writes the routes of the play that is called into the places.
fn routes(p: &Play, out: &mut [Place]) {
    for l in out.iter_mut().filter(|l| (1..=RUNNER).contains(&l.slot)) {
        l.path = route(p, l.slot, l.at);
    }
}

/// What the play that is called is called.
pub fn name(p: &Play) -> &'static str {
    if p.kick != 0 {
        return kicks::name(p);
    }
    if p.eleven != 0 { crate::eleven::called(p).name } else { PLAYS[p.call as usize % PLAYS.len()].0 }
}

/// Whom a pass may go to.
pub fn eligible(slot: u32) -> bool {
    (1..=RUNNER).contains(&slot) || slot == crate::eleven::TIGHT
}

/// Where the one in `slot`, who starts at `from`, runs.
pub fn route(p: &Play, slot: u32, from: Vec3) -> Vec<[f32; 2]> {
    let near = if p.flip == 0 { 2 } else { 1 };
    let k = match slot {
        RUNNER => 3,
        3 => 2,
        s if s == near => 0,
        _ => 1,
    };
    path(p, PLAYS[p.call as usize % PLAYS.len()].1[k], from, slot == RUNNER)
}

/// A way to run, from the table to the field.
pub(crate) fn path(p: &Play, to: Route, from: Vec3, runner: bool) -> Vec<[f32; 2]> {
    let inside = -from.z.signum();
    let (wide, deep) = (WIDE - 1.3, END - 1.6);
    let mut way: Vec<[f32; 2]> = to.iter().map(|q| [(p.line + q[0]).min(deep), (from.z + inside * q[1]).clamp(-wide, wide)]).collect();
    // What doesn't come back goes on the same way for as long as there is field (a runner only a little further).
    let n = to.len();
    let before = if n > 1 { to[n - 2] } else { [from.x - p.line, 0.0] };
    let leg = [to[n - 1][0] - before[0], inside * (to[n - 1][1] - before[1])];
    let long = (leg[0] * leg[0] + leg[1] * leg[1]).sqrt();
    if leg[0] >= -0.4 && long > 0.5 {
        let end = way[n - 1];
        let mut far = if runner { 8.0f32 } else { 90.0 };
        for (at, by, lo, hi) in [(end[0], leg[0] / long, -deep, deep), (end[1], leg[1] / long, -wide, wide)] {
            if by.abs() > 1e-3 {
                far = far.min(((if by > 0.0 { hi } else { lo }) - at) / by);
            }
        }
        way[n - 1] = [end[0] + leg[0] / long * far.max(0.0), end[1] + leg[1] / long * far.max(0.0)];
    }
    way
}

/// The next play or the one before, while they stand there.
pub fn call(men: &mut [Man], p: &mut Play, by: i32) {
    if kicks::another(p, by) {
        return;
    }
    if p.eleven != 0 {
        return crate::eleven::call(men, p, by);
    }
    p.call = (p.call as i32 + by).rem_euclid(PLAYS.len() as i32) as u32;
    for m in men.iter_mut().filter(|m| (1..=RUNNER).contains(&m.a.slot)) {
        let way = route(p, m.a.slot, m.com);
        m.a.places = way.len() as u32;
        m.a.path[..way.len()].copy_from_slice(&way);
    }
}

/// Whether the person has to call this one: then nobody lines up before they have, and a kick is only what the coach says.
/// `free`: nothing has been asked for yet.
fn owes(p: &mut Play, free: bool) {
    (p.talks, p.hint) = (0, 0);
    if !free || p.auto != 0 || p.then_kick != 0 || p.chooses & (1 << p.side.min(1)) == 0 || p.side != 0 && (p.kick != 0 || p.eleven == 0) {
        return;
    }
    p.talks = 1;
    if p.kick != 0 {
        kicks::hints(p);
    }
}

/// They still wait for the person's call: until there is nobody to wait for any more.
pub fn waits(p: &mut Play) {
    let goes = p.phase == SET && p.side != 0 && !crate::pace::holds_on(p);
    if p.phase != SET || p.auto != 0 || p.chooses & (1 << p.side.min(1)) == 0 || goes {
        p.talks = 0;
        if p.phase == SET && p.hint != 0 {
            p.wants = 1 + kicks::number(p, p.hint);
        }
    }
}

/// [`Play::asks`]: this call (as [`kicks::call`] counts them), turned round, or what those who defend play.
pub fn asks(k: u32, flip: bool, defends: bool) -> u32 {
    k + 1 | (flip as u32) << 8 | (defends as u32) << 9
}

/// Does what [`Play::asks`] says, if there is still time for it.
pub fn picked(men: &mut [Man], p: &mut Play) {
    let a = std::mem::take(&mut p.asks);
    let (k, flip, defends) = ((a & 255).saturating_sub(1), a >> 8 & 1, a >> 9 & 1 != 0);
    if p.phase != crate::play::SET || p.drill != crate::play::MATCH || a == 0 {
        return;
    }
    p.talks = 0;
    if p.then_kick != 0 || defends && p.kick == kicks::PUNT {
        return crate::bring::picked(men, p, k, defends);
    }
    if defends {
        if p.eleven != 0 && p.kick == 0 && k < cover::CALLS.len() as u32 {
            p.cover = k;
            crate::eleven::call(men, p, 0);
        }
        return;
    }
    if k < kicks::calls(p) {
        p.flip = (p.flip ^ if p.eleven != 0 && p.kick == 0 { flip } else { 0 }) & 1;
        call(men, p, k as i32 - kicks::call(p) as i32);
    }
}

/// Whether whoever has place `which` in a club's squad is left-handed.
pub fn lefty(p: &Play, cast: Option<&Cast>, club: usize, which: usize) -> bool {
    cast.map_or_else(|| crate::cast::lefty(p.seed.wrapping_mul(128) ^ (club as u32) << 6 ^ which as u32), |c| c.one(club, which).left != 0)
}

/// What a player of a club is like: the same all through a match, whatever they play. In a league they are who they are.
pub fn drawn(p: &Play, cast: Option<&Cast>, club: u32, which: usize, full: bool) -> (bool, Row, Row) {
    if let Some(c) = cast {
        let o = c.one(club as usize, which);
        return (o.woman != 0, o.top, o.gap);
    }
    // (Another club has other players, whichever side it is on.)
    let k = club.min(1) as usize;
    let whose = (p.clubs[k] ^ crate::stage::FIRST[k]) as u64;
    let mut rng = Rng::stream((whose << 40) | ((p.seed as u64) << 8) | (club as u64) << if full { 7 } else { 4 } | which as u64, "roster");
    let woman = rng.next_u64() >> 63 == 1;
    if full {
        let (top, gap) = traits::draw_for(&mut rng, woman, crate::league::SHEET[which % crate::wear::MOST].jobs());
        return (woman, top, gap);
    }
    let (attack, defend) = [(Job::Blocker, Job::Rusher), (Job::Blocker, Job::Rusher), (Job::Runner, Job::Backer), (Job::Passer, Job::Deep), (Job::Receiver, Job::Cover), (Job::Receiver, Job::Cover), (Job::Receiver, Job::Cover), (Job::Blocker, Job::Rusher), (Job::Blocker, Job::Rusher), (Job::Blocker, Job::Backer), (Job::Receiver, Job::Deep)][which % 11];
    let (top, gap) = traits::draw_for(&mut rng, woman, &[attack, defend]);
    (woman, top, gap)
}

/// The play is over, with whoever had the ball at `at`: points, downs, and whose ball it is next.
pub fn whistle(p: &mut Play, at: f32) {
    let (us, them) = (p.club, 1 - p.club.min(1));
    p.news = 0;
    if p.flag != 0 && p.tries == 0 && craft::settle(p, at) {
        p.news = FLAGGED;
        p.runs = 0;
        if p.left <= 0.0 {
            quarter(p);
        }
        return;
    }
    if kicks::settle(p, at) {
        p.runs = 0;
        // (A try is still to come, whatever the clock says.)
        if p.left <= 0.0 && p.then_try == 0 {
            quarter(p);
        }
        return;
    }
    match p.result {
        INTERCEPTED => series(p, them, if at > GOAL { FROM } else { -at }),
        FUMBLE if p.got == 1 => series(p, them, -at),
        _ => {
            let at = if p.result == INCOMPLETE { p.line } else { at };
            if at >= p.first {
                series(p, us, at);
                p.news = NEW_SET;
            } else if p.down >= 4 {
                series(p, them, -at);
                p.news = STOPPED;
            } else {
                (p.then_club, p.then_spot, p.then_down, p.then_first) = (us, at.max(-GOAL + 0.5 * YARD), p.down + 1, p.first);
            }
        }
    }
    // (It runs on after a tackle in the field, and stands until the next snap after everything else.)
    // (With a clock like in a stadium also after somebody went out, unless a half is nearly over.)
    let stays = matches!(p.result, TACKLED | FUMBLE | NO_TIME) || p.result == OUT && p.pace() != 0 && !crate::pace::late(p);
    p.runs = (stays && p.then_club == p.club) as u32;
    if p.left <= 0.0 {
        quarter(p);
    }
}

/// How long a quarter of this match is.
pub fn long(p: &Play) -> f32 {
    if p.long > 0.0 { p.long } else { QUARTER }
}

/// The clock is out: another quarter, or the match is over.
pub(crate) fn quarter(p: &mut Play) {
    p.runs = 0;
    p.quarter += 1;
    p.left = long(p);
    if p.quarter == 3 {
        // (Whoever had it first kicks it to the others.)
        kicks::next(p, p.opened, kicks::KICKS_FROM);
    } else if p.quarter > 4 {
        (p.quarter, p.left, p.over) = (4, 0.0, 1);
    }
}

/// What else there is to say about a play: a new set of downs, or stopped on the fourth.
pub const NEW_SET: u32 = 1;
pub const STOPPED: u32 = 2;
/// Pass interference, and it stands.
pub const FLAGGED: u32 = 3;

/// Whether the clock runs just now.
pub fn ticks(p: &Play) -> bool {
    // (Not for a try, and at a kick off only once somebody of theirs has it.)
    let live = p.phase == LIVE && p.tries == 0 && (!kicks::off(p) || p.fielded != 0 || p.hands_on != 0);
    p.over == 0 && (live || p.runs != 0)
}

/// The clock while the ball is dead: time outs, and quarters that end between two plays. `asks`: the person wants one.
pub fn between(p: &mut Play, asks: bool) {
    if p.phase == LIVE || p.over != 0 || p.runs == 0 {
        return;
    }
    for club in 0..2u32 {
        let k = club as usize;
        // Whoever nobody plays for thinks of it near the end of a half, if time is what they need.
        let behind = p.score[k] <= p.score[1 - k];
        let needs = p.left < 60.0 && p.phase == OVER && p.clock > 0.6 && (p.quarter == 4 && behind || p.quarter == 2 && p.then_club == club && p.then_spot > -10.0 * YARD);
        if p.outs[k] > 0 && if club == p.mine && p.auto == 0 && p.coached & crate::play::TIMES == 0 { asks } else { needs } {
            p.outs[k] -= 1;
            (p.called, p.runs) = (club + 1, 0);
            return;
        }
    }
    if p.left <= 0.0 {
        quarter(p);
        if p.over != 0 {
            (p.phase, p.clock) = (OVER, 0.01);
        } else if p.phase == SET {
            p.phase = FRESH;
        }
    }
}

/// Held up and going nowhere: that is as far as he gets. (`stuck`: for how long, s.)
pub fn stood_up(m: &Man, stuck: &mut f32, dt: f32) -> bool {
    let pace = level(m.vel).length();
    // (Or lying across a heap, neither up nor down.)
    let on = m.a.mode == UP && m.n.held > 0.0 || matches!(m.a.mode, crate::LEAP | crate::FALL);
    // (Pushed along by a heap it takes longer, but that is no way to get anywhere either.)
    *stuck = if on && pace < 1.2 { *stuck + dt } else if on && pace < 2.2 { *stuck + 0.45 * dt } else { (*stuck - 0.5 * dt).max(0.0) };
    *stuck > 1.4
}

/// How the play ends because of where whoever has the ball is, if it does.
pub fn ends(m: &Man, p: &mut Play) -> Option<u32> {
    let x = m.com.x;
    let down = crate::play::is_down(m);
    if p.lost != 0 && (down || m.out) && !(m.a.team == 0 && x < -GOAL) {
        // Whoever picked it up is down with it.
        p.got = m.a.team;
        return Some(FUMBLE);
    }
    match m.a.team {
        0 if x > GOAL => Some(TOUCHDOWN),
        0 if down && x < -GOAL => Some(SAFETY),
        1 if x < -GOAL => Some(RETURNED),
        0 if down => Some(TACKLED),
        _ if down => Some(INTERCEPTED),
        t if m.out || crate::lines::over(m.com, true) > 1.0 => Some(if t == 0 { OUT } else { INTERCEPTED }),
        _ => None,
    }
}

// What they have in mind.

/// What somebody in a match does of their own accord; `None`: what they would do in a drill.
pub fn think(men: &mut [Man], i: usize, pig: &Pig, p: &Play, rng: &mut Rng, dt: f32) -> Option<Order> {
    let m = &men[i];
    let (team, job) = (m.a.team, m.a.job);
    if m.a.carries != 0 {
        return Some(if job == Job::Passer as u32 && m.com.x < p.line + 0.3 && p.passed == 0 { pocket(men, i, p, rng) } else { run(men, i, rng) });
    }
    if pig.b.state == THROWN && pig.b.dead == 0 {
        return in_the_air(men, i, pig, p, rng);
    }
    if pig.b.state == LOOSE && pig.b.dead == 0 && men.iter().filter(|x| x.a.team == team && x.a.mode != DOWN && x.com.distance(pig.t.pos) < m.com.distance(pig.t.pos)).count() < 2 {
        return None;
    }
    let carrier = men.iter().position(|x| x.a.carries != 0);
    if let Some(c) = carrier.filter(|c| men[*c].a.team == team && men[*c].com.x > p.line + 0.3 || team == 1 && men[*c].a.team == 1) {
        return Some(clears(men, i, c));
    }
    match job {
        j if j == Job::Blocker as u32 => Some(protect(men, i, carrier, p)),
        j if j == Job::Rusher as u32 => match carrier {
            Some(c) if men[c].com.x < p.line + 0.3 => Some(rush(men, i, c, rng, dt)),
            _ => None,
        },
        // (While he has it behind the line. After that everybody goes after him.)
        _ if team == 1 && carrier.is_some_and(|c| men[c].com.x < p.line + 0.3) => Some(cover::stays(men, i, p)),
        // (The passer, once it is thrown.)
        j if j == Job::Passer as u32 && team == 0 => Some(Order::default()),
        _ => None,
    }
}

/// The nearest of the other team who are on their feet: how far, and who.
pub(crate) fn foes(men: &[Man], team: u32, at: Vec3) -> Option<(f32, usize)> {
    men.iter().enumerate().filter(|(_, x)| x.a.team != team && x.a.mode != DOWN).map(|(k, x)| (level(x.com - at).length(), k)).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// In the pocket: back, away from whoever comes, a look at everyone, and to the one it is worth it.
pub(crate) fn pocket(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng) -> Order {
    let (o, flees) = looks(men, i, p, rng);
    if flees {
        // Nobody free, and no time left: out of there.
        return Order { cut: Vec3::ZERO, ..run(men, i, rng) };
    }
    o
}

/// Whom the passer would throw to now, and how good that looks.
pub(crate) fn best<'a>(men: &'a [Man], i: usize, p: &Play) -> Option<(&'a Man, f32)> {
    let m = &men[i];
    // What each of them is worth: room when it comes down, a free way there, and how far it gets them.
    let need = p.first - p.line;
    // (Far down the field it has to be a good look, unless there is no other way to get as far as they need.)
    let deep = if p.down >= 3 && need > 11.0 { 0.03 } else { 0.11 };
    let worth = |r: &Man| {
        let mut q = ahead_of(r, 0.8);
        let mut t = 0.8;
        for _ in 0..2 {
            t = flight::time(&m.a, level(q - m.com).length(), 0.55) + crate::play::wind_up(&m.a);
            q = ahead_of(r, t);
        }
        let far = level(q - m.com);
        let long = far.length().max(1.0);
        let (mut room, mut lane) = (6.0f32, 3.0f32);
        for d in men.iter().filter(|x| x.a.team == 1 && x.a.mode != DOWN) {
            // Whoever runs with him is about as near then as now; the others get as far as their legs take them.
            let there = if d.a.mark == id(r.e) { level(d.com - r.com).length() - 0.25 } else { level(level(q) - d.com - d.vel * 0.35).length() - 0.55 * top_speed(&d.a) * (t - 0.48).max(0.0) };
            room = room.min(there);
            let along = (level(d.com - m.com).dot(far) / long).clamp(0.0, long);
            if along > 1.0 && along < 0.75 * long {
                lane = lane.min((level(d.com - m.com) - far * (along / long)).length());
            }
        }
        let gain = q.x - p.line;
        // (Next to the line only for those who will have it in time.)
        let out = q.z.abs() > WIDE - 0.45 - 2.5 * crate::grip::takes(&r.a, 0.0).min(0.6) || q.x > END - 0.8 || long > 0.080 * flight::arm(&m.a).powi(2);
        let good = room.clamp(-0.5, 3.4) + 0.5 * lane.min(1.6) + (0.05 * gain).clamp(-0.6, 0.6) - 0.055 * (long - 15.0).max(0.0) - deep * (gain - 14.0).max(0.0) + if gain >= need && p.down >= 3 { 0.7 } else { 0.0 } + if p.clock < 2.6 && crate::eleven::first(p, r.a.slot) { 0.35 } else { 0.0 };
        if out { -9.0 } else { good }
    };
    men.iter().filter(|x| x.a.team == 0 && crate::design::catches(p, x.a.slot) && x.a.places > 0 && x.a.mode == UP && !x.is(id(m.e))).map(|r| (r, worth(r))).max_by(|a, b| a.1.total_cmp(&b.1))
}

/// That, and whether it is time to run.
fn looks(men: &[Man], i: usize, p: &Play, rng: &mut Rng) -> (Order, bool) {
    let m = &men[i];
    let mut o = Order { face: Vec3::X, holds: true, ..Default::default() };
    let near = foes(men, 0, m.com);
    let danger = near.map_or(9.0, |x| x.0);
    if m.a.throws >= 0.0 {
        if let Some(r) = men.iter().find(|x| x.is(m.a.target)) {
            o.face = level(ahead_of(r, 0.7) - m.com);
            // Steps into it, unless somebody is right there.
            let to = o.face.normalize_or(Vec3::X);
            let crowded = near.is_some_and(|(far, k)| far < 1.5 && level(men[k].com - m.com).dot(to) > 0.0);
            o.go = to * if crowded { -0.4 } else { 1.6 };
        }
        return (o, false);
    }
    // Back to seven metres, then sideways out of the way of who is nearest.
    let back = p.line - 7.0;
    o.go = Vec3::new((back - m.com.x).clamp(-3.2, 0.8), 0.0, (-m.com.z * 0.4).clamp(-1.0, 1.0));
    if let Some((far, k)) = near.filter(|x| x.0 < 3.2) {
        let away = level(m.com - men[k].com).normalize_or(Vec3::NEG_X);
        o.go = Vec3::new(away.x * 0.5 + 0.3, 0.0, away.z).normalize_or(Vec3::Z) * (2.0 + 1.3 * (3.2 - far));
        o.sprint = far < 2.0;
    }
    let sees = m.a.live[VISION] / 99.0;
    let best = best(men, i, p);
    let Some((r, good)) = best else { return (o, false) };
    // It takes less the longer he waits and the nearer they are.
    let lead = crate::play::wind_up(&m.a);
    // (Where they will be once his arm comes through.)
    let soon = men.iter().filter(|x| x.a.team == 1 && x.a.mode != DOWN).map(|x| {
        let d = level(x.com - m.com);
        d.length() - ((m.vel - x.vel).dot(d.normalize_or(Vec3::X))).max(0.0) * (lead + 0.1)
    }).fold(9.0, f32::min);
    // (Behind a line that blocks for a run there is no time.)
    // (In a drawn play from when he has it.)
    let (clock, more) = crate::design::of(p).map_or((p.clock, 0.0), |d| crate::design::has_had(p, d));
    let hurry = if crate::eleven::meets(p) || p.keeps == crate::eleven::PULLS && crate::eleven::called(p).kind == crate::eleven::Kind::Rpo { 1.7 } else { more } + (clock - 1.6 - 0.4 * m.a.plan).max(0.0) * 0.9 + (3.0 - soon).clamp(0.0, 3.0) * 0.95;
    // (Never just anywhere; and with hands on him already, only those who can still do something with it.)
    let enough = (4.6 - 0.9 * m.a.plan - hurry).max(1.5 + 0.7 * sees);
    let able = m.n.held < 0.5 + flight::cool(&m.a);
    if clock > 1.15 - 0.3 * sees && good > enough && able && r.a.places > 0 && !crate::brink::knows(m, p) {
        let far = level(ahead_of(r, 0.6) - m.com).length();
        // Hard into small windows, soft over the top of them.
        let zip = (0.95 - 0.028 * far + 0.12 * (3.0 - good.min(3.0)) + (rng.f32() - 0.5) * 0.5 * (1.0 - sees)).clamp(0.0, 1.0);
        o.throw = Some((id(r.e), zip, [0.0; 2]));
        o.face = level(ahead_of(r, lead) - m.com);
    } else if (clock > 3.0 && danger < 3.0 || clock > 5.5) && good < enough - 0.4 {
        return (o, true);
    }
    (o, false)
}

/// With the ball under the arm: where there is the most room on the way.
fn run(men: &mut [Man], i: usize, rng: &mut Rng) -> Order {
    let m = &men[i];
    let ahead = if m.a.team == 0 { Vec3::X } else { Vec3::NEG_X };
    let pace = top_speed(&m.a);
    let sees = 0.5 + 0.5 * m.a.live[VISION] / 99.0;
    let mut best = (f32::MIN, ahead);
    for k in -5i32..=5 {
        let way = Quat::from_axis_angle(Vec3::Y, k as f32 * 0.27) * ahead;
        let mut worth = 3.4 * way.dot(ahead) + 0.6 * way.dot(level(m.vel) / pace);
        // Somebody of ours in between makes a way through.
        for x in men.iter().filter(|x| x.a.team != m.a.team && x.a.mode != DOWN) {
            let d = level(x.com - m.com);
            let far = d.length();
            if far > 14.0 {
                continue;
            }
            let mut nearest = 9.0f32;
            for t in [0.25, 0.5, 0.8, 1.2] {
                // (They come for him.)
                let them = d + level(x.vel) * t * 0.6;
                nearest = nearest.min((them - way * pace * t).length() - 1.6 * t * (1.0 - 0.5 * sees));
            }
            let blocked = men.iter().any(|b| b.a.team == m.a.team && !b.is(id(m.e)) && level(b.com - x.com).length() < 1.3);
            worth -= (2.6 - nearest).clamp(0.0, 2.6) * if blocked { 0.35 } else { 1.0 } * (14.0 - far) / 11.0;
        }
        let z = m.com.z + way.z * 6.0;
        worth -= (z.abs() - (WIDE - 2.0)).max(0.0) * 0.8;
        if worth > best.0 {
            best = (worth, way);
        }
    }
    // (What he does with whoever is right there is the same as in a drill.)
    let mut o = mind::run(men, i, rng);
    let near = foes(men, men[i].a.team, men[i].com).map_or(9.0, |x| x.0);
    let own = o.go.normalize_or(ahead);
    o.go = (best.1 * if near < 3.0 { 1.0 } else { 3.0 } + own).normalize_or(ahead) * pace;
    o
}

/// The ball is on its way: who goes for it, and what the others do.
fn in_the_air(men: &mut [Man], i: usize, pig: &Pig, p: &Play, rng: &mut Rng) -> Option<Order> {
    let m = &men[i];
    let pace = top_speed(&m.a);
    let mine = pig.b.to == id(m.e);
    if m.a.team == 1 && !mine {
        return cover::in_the_air(men, i, pig, p, rng);
    }
    let near = |far: f32| level(m.com - pig.t.pos).length() < far;
    // (Off somebody's hands it is anybody's: all go who can still get there.)
    let up_for_grabs = pig.b.touched > 0 && (near(5.0) || near(12.0) && fight::soonest(m, pig).is_some());
    if mine || up_for_grabs || m.a.job != Job::Passer as u32 && helps(men, i, pig) {
        return Some(contest(men, i, pig, pace, None));
    }
    if m.a.team == 0 && m.a.job != Job::Passer as u32 {
        // Towards whoever will have to be blocked for him.
        let aim = level(Vec3::from_array(pig.b.aim));
        let k = foes(men, 0, aim)?.1;
        return Some(if m.a.job == Job::Blocker as u32 { wall(men, i, k, aim, 0.75) } else { return None });
    }
    None
}

/// Whether a pass that is for somebody else is for `i` to go for: the others would have it before him, and `i` gets there
/// before them or with them.
fn helps(men: &[Man], i: usize, pig: &Pig) -> bool {
    let m = &men[i];
    let (down, left) = flight::down(pig.t.pos, pig.v.lin, flight::CHEST_HIGH);
    if m.a.mode != UP || left > 1.3 || level(down - m.com).length() > 9.0 {
        return false;
    }
    let Some(mine) = fight::soonest(m, pig) else { return false };
    let his = men.iter().find(|x| x.is(pig.b.to)).and_then(|x| fight::soonest(x, pig)).unwrap_or(9.0);
    fight::first(men, m.a.team, pig).is_some_and(|(t, _)| his > t + 0.12 && mine < t + 0.15) || his > left + 0.5
}

/// Under the ball, with whoever else wants it: up for it at its highest, hands in first, and if it can't be had, off
/// its way with it.
pub(crate) fn contest(men: &[Man], i: usize, pig: &Pig, pace: f32, cut: Option<(Vec3, f32)>) -> Order {
    let m = &men[i];
    // Who else is there for it?
    let other = foes(men, m.a.team, m.com).filter(|x| x.0 < 2.2);
    let (mut o, there) = match cut {
        // Those who defend go where they can have it, and are there when it is.
        Some((at, t)) => {
            let to = level(pig.t.pos - m.com);
            let d = at - level(m.com);
            let need = d.length() / t.max(0.10);
            (Order { go: d.normalize_or_zero() * need.min(pace), sprint: need > 0.7 * pace, face: if to.length() < 9.0 || need < 2.0 { to } else { Vec3::ZERO }, ..Default::default() }, false)
        }
        None => {
            let first = fight::first(men, m.a.team, pig).map(|x| x.0);
            let (mut o, there, [t, up, gets]) = mind::in_stride(m, pig, pace, other.map_or(0.0, |x| (1.4 - x.0).clamp(0.0, 1.0)), first);
            // The others have it before that, whatever is done: then nobody is to have it.
            o.swats = first.is_some_and(|f| f < t - 0.22) && t < 0.6;
            if up > gets.min(m.size.stands()) {
                fight::hop(&mut o, fight::goes_up(m, t, up));
            }
            (o, there)
        }
    };
    let (t, up) = mind::apex(m, pig);
    // With somebody at them they go up for whatever is over their heads, running or not; alone, only for what they don't
    // get otherwise.
    let fought = other.is_some_and(|x| x.0 < 1.6);
    if o.hop.is_none() && up > if fought { m.size.stands() - 0.18 } else { m.size.stands() } && (fought || !there) {
        fight::hop(&mut o, fight::goes_up(m, t, up));
    }
    // Out of reach of legs: off them.
    if !there && o.hop.is_none() && m.a.plan < 0.90 && let Some(way) = crate::low::dives_for(m, pig) {
        o.dive = way;
    }
    o.crowd = other.map_or(0.0, |x| 1.6 * (1.8 - x.0).clamp(0.0, 1.0)) + if m.a.team == 1 { 2.1 } else { 0.0 };
    o
}

/// Between `whom` (by number) and `at`, so far of the way, hands on their chest.
pub(crate) fn wall(men: &[Man], i: usize, whom: usize, at: Vec3, share: f32) -> Order {
    let (m, f) = (&men[i], &men[whom]);
    let pace = top_speed(&m.a);
    let from = level(f.com + f.vel * 0.18);
    let d = level(at) - from;
    let long = d.length();
    let stand = from + d.normalize_or(Vec3::NEG_X) * (0.62f32).max((1.0 - share) * long).min(long * 0.6 + 0.3);
    let go = stand - level(m.com);
    let face = level(f.com - m.com);
    let near = face.length() < 1.25;
    Order { go: (go * 5.0 + level(f.vel) * 0.8).clamp_length_max(if near { 0.75 * pace } else { pace }), face, sprint: go.length() > 3.0, low: if near { 0.35 } else { 0.12 }, block: near.then_some(whom), ..Default::default() }
}

/// In front of the passer: each takes the rusher nobody else has, the nearest first.
fn protect(men: &[Man], i: usize, carrier: Option<usize>, p: &Play) -> Order {
    let at = carrier.map_or(Vec3::new(p.line - 6.0, 0.0, 0.0), |c| level(men[c].com));
    let mut rush: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.job == Job::Rusher as u32 && men[*k].a.team == 1 && men[*k].a.mode != DOWN).collect();
    // (By who is nearest to him; those on the same side belong together.)
    rush.sort_by(|a, b| level(men[*a].com - at).length().total_cmp(&level(men[*b].com - at).length()));
    rush.truncate(2);
    let us: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.job == Job::Blocker as u32 && men[*k].a.mode != DOWN).collect();
    let far = |a: usize, b: usize| level(men[a].com - men[b].com).length();
    let whom = match (us.as_slice(), rush.as_slice()) {
        ([a, b], [x, y]) => {
            let straight = far(*a, *x) + far(*b, *y) <= far(*a, *y) + far(*b, *x);
            Some(if (*a == i) == straight { *x } else { *y })
        }
        (_, [x, ..]) => Some(*x),
        _ => None,
    };
    match whom {
        Some(k) => wall(men, i, k, at, 0.80),
        None => Order { go: (at + Vec3::X * 1.8 - level(men[i].com)).clamp_length_max(2.0), face: Vec3::X, ..Default::default() },
    }
}

/// Ahead of whoever has the ball: takes the one of theirs who is nearest to him and not taken yet.
pub(crate) fn clears(men: &[Man], i: usize, c: usize) -> Order {
    let m = &men[i];
    let at = level(men[c].com + men[c].vel * 0.4);
    let mut foes: Vec<usize> = (0..men.len()).filter(|k| men[*k].a.team != m.a.team && men[*k].a.mode != DOWN).collect();
    foes.sort_by(|a, b| level(men[*a].com - at).length().total_cmp(&level(men[*b].com - at).length()));
    let far = |a: usize, k: usize| level(men[a].com - men[k].com).length();
    for k in foes {
        let taken = (0..men.len()).any(|x| x != i && x != c && men[x].a.team == m.a.team && men[x].a.mode == UP && far(x, k) + 0.2 < far(i, k) && far(x, k) < 6.0);
        // (No use running after somebody who is long past.)
        if !taken && far(i, k) < 13.0 {
            return wall(men, i, k, at, 0.70);
        }
    }
    Order { go: level(men[c].vel) * 0.9, sprint: true, ..Default::default() }
}

/// To the passer, by the way round whoever stands in it.
fn rush(men: &mut [Man], i: usize, c: usize, rng: &mut Rng, dt: f32) -> Order {
    let (m, foe) = (&men[i], &men[c]);
    let pace = top_speed(&m.a);
    let to = level(foe.com + foe.vel * 0.25 - m.com);
    let (far, way) = (to.length(), to.normalize_or(Vec3::NEG_X));
    let skill = m.a.live[RUSH] / 99.0;
    if far < 2.4 {
        // There: the same as with any other who has the ball.
        return mind::chase(men, i, c, rng, dt);
    }
    let mut o = Order { go: way * pace, sprint: true, ..Default::default() };
    let block = men.iter().enumerate().filter(|(_, x)| x.a.team == 0 && x.a.job == Job::Blocker as u32 && x.a.mode != DOWN).map(|(k, x)| (level(x.com - m.com), k)).filter(|(d, _)| d.length() < 1.7 && d.dot(way) > 0.1).min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
    if let Some((d, k)) = block {
        // Round the outside, or the inside if he is given it.
        let across = Vec3::new(-way.z, 0.0, way.x);
        let off = d.dot(across);
        let side = if off.abs() > 0.22 { -off.signum() } else if m.com.z > men[c].com.z { across.z.signum() } else { -across.z.signum() };
        o.go = (way * (0.55 + 0.35 * skill) + across * side * 0.95).normalize() * pace;
        o.block = (d.length() < 1.15).then_some(k);
        o.low = 0.25;
        // A quick step past him, more often by those who know how.
        if m.a.wait <= 0.0 && m.a.juke < 0.0 && rng.f32() < dt * (0.25 + 1.5 * skill * skill) {
            o.cut = across * side;
        }
    }
    o
}

/// How hard somebody pushes whoever is in their way (m/s^2).
pub fn shoves(a: &Athlete) -> f32 {
    let k = if a.team == 0 { a.live[BLOCKING] } else { a.live[RUSH] } / 99.0;
    2.0 + 8.0 * k
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Club 1 has the ball on its own 40, second and 6; the play ends like this, so many yards on.
    fn after(result: u32, gain: f32, change: impl Fn(&mut Play)) -> Play {
        let line = -10.0 * YARD;
        let mut p = Play { club: 1, line, start: line, down: 2, first: line + 6.0 * YARD, quarter: 1, left: 60.0, result, ..Default::default() };
        change(&mut p);
        let at = p.line + gain * YARD;
        whistle(&mut p, at);
        p
    }

    fn next(p: &Play) -> (u32, i32, u32, i32) {
        let yards = |x: f32| (x / YARD).round() as i32;
        (p.then_club, yards(p.then_spot), p.then_down, yards(p.then_first - p.then_spot))
    }

    #[test]
    fn four_tries_for_ten_yards() {
        assert_eq!(next(&after(TACKLED, 4.0, |_| ())), (1, -6, 3, 2));
        assert_eq!(next(&after(TACKLED, -5.0, |_| ())), (1, -15, 3, 11));
        assert_eq!(next(&after(INCOMPLETE, 20.0, |_| ())), (1, -10, 3, 6));
        let new = after(OUT, 7.0, |_| ());
        assert_eq!((next(&new), new.news), ((1, -3, 1, 10), NEW_SET));
        // On the fourth, short of it: the others go the other way from there.
        let stopped = after(TACKLED, 5.0, |p| p.down = 4);
        assert_eq!((next(&stopped), stopped.news), ((0, 5, 1, 10), STOPPED));
        // Near the goal it is only as far as the goal.
        assert_eq!(next(&after(TACKLED, 8.0, |p| (p.line, p.first) = (35.0 * YARD, 42.0 * YARD))), (1, 43, 1, 7));
    }

    #[test]
    fn points_and_who_has_it_then() {
        // Six, and the try; whoever scored has it.
        let p = after(TOUCHDOWN, 60.0, |_| ());
        assert_eq!((p.score, p.then_club, p.then_try, p.then_kick), ([0, 6], 1, 1, 0));
        let p = after(RETURNED, -40.0, |_| ());
        assert_eq!((p.score, p.then_club, p.then_try, p.then_kick), ([6, 0], 0, 1, 0));
        // Two, and whoever was caught in there kicks it away from the twenty.
        let p = after(SAFETY, -40.0, |_| ());
        assert_eq!((p.score, p.then_club, p.then_kick, next(&p).1), ([2, 0], 1, kicks::OFF, -30));
        assert_eq!(next(&after(INTERCEPTED, 30.0, |_| ())), (0, -20, 1, 10));
        assert_eq!(next(&after(FUMBLE, 0.0, |p| p.got = 1)), (0, 10, 1, 10));
        assert_eq!(next(&after(FUMBLE, 0.0, |p| p.got = 0)), (1, -10, 3, 6));
    }

    #[test]
    fn four_quarters() {
        let p = after(TACKLED, 2.0, |p| p.left = 0.0);
        assert_eq!((p.quarter, p.left, next(&p)), (2, QUARTER, (1, -8, 3, 4)));
        // After the half whoever didn't begin has it.
        let p = after(TACKLED, 2.0, |p| (p.left, p.quarter, p.opened) = (0.0, 2, 1));
        assert_eq!((p.quarter, p.then_club, p.then_kick), (3, 1, kicks::OFF), "whoever began kicks off");
        let p = after(TACKLED, 2.0, |p| (p.left, p.quarter) = (0.0, 4));
        assert_eq!((p.quarter, p.over), (4, 1));
    }

    #[test]
    fn the_clock_and_time_outs() {
        assert_eq!(after(TACKLED, 2.0, |_| ()).runs, 1, "tackled in the field: it runs on");
        assert_eq!([after(OUT, 2.0, |_| ()).runs, after(INCOMPLETE, 0.0, |_| ()).runs, after(INTERCEPTED, 0.0, |_| ()).runs], [0; 3]);
        let mut p = after(TACKLED, 2.0, |p| (p.outs, p.mine, p.phase) = ([OUTS; 2], 1, OVER));
        between(&mut p, false);
        assert_eq!((p.runs, p.outs), (1, [2, 2]));
        between(&mut p, true);
        assert_eq!((p.runs, p.outs, p.called), (0, [2, 1], 2));
        between(&mut p, true);
        assert_eq!(p.outs, [2, 1], "it stands already");
        // Behind, with the match nearly over: the computer's club takes one by itself.
        let mut p = after(TACKLED, 2.0, |p| (p.outs, p.mine, p.phase, p.quarter, p.left, p.score, p.clock) = ([OUTS; 2], 1, OVER, 4, 30.0, [0, 7], 1.0));
        between(&mut p, false);
        assert_eq!((p.runs, p.outs), (0, [1, 2]));
        // Out while they stand there: another quarter, from the same spot.
        let mut p = after(TACKLED, 2.0, |p| p.phase = SET);
        (p.phase, p.left) = (SET, 0.0);
        between(&mut p, false);
        assert_eq!((p.phase, p.quarter, p.left, next(&p)), (FRESH, 2, QUARTER, (1, -8, 3, 4)));
    }
}
