//! One play forward: what the next play would have come to, worked out in a moment instead of played, with those who would
//! have been on the field for it, as they are now. The clock loses what it would have lost: what goes by between two plays
//! if it runs, and the play itself.

use crate::cast;
use crate::eleven::Kind;
use crate::kicks;
use crate::league::people::Uid;
use crate::league::record::{End, Kick, Snap};
use crate::league::sim::{self, From, Now, Wants};
use crate::pace;
use crate::play::{self, FRESH, LIVE, MATCH, OVER, Play, SET};
use crate::seven::{self, YARD};
use crate::traits::{KICK_ACCURACY, KICK_POWER};
use crate::wear::{self, HOLDS, KICKS, MOST, PLACES, PUNTS, Shop, Size};
use russet_core::components::Rng;
use russet_core::grunge::Parts;
use russet_ecs::World;

/// Whether it can be done just now: any time but in the middle of a play.
pub fn can(p: &Play) -> bool {
    p.drill == MATCH && p.over == 0 && p.matches != 0 && matches!(p.phase, SET | OVER)
}

/// With the fast clock it takes them so long to line up and snap it (s).
const LINES_UP: f32 = 5.5;

/// What goes by until the snap if the clock runs (s).
fn until(p: &Play) -> f32 {
    if p.runs == 0 {
        return 0.0;
    }
    if p.pace() == pace::FAST {
        return (if p.phase == OVER { play::after(p) + LINES_UP } else { LINES_UP } - p.clock).max(0.0);
    }
    if pace::hurries(p) {
        return if p.phase == OVER { 6.0 } else { 3.0 };
    }
    // (A broadcast's clock runs ahead to the last ten seconds, and it is snapped with a few of them left.)
    (p.waits() - if p.pace() == pace::BROADCAST { 5.0 } else { pace::snaps(p).min(14.0) }).max(0.0)
}

/// How long the play itself takes off the clock (s).
fn takes(s: &Snap, rng: &mut Rng) -> f32 {
    match s.kick {
        Kick::Two | Kick::Point => 0.0,
        // (At a kick off only once somebody of theirs has it.)
        Kick::Off | Kick::Onside => if matches!(s.end, End::Back | End::House | End::Ours) { 2.0 + 0.13 * s.yards.max(0) as f32 } else { 0.0 },
        Kick::Goal => 4.0,
        Kick::Punt => 6.0 + 0.12 * s.yards.max(0) as f32,
        Kick::No => {
            let far = if matches!(s.end, End::Incomplete | End::Dropped | End::Wide) { 0.0 } else { 0.11 * s.yards.max(0) as f32 };
            if s.pass { rng.range(4.2, 6.0) + far } else { rng.range(3.4, 5.0) + far }
        }
    }
}

/// What is called already: whatever they stand there for. `looks`: what somebody just looks at among all the plays, by its
/// number there, if they are to pick one.
fn called(p: &Play, looks: Option<u32>) -> Wants {
    let runs = |k: u32| match crate::books::play(k).kind {
        _ if p.eleven == 0 => Wants::Pass,
        Kind::Run | Kind::Read => Wants::Run,
        Kind::Rpo => Wants::Any,
        _ => Wants::Pass,
    };
    if p.phase != SET {
        return Wants::Any;
    }
    if let Some(k) = looks.filter(|_| p.then_kick == 0) {
        let n = crate::books::many(p);
        return match k {
            k if k < n => match runs(crate::books::nth(p, k)) { Wants::Any => Wants::Pass, w => w },
            k if k == n && p.tries == 0 => Wants::Kick(kicks::PUNT),
            _ => Wants::Kick(kicks::GOAL),
        };
    }
    if p.kick != 0 || p.hint != 0 {
        return Wants::Kick(if p.kick != 0 { p.kick } else { p.hint });
    }
    match runs(p.call) {
        // (Then it isn't settled yet; but it is a play and no kick.)
        Wants::Any => if p.count.is_multiple_of(2) { Wants::Run } else { Wants::Pass },
        w => w,
    }
}

/// The next play. `who`: everybody there is of each club, by their number; `looks`: see [`called`]. How the match stands
/// after it, and what it was; no play, if the quarter was over before that.
pub fn plays(w: &World, who: &[Vec<Uid>; 2], looks: Option<u32>) -> Option<(Play, Option<Snap>)> {
    let p = *w.query_ref::<&Play>().next()?;
    can(&p).then(|| one(w, p, who, looks))
}

/// How far [`far`] goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    /// Until somebody begins with the ball anew: the others after this drive, or whoever gets the next kick off.
    Drive,
    /// Until this club has the ball the next time.
    Ball(u32),
    /// Until something large has happened.
    Big,
    End,
}

/// Something that everybody talks about: a touchdown, the ball lost, a safety, a kick blocked or brought all the way
/// back, or twenty yards at once.
pub fn big(s: &Snap) -> bool {
    match s.kick {
        Kick::Point | Kick::Two => false,
        Kick::No => matches!(s.end, End::Touchdown | End::Picked | End::PickSix | End::Lost | End::Safety) || s.yards >= 20 && !matches!(s.end, End::Incomplete | End::Dropped | End::Wide | End::Flag),
        _ => matches!(s.end, End::Blocked | End::House | End::Ours | End::Lost),
    }
}

/// As many plays as it takes to get there: how the match stood after each of them, the last one as it stands then. At the
/// end of the match it is over, wherever that was to go.
pub fn far(w: &World, who: &[Vec<Uid>; 2], to: To) -> Vec<(Play, Option<Snap>)> {
    let Some(mut p) = w.query_ref::<&Play>().next().copied().filter(can) else { return Vec::new() };
    let mut out = Vec::new();
    // (Who has it, whether a kick off comes, and whether somebody has begun anew since.)
    let (mut has, mut off, mut anew) = if p.phase == SET { (p.club, kicks::off(&p), false) } else { (p.then_club, p.then_kick != 0, false) };
    while out.len() < 600 {
        let (mut q, s) = one(w, p, who, None);
        // (Another one each time, whatever it begins from.)
        q.count = q.count.max(p.count + 1);
        out.push((q, s.clone()));
        if q.over != 0 {
            break;
        }
        let clean = q.then_kick == 0 && q.then_try == 0;
        off |= q.then_kick != 0;
        if clean {
            anew |= off || q.then_club != has;
            (has, off) = (q.then_club, false);
        }
        let there = match to {
            To::Drive => clean && anew,
            To::Ball(club) => clean && anew && q.then_club == club,
            To::Big => s.as_ref().is_some_and(big),
            To::End => false,
        };
        if there {
            break;
        }
        p = q;
    }
    out
}

/// The next play of a match that stands like this: between two plays, at the line, or right after another one of these.
fn one(w: &World, mut p: Play, who: &[Vec<Uid>; 2], looks: Option<u32>) -> (Play, Option<Snap>) {
    if p.phase == FRESH {
        (p.phase, p.clock) = (OVER, play::after(&p));
    }
    let mut rng = Rng::stream(((p.seed as u64) << 24) ^ ((p.count as u64) << 3) ^ p.phase as u64, "ahead");
    let ready = p.phase == SET;
    let wants = called(&p, looks);
    // ---- What goes by before it.
    p.left -= until(&p);
    if p.left <= 0.0 && p.runs != 0 {
        seven::quarter(&mut p);
        goes(&mut p);
        return (p, None);
    }
    // ---- Where it begins.
    let yards = |x: f32| (x / YARD).round() as i32;
    let (club, line, down, first) = if ready { (p.club, p.line, p.down, p.first) } else { (p.then_club, p.then_spot, p.then_down, p.then_first) };
    let (off, tries) = if ready { (kicks::off(&p), p.tries != 0) } else { (p.then_kick != 0, p.then_try != 0) };
    let mut f = From {
        score: p.score,
        quarter: p.quarter.clamp(1, 4),
        left: p.left,
        side: club.min(1) as usize,
        at: if tries { 85 } else { (yards(line) + 50).clamp(1, 99) },
        down: down.clamp(1, 4),
        togo: yards(first - line).max(1),
        opened: p.opened.min(1) as usize,
        next: if off { Kick::Off } else if tries { Kick::Two } else { Kick::No },
    };
    // ---- With whom.
    let cast = cast::of(w);
    let shop = w.query_ref::<&Shop>().next().copied().unwrap_or_default();
    let men = w.try_resource::<Parts>().map_or(PLACES, |parts| [0, 1].map(|c| play::squad(&parts.0, c).count()).into_iter().min().unwrap_or(0));
    let size = Size::of(p.eleven != 0, men);
    let now = [0usize, 1].map(|c| {
        // (With few of them the same ones attack and defend, and nobody is there for the ends of the line.)
        let of = |k: usize| if size.full { if k < PLACES { shop.fills[c][k] as usize } else { k } } else { shop.fills[c][match k % HOLDS { k if k < size.places => k, 7 => 0, 8 => 1, 9 => 0, _ => 5 }] as usize };
        let rows = (0..MOST).map(|k| {
            let mut r = play::has_now(&p, &shop, cast.as_ref(), c, of(k), size);
            if !size.full && matches!(k, KICKS | PUNTS) {
                [r[KICK_POWER], r[KICK_ACCURACY]] = p.legs[c];
            }
            r.map(|x| x.max(8.0))
        });
        Now { rows: rows.collect(), ids: (0..MOST).map(|k| who[c].get(of(k)).copied().unwrap_or(0)).collect(), likes: p.likes(c as u32) }
    });
    let s = sim::next(now, &mut f, wants, &mut rng);
    // ---- And how it goes on from there.
    p.left = (p.left - takes(&s, &mut rng)).max(0.0);
    then(&mut p, &f);
    let stays = matches!(s.end, End::Tackled | End::Sack | End::Kept) || s.end == End::Out && p.pace() != pace::FAST && !pace::late(&p);
    p.runs = (stays && s.kick == Kick::No && f.side as u32 == club) as u32;
    if !ready {
        p.count += 1;
    }
    (p.gain, p.news) = (s.yards as f32 * YARD, 0);
    // (With nothing left on the clock a point or two may not change anything any more.)
    let lead = p.score[f.side] as i32 - p.score[1 - f.side] as i32;
    if p.then_try != 0 && p.quarter >= 4 && p.left <= 0.0 && !(-2..=0).contains(&lead) {
        p.then_try = 0;
    }
    pace::whistle(&mut p);
    if p.runs != 0 && p.pace() == pace::FAST {
        // (Nobody sees them get up.)
        p.left = (p.left - play::after(&p)).max(0.0);
    }
    if p.left <= 0.0 && p.then_try == 0 {
        seven::quarter(&mut p);
    }
    goes(&mut p);
    (p, Some(s))
}

/// What comes next, as the other way of working games out has it.
pub(crate) fn then(p: &mut Play, f: &From) {
    let spot = (f.at - 50) as f32 * YARD;
    seven::series(p, f.side as u32, spot);
    (p.then_down, p.then_first) = (f.down, (spot + f.togo as f32 * YARD).min(seven::GOAL));
    match f.next {
        Kick::Off => kicks::next(p, f.side as u32, spot),
        Kick::Two => kicks::tries(p, f.side as u32),
        _ => {}
    }
    p.score = f.score;
}

/// A match that hasn't begun begins in the middle of one: as it stands in `f`, after so many plays. `seed`: what everybody
/// is drawn from.
pub fn stands(p: &mut Play, f: &From, plays: u32, seed: u32) {
    then(p, f);
    (p.quarter, p.left, p.opened, p.seed) = (f.quarter.clamp(1, 4), f.left.max(0.0), f.opened as u32, seed);
    (p.outs, p.runs, p.over) = ([seven::OUTS; 2], 0, 0);
    (p.matches, p.count, p.phase) = (1, plays.max(1), FRESH);
}

/// How a match stands, between two plays or at the line, for that other way; nothing, if it is over.
pub fn from(p: &Play) -> Option<From> {
    let yards = |x: f32| (x / YARD).round() as i32;
    let next = p.phase == OVER;
    let (club, line, down, first) = if next { (p.then_club, p.then_spot, p.then_down, p.then_first) } else { (p.club, p.line, p.down, p.first) };
    (p.over == 0).then(|| From { score: p.score, quarter: p.quarter.clamp(1, 4), left: p.left.max(0.0), side: club.min(1) as usize, at: (yards(line) + 50).clamp(1, 99), down: down.clamp(1, 4), togo: yards(first - line).clamp(1, 30), opened: p.opened.min(1) as usize, next: if (next, p.then_kick, p.then_try) == (true, 0, 0) || !next && !kicks::off(p) && p.tries == 0 { Kick::No } else if next && p.then_kick != 0 || !next && kicks::off(p) { Kick::Off } else { Kick::Two } })
}

/// They line up for the next one at once; or it is over.
fn goes(p: &mut Play) {
    (p.asks, p.picks, p.wants, p.hike, p.talks, p.hint) = (0, 0, 0, 0, 0, 0);
    if p.over != 0 {
        (p.phase, p.clock) = (OVER, 0.01);
    } else {
        p.phase = FRESH;
    }
    debug_assert!(p.phase != LIVE);
}

/// (For the tests and tools: nobody is anybody.)
pub fn strangers() -> [Vec<Uid>; 2] {
    [1u32, 2].map(|c| (0..wear::MOST as u32).map(|k| 100 * c + k).collect())
}
