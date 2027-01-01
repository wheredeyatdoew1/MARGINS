//! The drills and their rules, and one step of the whole game: read the pad, let everyone make up
//! their mind, move hands and bodies, say when a play is over.

use crate::body::{self, Arm, CHEST, HEAD, Intent, PELVIS, sign, top_speed, weight};
use crate::cast::{self, One};
use crate::league::people::Pos;
use crate::catch;
use crate::fingers::{self, Fingers, Hand};
use crate::flight::{self, Ball, HELD, LOOSE, THROWN};
use crate::grip::{self, CRADLE, Held, ON_BALL, ON_PLAYER, id};
use crate::mind::{self, Order};
use crate::{craft, eleven, kicks, lines, low, moves, seven};
use crate::{temper, wear};
use crate::traits::{self, Job, Wander};
use crate::{A, B, AGAIN, AUTO, Athlete, DOWN, DRILL, FALL, Id, LEAP, NOBODY, Pad, RISE, SIDES, SNAP, FIFTH, RB, TIME_OUT, UP, X, Y};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Quat, Vec3};
use russet_core::anim::{Animator, Battered};
use russet_core::components::{Name, Rng, RngStreams, Time, Transform, Velocity};
use russet_core::doll::{Doll, DollShape, Limb};
use russet_core::fx::Fx;
use russet_core::grunge::{Part, Parts};
use russet_core::hull::Hulls;
use russet_core::muscle::{Body, Want, level, upright};
use russet_core::rigid::{Collider, RigidBody, Shape};
use russet_ecs::{Entity, World};
use serde::{Deserialize, Serialize};

/// A runner against a tackler, and a passer with receivers against cover.
pub const OPEN_FIELD: u32 = 0;
pub const PASSING: u32 = 1;
/// Thirteen round one: the worst a play can come to (not for playing: for measuring).
pub const PILE: u32 = 2;
/// One runner and nobody else, for as long as wanted (for measuring how they move).
pub const LANE: u32 = 3;
/// Seven against seven, by the rules ([`seven`]).
pub const MATCH: u32 = 4;

/// Whether somebody stands behind a line in it to throw.
pub fn passes(p: &Play) -> bool {
    matches!(p.drill, PASSING | MATCH)
}

pub const FRESH: u32 = 0;
/// Waiting for the snap.
pub const SET: u32 = 1;
pub const LIVE: u32 = 2;
pub const OVER: u32 = 3;

pub const TACKLED: u32 = 1;
pub const AWAY_CLEAN: u32 = 2;
pub const OUT: u32 = 3;
pub const INCOMPLETE: u32 = 4;
pub const FUMBLE: u32 = 5;
pub const INTERCEPTED: u32 = 6;
pub const NO_TIME: u32 = 7;

/// Half as wide as the field, and how far it is to where a run is clean away.
pub const WIDE: f32 = 26.665 * 0.9144;
pub const AWAY: f32 = 16.0;

/// What a play is counted by.
pub const GRABS: usize = 0;
pub const SHED: usize = 1;
pub const TORN: usize = 2;
pub const TOUCHES: usize = 3;
pub const CATCHES: usize = 4;
pub const THROWS: usize = 5;
pub const JUKES: usize = 6;
pub const FOOLED: usize = 7;
pub const STUMBLES: usize = 8;
/// Passes knocked away by a hand.
pub const SWATS: usize = 9;
pub const HURDLES: usize = 10;
/// Balls lost by whoever ran with them; shoulders that met somebody; stiff arms that did; flags.
pub const FUMBLES: usize = 11;
pub const HITS: usize = 12;
pub const ARMS: usize = 13;
pub const FLAGS: usize = 14;
/// Catches with both hands out in front, against the body, and with one hand.
pub const LATER: usize = 15;
/// Down under a ball ([`low`]), and loose ones picked up on the run.
pub const SLIDES: usize = 18;
pub const SCOOPS: usize = 19;
/// From one pair of hands into another's.
pub const HANDED: usize = 20;
/// Caught with the feet just inside of a line.
pub const TOES: usize = 21;
/// Parts of somebody that broke.
pub const BREAKS: usize = 22;
/// Catches by how they were made, all of [`catch::KINDS`].
pub const MANNERS: usize = 23;
/// Laterals, and fists that went for the ball.
pub const LATERALS: usize = MANNERS + 7;
pub const PUNCHES: usize = LATERALS + 1;
pub const COUNTS: usize = PUNCHES + 1;

/// How long everyone may be seen getting up before the next play (s), and how much longer it waits for
/// those who aren't done.
pub const AFTER: f32 = 6.4;
pub const LONGER: f32 = 4.5;

/// The coaches change players for the person's club, and call its time outs.
pub const SUBS: u32 = 1;
pub const TIMES: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, Serialize, Deserialize)]
#[repr(C)]
#[serde(default)]
pub struct Play {
    pub drill: u32,
    /// 0: the person has the ball's side, 1: the other.
    pub side: u32,
    pub phase: u32,
    pub clock: f32,
    /// Whom the person plays, and 1 if nobody does (they all think for themselves).
    pub human: Id,
    pub auto: u32,
    pub ball: Id,
    /// Which robot runs and which one tackles (counted from 1 in its squad; 0: whoever it falls to), and
    /// how many of the opening plays are still to come.
    pub robots: [u32; 2],
    pub opens: u32,
    /// How many plays there were, how the last one ended, how far it got (m), and by whom.
    pub count: u32,
    pub result: u32,
    pub gain: f32,
    pub start: f32,
    /// The buttons a step ago; how long a throwing button is held, and which.
    pub pressed: u32,
    pub held: f32,
    pub button: u32,
    /// Grabs, grabs shed, grabs torn off, hands on a pass, catches, throws, jukes, whoever fell for one, and feet
    /// that had to be caught up with: since the start.
    pub tally: [u32; COUNTS],
    /// Where the play begins (x): who throws has to stay behind it.
    pub line: f32,
    /// Of a match ([`seven`]): which club has the ball, which one is the person's, points by club, the quarter
    /// and what is left of it (s), whether it is over, how many there were, and what its players are drawn from.
    pub club: u32,
    pub mine: u32,
    pub score: [u32; 2],
    pub quarter: u32,
    pub left: f32,
    pub over: u32,
    pub matches: u32,
    pub opened: u32,
    pub seed: u32,
    /// What the others have called against the pass ([`crate::cover::CALLS`]).
    pub cover: u32,
    /// 1: eleven on each side ([`crate::eleven`]). What the passer made of a run that was called (0: nothing yet), and
    /// 1 once the runner has the ball.
    pub eleven: u32,
    pub keeps: u32,
    pub given: u32,
    /// Of a drawn play ([`crate::design`]): how far it has got, since when, whether whoever was to be fooled has been, and
    /// whether whoever goes in motion is on his way. And out of which book each club plays ([`crate::books`]).
    pub stage: u32,
    pub staged: f32,
    pub faked: u32,
    pub moved: u32,
    pub books: [u32; 2],
    /// What has been called for a kick, by whoever kicks and by whoever gets it ([`crate::bring`]), and whether the one who
    /// was to have it after that has had it.
    pub unit: [u32; 2],
    pub ran: u32,
    /// 1 once the person asked for the ball before everybody was in place.
    pub hike: u32,
    /// Who has a pass in their hands, but not yet both feet down with it ([`lines`]).
    pub unsure: Id,
    /// Which try it is, and where a new set begins (x); the play that is called, and which way round.
    pub down: u32,
    pub first: f32,
    pub call: u32,
    pub flip: u32,
    /// The same for the next play, once this one is over; which team fell on a loose ball; what else there is to say.
    pub then_club: u32,
    pub then_spot: f32,
    pub then_down: u32,
    pub then_first: f32,
    pub got: u32,
    pub news: u32,
    /// How long whoever has the ball has been held where they stand (s).
    pub stuck: f32,
    /// Time outs left, by club, and who has just called one (club + 1); whether the clock runs while the ball is dead.
    pub outs: [u32; 2],
    /// Which clubs they are ([`stage::CLUBS`]).
    pub clubs: [u32; 2],
    pub called: u32,
    pub runs: u32,
    /// Somebody lost the ball while they ran with it.
    pub lost: u32,
    /// A flag for contact with a pass in the air ([`seven::whistle`]): against which team (team + 1), where (x),
    /// whom it was done to, and whether it counted in the end.
    pub flag: u32,
    pub flag_at: f32,
    pub flagged: Id,
    pub stands: u32,
    /// How long a quarter is (s; 0: [`seven::QUARTER`]).
    pub long: f32,
    /// A pass that was caught, but not in bounds.
    pub wide: u32,
    /// What kind of kick this play is ([`kicks`]; 0: none), and whether it is the try after a touchdown; the same for the
    /// next one; and what was asked for instead (its number and 1).
    pub kick: u32,
    pub tries: u32,
    pub then_kick: u32,
    pub then_try: u32,
    pub wants: u32,
    /// What somebody has picked out of all plays, while they stand there ([`seven::picked`]; 0: nothing).
    pub asks: u32,
    /// Whether somebody still looks through them: nobody snaps it as long, and but for the full clock no time goes by.
    pub picks: u32,
    /// For which side of the ball the person calls the plays themselves (1: with it, 2: without it); whether they still have
    /// to, and everybody waits in the huddle; and the kick the coach would take (0: none).
    pub chooses: u32,
    pub talks: u32,
    pub hint: u32,
    /// How much of the leg is in it (1: all there is), how much the computer wants, and 1 once somebody has let go of it.
    pub load: f32,
    pub wish: f32,
    pub loaded: u32,
    /// Seconds since the leg went back (below 0: not yet); 1 once the foot has met the ball, or once that came to nothing.
    pub swing: f32,
    pub struck: u32,
    pub spoilt: u32,
    /// Which way it is aimed (rad from straight on), and how the leg sways off that.
    pub aims: f32,
    pub sways: f32,
    /// Where it was kicked (x, z, and how high), and how clean (0 to 1).
    pub spot: [f32; 2],
    pub spot_high: f32,
    pub clean: f32,
    /// Whose hands were on it since (1: those who kicked it, 2: the others), whether that was right in front of the foot,
    /// and swats counted so far.
    pub hands_on: u32,
    pub blocked: u32,
    pub slaps: u32,
    /// Somebody waved that he won't run with it, and how long ago; whether it was fielded, where (x), and how long it (or
    /// he) has lain still.
    pub fair: u32,
    pub waved: f32,
    pub fielded: u32,
    pub fielded_at: f32,
    pub knelt: f32,
    /// How fast it goes for the posts, and what else there is to say about how it ended.
    pub goes: f32,
    pub how: u32,
    /// The best foot each club has on the field: how far, how true.
    pub legs: [[f32; 2]; 2],
    /// What the coaches of each club like to call ([`cast::Likes`]), and who called this one: the coordinator (0), the head
    /// coach (1), or the head coach over the coordinator's head (2).
    pub likes: [cast::Likes; 2],
    pub caller: u32,
    /// What the coaches do for the person's club as well ([`SUBS`], [`TIMES`]).
    pub coached: u32,
    /// Which clock it is played with, and what is left on the one for the next play ([`crate::pace`]).
    pub wound: u32,
    /// The ball on its way from the line ([`crate::snap`]): below 0 it lies there still, 0: it is with whoever gets it, else
    /// so many seconds from them; who snaps it and who gets it (slots); and 1 if this one goes wrong.
    pub snaps: f32,
    pub snapper: u32,
    pub taker: u32,
    pub muffs: u32,
    /// A lateral ([`crate::toss`]): below 0 the arm swings, above it flies for so many seconds more; from whom and to whom,
    /// how long ago either began, and how many there were in this play.
    pub toss: f32,
    pub toss_by: Id,
    pub toss_to: Id,
    pub tossed_for: f32,
    pub laterals: u32,
    /// Passes thrown forward in this play.
    pub passed: u32,
}

impl Play {
    /// Of the club with this number (0: home).
    pub fn likes(&self, club: u32) -> cast::Likes {
        let l = self.likes[club.min(1) as usize];
        if l[cast::KNOWN] > 0.0 { l } else { cast::ANYBODY }
    }
}

impl Default for Play {
    fn default() -> Self {
        Play { human: NOBODY, ball: NOBODY, flagged: NOBODY, unsure: NOBODY, toss_by: NOBODY, toss_to: NOBODY, tossed_for: 9.0, clubs: crate::stage::FIRST, swing: -1.0, legs: [[80.0; 2]; 2], ..Zeroable::zeroed() }
    }
}

/// How many rounds the solver goes for a step while most are on their feet.
const ROUNDS: u32 = 10;

/// Someone on the field in this step.
pub struct Man {
    pub e: Entity,
    pub a: Athlete,
    /// Its part, by number.
    pub part: usize,
    pub b: Vec<Body>,
    /// The middle of its weight, and how fast that goes.
    pub com: Vec3,
    pub vel: Vec3,
    pub o: Order,
    pub n: Intent,
    pub hands: [Option<Hand>; 2],
    /// How it is built.
    pub size: catch::Size,
    /// The speed its throw is to leave the hand with, while the arm comes through.
    pub whip: Option<Vec3>,
    /// Its feet on the ground, and whether anything of it is out ([`lines`]).
    pub steps: [lines::Step; 2],
    pub out: bool,
}

impl Man {
    pub fn is(&self, i: Id) -> bool {
        id(self.e) == i
    }
    pub fn chest(&self) -> Vec3 {
        self.b[CHEST].x.pos
    }
    pub fn feet(&self) -> bool {
        self.a.mode == UP
    }
}

/// The ball in this step.
#[derive(Clone, Copy)]
pub struct Pig {
    pub e: Entity,
    pub b: Ball,
    pub t: Transform,
    pub v: Velocity,
}

/// What a step works with (kept from one to the next, so that it needn't be made again).
#[derive(Default)]
pub struct Field {
    pub men: Vec<Man>,
    pub grips: Vec<Held>,
    want: Vec<Want>,
    spare: Vec<Vec<Body>>,
    /// The shoes of every part, once they are looked up.
    soles: Vec<lines::Soles>,
}

pub(crate) fn entity(i: Id) -> Entity {
    Entity { index: i[0], generation: i[1] }
}

pub fn step(w: &mut World, f: &mut Field) {
    let dt = w.resource::<Time>().fixed_dt;
    let Some(parts) = w.try_resource::<Parts>().map(|p| p.0.clone()) else { return };
    let Some((game, pad, mut p)) = w.query_ref::<(Entity, &Pad, &Play)>().next().map(|(e, a, p)| (e, *a, *p)) else { return };
    let mut rng = *w.resource_mut::<RngStreams>().get("margins");
    let fresh = pad.buttons & !p.pressed;
    p.pressed = pad.buttons;
    if fresh & DRILL != 0 {
        (p.drill, p.phase) = (match p.drill { MATCH => OPEN_FIELD, OPEN_FIELD => PASSING, _ => MATCH }, FRESH);
        p.side = 0;
    }
    if fresh & SIDES != 0 && p.drill != MATCH {
        (p.side, p.phase) = (1 - p.side.min(1), FRESH);
    }
    if fresh & AUTO != 0 {
        (p.auto, p.button, p.held) = (1 - p.auto.min(1), 0, 0.0);
    }
    let flies = p.phase == OVER && w.get::<Ball>(entity(p.ball)).is_some_and(|b| b.state == THROWN && b.clock < 2.0);
    let busy = |a: &Athlete| flies || crate::party::goes_on(a) || a.throws >= 0.0 || a.carries != 0 || a.mode != UP || a.shook > 0.0 || a.shove != 0.0 || p.result == TACKLED && a.shoves == 0 && a.heat > temper::ENOUGH && a.foe != NOBODY;
    // (Nobody waits for one who won't get up again.)
    let busy = |a: &Athlete| a.fits < 0.0 && busy(a);
    // (Only what is no match begins again: there it is one play forward, [`crate::ahead`].)
    let anew = fresh & AGAIN != 0 && p.drill != MATCH;
    if anew || p.phase == OVER && p.clock > after(&p) && (p.clock > after(&p) + LONGER || !w.query_ref::<&Athlete>().any(busy)) {
        p.phase = FRESH;
    }
    if p.phase == SET && p.wants != 0 {
        // Something else is called that others are on the field for.
        p.phase = FRESH;
    }
    if p.phase == FRESH {
        p.unsure = NOBODY;
        put_away(w, &p);
        clear(w);
        line_up(w, &mut p, &parts, &mut rng);
        lines(w, &p);
    }
    if p.talks != 0 {
        seven::waits(&mut p);
    }
    p.clock += dt;
    if crate::pace::stands(&p) {
        // (There is time left after it, too.)
        p.clock = p.clock.min(seven::SNAPS - 13.0);
    }
    if p.drill == MATCH {
        crate::pace::step(&mut p, dt);
        seven::between(&mut p, fresh & TIME_OUT != 0);
        if p.phase == FRESH {
            put_away(w, &p);
            clear(w);
            line_up(w, &mut p, &parts, &mut rng);
            lines(w, &p);
        }
    }
    // Who is there.
    f.spare.extend(f.men.drain(..).map(|m| m.b));
    let who: Vec<(Entity, Athlete, usize)> = w.query_ref::<(Entity, &Athlete, &Shape)>().map(|(e, a, s)| (e, *a, s.hull_index())).collect();
    for (e, a, part) in who {
        let mut b = f.spare.pop().unwrap_or_default();
        let Some(s) = parts.get(part).and_then(|p| p.doll.as_ref()) else { continue };
        if body::gather(w, s, e, &mut b) {
            let (com, vel) = weight(s, &b);
            let hands = [0, 1].map(|k| Hand::of(&parts[part], &s.limbs[body::hand(k)], k));
            f.men.push(Man { e, a, part, b, com, vel, o: Order::default(), n: Intent::default(), hands, size: catch::Size::of(s), whip: None, steps: Default::default(), out: false });
        }
    }
    f.men.sort_by_key(|m| m.a.slot);
    if p.asks != 0 {
        seven::picked(&mut f.men, &mut p);
    }
    let ball = entity(p.ball);
    let (Some(b), Some(t), Some(v)) = (w.get::<Ball>(ball).copied(), w.get::<Transform>(ball).copied(), w.get::<Velocity>(ball).copied()) else { return };
    let mut pig = Pig { e: ball, b, t, v };
    // (In the stands it is as if it had come down.)
    let gone = pig.b.state != HELD && crate::seats::meets(w, &p, ball, &mut pig.t, &mut pig.v);
    grip::all(w, &mut f.grips);
    if f.soles.len() != parts.len() {
        let hulls = w.try_resource::<Hulls>().map(|h| h.0.clone()).unwrap_or_default();
        f.soles = parts.iter().map(|p| lines::soles(p, &hulls)).collect();
    }
    for m in f.men.iter_mut() {
        let hands = m.a.carries != 0 || grip::has_ball(&f.grips, id(m.e)) > 0;
        if let Some(d) = parts[m.part].doll.as_ref() {
            lines::tread(m, d, &f.soles[m.part], hands, p.drill);
        }
    }
    // (In a heap everybody is held up by many: it is as quiet with fewer rounds, and after the whistle in any case.)
    let heap = f.men.iter().filter(|m| m.a.mode != UP).count() as u32;
    if let Some(c) = w.try_resource_mut::<russet_core::rigid::RigidConfig>() {
        c.iterations = if p.phase == OVER { 6 } else { ROUNDS - heap.saturating_sub(3).min(4) };
    }
    knocks(w, game, &mut f.men, &mut p, ball);
    // What everyone wants.
    let men = &mut f.men;
    // (Whoever the person changes to begins with the next step.)
    let person = p.human;
    for m in men.iter_mut() {
        let by = Vec3::new(m.vel.x - m.a.runs[0], 0.0, m.vel.z - m.a.runs[1]) * if m.a.mode == UP { dt / 0.14 } else { 1.0 };
        m.a.runs = [m.a.runs[0] + by.x, m.a.runs[1] + by.z];
    }
    if p.drill == MATCH && p.phase == LIVE {
        crate::cover::talk(men, &p);
        if p.eleven != 0 {
            crate::design::follow(men, &mut p);
            eleven::marks(men, &p);
        }
    }
    let comes = |m: &Man, pig: &Pig| (pig.b.state == THROWN && m.a.catch != 0 && m.a.carries == 0).then(|| mind::apex(m, pig).0);
    for i in 0..men.len() {
        let o = if men[i].is(person) && p.auto == 0 { mind::by_hand(men, i, &pig, &mut p, &pad, fresh, dt) } else { mind::think(men, i, &pig, &mut p, &mut rng, dt) };
        let mut o = mind::eyes(men, i, &pig, &p, o);
        if !(men[i].is(person) && p.auto == 0) && p.kick == 0 {
            o = crate::traffic::behind(men, i, &p, mind::makes_way(men, i, &pig, &p, o));
        }
        if p.phase == LIVE {
            let soon = comes(&men[i], &pig);
            o.go = lines::holds_back(&men[i], o.go, soon);
            let near = lines::over(men[i].com, true) > -1.6;
            men[i].a.rooted = if near && lines::roots(&men[i], soon, p.drill) { men[i].a.rooted + dt } else { 0.0 };
            if men[i].a.rooted > 0.0 {
                o = lines::rooted(&men[i], o, p.drill);
                lines::goes_over(&mut men[i], p.drill);
            }
            low::down_to_it(&men[i], &pig, &mut o);
            if men[i].a.carries != 0 && catch::fresh(&men[i].a, nearest(men, i).map_or(99.0, Vec3::length)) {
                o.protect = true;
            }
        } else if p.phase == SET && (p.eleven != 0 || p.kick != 0) {
            [o.go, o.face] = eleven::sets(men, i, &p);
            if crate::pace::huddles(&p) || crate::pace::lingers_behind(men, &men[i], &p) {
                o.go = Vec3::ZERO;
                if men[i].a.team == 0 {
                    o.face = level(Vec3::new(p.line - 7.0, 0.0, 0.0) - men[i].com).normalize_or(Vec3::X);
                }
            }
            if let Some(h) = kicks::holder(&men[i], &pig, &p) {
                o = h;
            }
        }
        if men[i].a.fits >= 0.0 {
            // (Nobody is there any more to want anything.)
            o = Order { drops: true, lets_go: true, ..Default::default() };
        }
        men[i].o = o;
    }
    meets(men, &f.grips, &parts, p.phase == OVER, dt);
    let now = w.resource::<Time>().tick as f32 * dt;
    for i in 0..men.len() {
        men[i].o.idle = crate::idle::at_ease(men, i, &p, now);
    }
    let luck = apart(&p, w);
    crate::toss::step(w, men, &mut f.grips, &mut pig, &mut p, luck, dt);
    let met = pops(w, men, &mut f.grips, &mut pig, &p, &mut rng, dt);
    referee(men, &mut pig, &mut p, &f.grips, met || gone, dt);
    kicks::step(w, men, &mut f.grips, &mut pig, &mut p, &mut rng, dt);
    if p.phase == OVER && p.clock == 0.0 {
        if p.drill == MATCH {
            let at = p.start + p.gain;
            seven::whistle(&mut p, at);
            crate::pace::whistle(&mut p);
        }
        // (What it means is known now: whom it was good for.)
        temper::decide(men, &p, &mut rng);
        crate::party::begins(men, &p, &rng);
        crate::react::begins(men, &p, &rng);
    }
    crate::snap::step(w, men, &mut f.grips, &mut pig, &mut p, dt);
    // (As long as it isn't with them, whoever gets it has nothing in their hands.)
    let pends = men.iter().position(|m| m.a.carries != 0).filter(|_| crate::snap::pending(&p));
    if let Some(k) = pends {
        men[k].a.carries = 0;
        (men[k].o.throw, men[k].o.gives, men[k].o.toss) = (None, None, None);
    }
    hands(w, men, &mut f.grips, &mut pig, &mut p, &parts, &mut rng, dt);
    for i in 0..men.len() {
        bear(men, i, &f.grips, &pig, &mut p, &parts, dt);
        let mut n = men[i].n;
        moves::feet(men, i, &mut p, &mut n, &mut rng, dt);
        if p.phase == LIVE && lines::over(men[i].com, true) > -4.0 && let Some(d) = parts[men[i].part].doll.as_ref() {
            let m = &men[i];
            // (Until it is theirs: not before that a foot on the ground is worth anything.)
            let takes = grip::takes(&m.a, m.o.crowd.min(1.0));
            let comes = if m.a.carries == 0 && m.a.tread & lines::HAS != 0 { Some(takes * (1.0 - grip::had(&m.a, m.o.crowd.min(1.0)))) } else { comes(m, &pig).filter(|t| *t < lines::EARLY).map(|t| t + takes) };
            n.edge = lines::minds(m, d, &f.soles[m.part], comes, m.a.carries != 0 || m.a.tread != 0, m.is(p.unsure), p.drill);
        }
        men[i].n = n;
    }
    if let Some(k) = pends {
        men[k].a.carries = 1;
    }
    // (Whoever takes it over a shoulder draws that shoulder in: the ball goes by it, and is stopped by hands.)
    let flies = pig.b.state == THROWN && pig.b.touched == 0 && pig.b.dead == 0;
    for m in men.iter() {
        let by = flies && m.a.catch != 0 && !m.o.swats;
        for b in [&m.b[body::arm(0)], &m.b[body::arm(1)]] {
            if let Some(c) = w.get_mut::<Collider>(b.e).filter(|c| (c.mask & body::BALL == 0) != by) {
                c.mask ^= body::BALL;
            }
        }
    }
    // Shoulders, and hands held out: what they do to whoever they meet.
    let half: Vec<f32> = men.iter().map(|m| parts[m.part].doll.as_ref().map_or(0.158, |d| d.limbs[CHEST].block.map_or(d.limbs[CHEST].wide, |b| b.x))).collect();
    for i in 0..men.len() {
        craft::parts(men, i, &half, &pig, &mut p, &mut rng, dt);
    }
    let held = |who: Id| f.grips.iter().any(|x| x.g.kind == ON_PLAYER && x.g.on == who);
    craft::watch(men, &pig, &mut p, held);
    let hits = p.tally[HITS];
    for i in 0..men.len() {
        moves::boom(men, i, &mut f.grips, &mut p, &half, &mut rng, dt);
    }
    for i in 0..men.len() {
        crate::punch::step(w, men, i, &mut f.grips, &mut pig, &mut p, &mut rng, dt);
    }
    if p.tally[HITS] != hits {
        for x in &f.grips {
            w.insert(x.e, x.g);
        }
    }
    if men.iter().any(|m| m.o.stiff != Vec3::ZERO) {
        let shapes: Vec<&DollShape> = men.iter().filter_map(|m| parts[m.part].doll.as_ref()).collect();
        for i in 0..men.len() {
            moves::stiff(men, i, &shapes, &mut p, dt);
        }
    }
    temper::shoves(men, &parts, dt);
    let tick = w.resource::<Time>().tick;
    // (Where those are whom somebody blocks.)
    let across: Vec<bool> = men.iter().map(|m| p.phase == LIVE && m.a.job == Job::Blocker as u32 && (m.o.block.is_some() || men.iter().any(|f| f.is(m.a.mark) && level(f.com - m.com).length() < 1.7))).collect();
    for (m, across) in men.iter_mut().zip(across) {
        let part = &parts[m.part];
        let Some(s) = &part.doll else { continue };
        m.n.steady = p.phase == SET;
        m.n.braced = across;
        // (Not with a ball in its hands: that would stay behind.)
        m.n.at_once = m.n.steady && p.clock < 2.5 * dt && m.a.mode == UP && (m.a.carries == 0 || crate::snap::pending(&p));
        body::drive(w, s, &m.hands, &mut m.a, &mut m.b, &m.n, &mut f.want, dt);
        if let Some(v) = m.whip {
            whip(w, s, m, &mut pig, v, dt);
        }
        let runs = if m.a.mode == UP { (m.vel.length() / top_speed(&m.a).max(1.0)).min(1.1) } else { 0.0 };
        let works = (runs * runs.sqrt()).max(if m.n.held > 0.0 || m.n.hangs > 60.0 || m.o.block.is_some() && m.a.mode == UP { 0.85 } else if m.a.mode == RISE { 0.6 } else { 0.0 });
        wear::spend(&mut m.a, works, p.phase == LIVE, dt);
        range(&mut m.a, &mut rng, dt);
        shown(w, m, s, crate::snap::pending(&p));
        if m.a.worn.iter().any(|x| *x > wear::HIGH) && let Some(fx) = w.try_resource_mut::<Fx>() {
            let mut own = Rng::stream(tick ^ ((m.a.slot as u64) << 48), "sparks");
            wear::glows(&m.a, s, &m.b, fx, &mut own, dt);
        }
        let now = wear::battered(part, s, &m.a.worn);
        if w.get::<Battered>(m.e) != Some(&now) {
            w.insert(m.e, now);
        }
    }
    curl(w, &mut f.men, &f.grips, &pig, &parts, dt);
    // The ball.
    pig.b.clock += dt;
    let has = f.grips.iter().filter(|x| x.g.kind != ON_PLAYER).min_by_key(|x| (x.g.kind, f.men.iter().any(|m| m.is(x.g.by) && m.a.side != x.g.side))).map(|x| (x.g.by, x.g.side as usize));
    match has {
        // It lies in somebody's fingers: it turns with them, and with nothing it brought along.
        Some((by, side)) => {
            if let Some((m, s)) = f.men.iter().find(|m| m.is(by)).and_then(|m| Some((m, parts[m.part].doll.as_ref()?))) {
                let under = under_arm(m, side);
                let k = if under { body::fore(side) } else { body::hand(side) };
                let (goes, x) = (m.b[k].v, m.b[k].x.pos);
                let along = grip::lies(s, &m.b, side, under);
                // (As long as it isn't quite theirs it doesn't sit still in the hands, the less so the less of it they have.)
                let along = if m.a.carries == 0 && p.phase == LIVE {
                    let much = 0.24 * (1.0 - grip::had(&m.a, m.o.crowd.min(1.0)));
                    let (x, y) = along.any_orthonormal_pair();
                    (along + (x * body::wave(pig.b.clock * 4.3) + y * body::wave(pig.b.clock * 3.1 + 0.2)) * much).normalize()
                } else {
                    along
                };
                let nose = pig.t.rot * Vec3::X;
                // (Either end of it is as good as the other.)
                let off = <Quat as russet_core::turn::Turn>::arc(nose, along * nose.dot(along).signum());
                let turn = russet_core::muscle::capped(russet_core::muscle::vector(off) * 22.0, 9.0);
                if let Some(v) = w.get_mut::<Velocity>(ball) {
                    let firm = 0.25 + 0.75 * (1.3 * m.a.grasp[side]).min(1.0);
                    v.ang += russet_core::muscle::capped(goes.ang + turn - v.ang, 400.0 * firm * dt);
                    if m.whip.is_none() {
                        let with = goes.lin + goes.ang.cross(pig.t.pos - x);
                        v.lin += (with - v.lin) * (if m.a.carries != 0 { 60.0 } else { 9.0 } * firm * dt).min(1.0);
                    }
                }
            }
        }
        None if pig.b.state == THROWN && pig.b.touched == 0 && pig.b.dead == 0 && !(kicks::kicked(&p) && p.kick != kicks::PUNT) => {
            if let Some(v) = w.get_mut::<Velocity>(ball) {
                v.ang = flight::spiral(pig.t.rot, v.lin, pig.b.tight, pig.b.clock);
            }
        }
        None => {}
    }
    w.insert(ball, pig.b);
    crate::refs::step(w, &p, &f.men, &pig, &parts, dt);
    w.insert(game, p);
    *w.resource_mut::<RngStreams>().get("margins") = rng;
}

/// The two lines across the grass in a match: where the ball lies, and where a new set begins.
fn lines(w: &mut World, p: &Play) {
    for (n, t) in w.query::<(&Name, &mut Transform)>() {
        let (x, on) = match n.0.as_str() {
            "line_ball" => (p.line, true),
            // (At the goal line there is one already.)
            "line_first" => (p.first, p.first < seven::GOAL - 0.1 && !kicks::off(p) && p.tries == 0),
            _ => continue,
        };
        t.pos = Vec3::new(x, if on && p.drill == MATCH { 0.0075 } else { -1.0 }, 0.0);
    }
}

/// What the last step's knocks did to whom ([`wear`]).
fn knocks(w: &mut World, game: Entity, men: &mut [Man], p: &mut Play, ball: Entity) {
    let Some(ev) = w.try_resource::<russet_core::rigid::ContactEvents>().filter(|_| p.phase == LIVE || p.phase == OVER && p.clock < 1.5) else { return };
    let limb = |b: u64| w.get::<Limb>(Entity::from_bits(b)).map(|l| (l.of, l.limb as usize));
    let mut on: Vec<(usize, usize, f32, f32, Vec3)> = Vec::new();
    let find = |i: Id| men.iter().position(|m| m.is(i));
    for e in ev.begin.iter().filter(|e| e.tick == ev.tick && !e.sensor && e.speed > 3.0 && e.a != ball.to_bits() && e.b != ball.to_bits()) {
        let two = [limb(e.a), limb(e.b)].map(|l| l.and_then(|(of, k)| Some((find(of)?, k))));
        for (me, other) in [(two[0], two[1]), (two[1], two[0])] {
            let Some((i, k)) = me else { continue };
            // (The grass gives; somebody heavy doesn't.)
            let heavy = other.map_or(0.62, |(o, _)| (men[o].a.mass / men[i].a.mass).clamp(0.5, 1.8).sqrt());
            on.push((i, wear::zone(k), e.speed, heavy, e.point));
        }
    }
    let mut own = Rng::stream(apart(p, w), "wear");
    // (Where others defend than attack, nobody is out there for more than half of it, and each knock counts for more: a match
    // leaves about as much on somebody either way.)
    let by = if p.eleven == 0 { 1.0 } else if men.iter().any(|m| m.a.which >= 15) { 1.45 } else { 0.80 };
    for (i, z, fast, heavy, at) in on {
        let was = men[i].a.zaps[z];
        // (On a line somebody is hit on every play: with eleven a side each of those does less.)
        let broke = wear::knock(&mut men[i].a, z, fast, by * heavy, &mut own);
        // (The harder, and the more worn it is there, the more of it flies.)
        let hard = men[i].a.zaps[z];
        if hard > was && hard > 0.22 && let Some(fx) = w.try_resource_mut::<Fx>() {
            let n = 26.0 * (hard - 0.12) * (0.5 + men[i].a.worn[z]) + if broke { 40.0 } else { 0.0 };
            fx.spark(at, men[i].vel * 0.4 + Vec3::Y * 1.4, n as u32, wear::GOLD, 0.0);
        }
        if broke {
            p.tally[BREAKS] += 1;
            wear::seizes(&mut men[i].a);
            body::lets_go(w, &men[i].a, &men[i].b);
            let (club, which) = (wear::club(p, &men[i].a) as u32, men[i].a.which);
            if let Some(s) = w.get_mut::<wear::Shop>(game) {
                s.broke = [club + 1, which, z as u32];
            }
        }
    }
}

/// For what is drawn apart from the game's own stream: other numbers in each step.
fn apart(p: &Play, w: &World) -> u64 {
    ((p.seed as u64) << 32) ^ ((p.count as u64) << 40) ^ w.resource::<Time>().tick
}

/// How everybody is goes back into the shop with them.
fn put_away(w: &mut World, p: &Play) {
    if p.drill != MATCH {
        return;
    }
    let all: Vec<Athlete> = w.query_ref::<&Athlete>().copied().collect();
    if let Some(s) = w.query::<&mut wear::Shop>().next() {
        all.iter().for_each(|a| s.keep(a, wear::club(p, a)));
    }
}

/// Everything of the play before leaves the field.
fn clear(w: &mut World) {
    let mut gone: Vec<Entity> = w.query_ref::<(Entity, &grip::Grip)>().map(|x| x.0).collect();
    gone.extend(w.query_ref::<(Entity, &Limb)>().map(|x| x.0));
    gone.extend(w.query_ref::<(Entity, &Athlete)>().map(|x| x.0));
    gone.extend(w.query_ref::<(Entity, &Ball)>().map(|x| x.0));
    for e in gone {
        w.despawn(e);
    }
}

/// What the robots of a team are called (tools/gen_field.py), before their number.
const SIDES_OF: [&str; 2] = ["home_", "away_"];

/// The robots of `team`, by the number of their part. The first is the heaviest there is, the second the
/// lightest.
pub fn squad(parts: &[Part], team: u32) -> impl Iterator<Item = usize> + '_ {
    parts.iter().enumerate().filter(move |(_, p)| p.doll.is_some() && p.name.starts_with(SIDES_OF[team as usize % 2])).map(|x| x.0)
}

/// Robot number `k` of a club ([`wear::Shop`]) as a part: the first seven from the heaviest to the lightest, then the others
/// as they come. `cast`: they stand in the order of their places.
pub fn robot(parts: &[Part], cast: bool, club: u32, k: usize, size: wear::Size) -> Option<usize> {
    let mut s: Vec<usize> = squad(parts, club).collect();
    let seven = s.len().min(7);
    if !cast {
        s[..seven].sort_by(|a, b| weighs(&parts[*b]).total_cmp(&weighs(&parts[*a])));
    }
    // (With few of them the bench comes right after those on the field.)
    s.get(if !size.full && k >= 11 { k - 11 + size.places } else { k }).copied()
}

fn weighs(p: &Part) -> f32 {
    p.doll.as_ref().map_or(0.0, |d| d.limbs.iter().map(|l| l.mass).sum())
}

/// Which robot plays: `asked` for (counted from 1), or one that isn't on the field yet. Nobody is made
/// for one job only, but whoever runs a lot is more often a light one.
fn pick(w: &World, parts: &[Part], rng: &mut Rng, team: u32, job: Job, asked: u32) -> usize {
    let taken: Vec<usize> = w.query_ref::<(&Athlete, &Shape)>().filter(|(a, _)| a.team == team).map(|(_, s)| s.hull_index()).collect();
    let all: Vec<usize> = squad(parts, team).collect();
    let free: Vec<usize> = all.iter().copied().filter(|k| !taken.contains(k)).collect();
    // (Two are drawn whether or not that is asked for: what comes after stays the same.)
    let n = if free.is_empty() { &all } else { &free };
    let mut one = || n.get((rng.next_u64() % n.len().max(1) as u64) as usize).copied().unwrap_or(0);
    let (a, b) = (one(), one());
    if let Some(k) = (asked > 0).then(|| all.get(asked as usize - 1)).flatten() {
        return *k;
    }
    if matches!(job, Job::Receiver | Job::Cover) && weighs(&parts[b]) < weighs(&parts[a]) { b } else { a }
}

#[allow(clippy::too_many_arguments)]
fn join(w: &mut World, parts: &[Part], rng: &mut Rng, team: u32, slot: u32, job: Job, at: Vec3, ahead: Vec3, robot: u32) -> Entity {
    let woman = rng.next_u64() >> 63 == 1;
    let (top, gap) = traits::draw(rng, woman, job);
    let part = pick(w, parts, rng, team, job, robot);
    let left = cast::lefty(Rng::stream(rng.0, "hand").next_u64() as u32);
    enter(w, parts, rng, (team, slot, job), part, (woman, top, gap), left, None, None, at, ahead)
}

/// What somebody of a club has now, about.
pub(crate) fn has_now(p: &Play, shop: &wear::Shop, cast: Option<&cast::Cast>, club: usize, k: usize, size: wear::Size) -> traits::Row {
    let (_, top, gap) = seven::drawn(p, cast, club as u32, k, size.full);
    let mut r: traits::Row = std::array::from_fn(|t| top[t] - 0.35 * gap[t]);
    (0..wear::ZONES).for_each(|z| wear::costs(&shop.worn[club][k], z).for_each(|(t, x)| r[t] -= x));
    r
}

/// Who waits for a kick: whoever is quick, has hands and can still play.
pub fn returner(p: &Play, shop: &wear::Shop, cast: Option<&cast::Cast>, club: usize, size: wear::Size) -> Option<usize> {
    let brings = |k: usize| kicks::brings(&has_now(p, shop, cast, club, k, size));
    (0..wear::MOST).filter(|k| matches!(crate::league::SHEET[*k], Pos::Receiver | Pos::Runner | Pos::Corner) && !wear::done_for(&shop.worn[club][*k])).max_by(|a, b| brings(*a).total_cmp(&brings(*b)))
}

/// Somebody in robot `part` comes on.
#[allow(clippy::too_many_arguments)]
fn enter(w: &mut World, parts: &[Part], rng: &mut Rng, (team, slot, job): (u32, u32, Job), part: usize, (woman, top, gap): (bool, traits::Row, traits::Row), left: bool, shop: Option<(&wear::Shop, usize, usize)>, is: Option<&One>, at: Vec3, ahead: Vec3) -> Entity {
    let Some(s) = parts.get(part).and_then(|p| p.doll.as_ref()) else { return Entity { index: 0, generation: u32::MAX } };
    let mass = weighs(&parts[part]);
    let [pace, spring, drive] = body::heft(mass, body::standing(s));
    // (Big frames turn worse, small ones better, and it differs more than anything else.)
    let (mut top, gap) = (top, gap);
    top[traits::AGILITY] = (74.0 + 1.6 * (top[traits::AGILITY] - 78.0) + (100.0 - mass) * 0.22).clamp(34.0, traits::PEAK);
    let mut a = Athlete { pace, spring, drive, team, slot, job: job as u32, woman: woman as u32, left: left as u32, mass, top, gap, form: rng.range(-0.5, 0.6), ahead: [ahead.x, ahead.z], gait: rng.f32(), bend: if rng.f32() < 0.5 { -1.0 } else { 1.0 }, plan: rng.f32(), ..Default::default() };
    for k in 0..traits::WANDERS {
        let u = rng.f32();
        (a.at[k], a.to[k]) = (u * u, u * u);
    }
    // (What they have in them is rolled for each play.)
    let mut own = Rng::stream(rng.0, "breath");
    (a.at[traits::STAMINA], a.at[traits::ARM_STAMINA]) = (own.f32(), own.f32());
    if let Some((shop, club, k)) = shop {
        shop.send(&mut a, club, k);
    }
    if let Some(o) = is {
        a.form = (0.6 * a.form + 0.5 * o.form).clamp(-1.0, 1.0);
    }
    now(&mut a);
    (a.temper, a.heat) = temper::draw(rng, &parts[part].name, is.map(|o| o.temper));
    a.nature = is.filter(|o| o.nature != 0).map_or_else(|| crate::party::nature(a.temper, Rng::stream(rng.0, "nature").f32()), |o| o.nature - 1);
    a.style = crate::runner::style(&a);
    let turn = upright(ahead, Vec3::Y);
    // (The figure itself is only drawn: its limbs are what is there.)
    let e = w.spawn((a, Fingers::default(), Transform { pos: at + Vec3::Y * s.high, rot: turn, scale: 1.0 }, Velocity::default(), Shape::part(part as u32), Doll { mix: 1.0, ..Default::default() }, Animator { clip: 1, ..Default::default() }));
    w.insert(e, Name(parts[part].name.clone()));
    body::embody(w, e, &a, s, at, ahead);
    e
}

/// A new play: who is on it, where they stand, and who has the ball.
fn line_up(w: &mut World, p: &mut Play, parts: &[Part], rng: &mut Rng) {
    let part = parts.iter().position(|p| p.name == "ball").unwrap_or(0) as u32;
    let ball = w.spawn((
        Ball::default(),
        Transform { pos: Vec3::Y, rot: Quat::IDENTITY, scale: 1.0 },
        Velocity::default(),
        Shape::part(part),
        RigidBody { mass: grip::BALL_MASS, friction: 0.6, restitution: 0.0, lin_damping: 0.0, ang_damping: 0.1, ..Default::default() },
        Collider { layer: body::BALL, mask: u32::MAX, sensor: 0 },
    ));
    w.insert(ball, Name("ball".into()));
    let side = |rng: &mut Rng, x: f32| rng.range(-x, x);
    let path = |w: &mut World, e: Entity, places: &[[f32; 2]]| {
        if let Some(a) = w.get_mut::<Athlete>(e) {
            a.places = places.len() as u32;
            a.path[..places.len()].copy_from_slice(places);
        }
    };
    // The first two plays of a game show what bodies do: the lightest against the heaviest, then the other way.
    let robots = match p.opens {
        2 => [2, 1],
        1 => [1, 2],
        _ => p.robots,
    };
    p.opens = if p.drill == MATCH { p.opens } else { p.opens.saturating_sub(1) };
    p.line = 0.0;
    let first;
    let mut human;
    if p.drill == LANE {
        p.start = 0.0;
        first = join(w, parts, rng, 0, 0, Job::Runner, Vec3::ZERO, Vec3::X, robots[0]);
        human = first;
    } else if p.drill == OPEN_FIELD {
        p.start = -8.0;
        let z = side(rng, 1.0);
        first = join(w, parts, rng, 0, 0, Job::Runner, Vec3::new(p.start, 0.0, z), Vec3::X, robots[0]);
        let (x, z) = (5.0 + side(rng, 1.5), side(rng, 3.0));
        let t = join(w, parts, rng, 1, 1, Job::Tackler, Vec3::new(x, 0.0, z), Vec3::NEG_X, robots[1]);
        human = [first, t][p.side.min(1) as usize];
    } else if p.drill == MATCH {
        let rested = p.called != 0;
        let anew = p.wants != 0;
        let cast = cast::of(w);
        p.likes = cast.as_ref().map_or([[0.0; 14]; 2], |c| c.likes);
        let mut all = seven::line_up(p, rng);
        let size = wear::Size::of(p.eleven != 0, [0, 1].map(|c| squad(parts, c).count()).into_iter().min().unwrap_or(0));
        let (at, mut shop) = w.query_ref::<(Entity, &Play, Option<&wear::Shop>)>().next().map(|x| (x.0, x.2.copied().unwrap_or_default())).unwrap_or((Entity { index: 0, generation: u32::MAX }, wear::Shop::default()));
        if !anew {
            shop.between(p, cast.as_ref(), size, rested, &mut Rng::stream(apart(p, w), "shop"));
        }
        // What somebody of a club has now, about.
        let now = *p;
        let is = |club: usize, k: usize| has_now(&now, &shop, cast.as_ref(), club, k, size);
        let foot = |r: traits::Row| [r[traits::KICK_POWER], r[traits::KICK_ACCURACY]];
        let sides = [p.club.min(1) as usize, 1 - p.club.min(1) as usize];
        if size.full {
            p.legs = [0, 1].map(|c| foot(is(c, shop.fills[c][if p.kick == kicks::PUNT && c == sides[0] { wear::PUNTS } else { wear::KICKS }] as usize)));
            if p.kick != 0 {
                kicks::units(p, &mut all);
            }
        } else {
            let row = |club: u32, which: usize| is(club as usize & 1, shop.fills[club as usize & 1][which % 11] as usize);
            p.legs = [0, 1].map(|c| (0..size.places).map(|k| row(c, k)).max_by(|a, b| kicks::foot(a).total_cmp(&kicks::foot(b))).map_or([75.0; 2], foot));
            if p.kick != 0 {
                kicks::sends(&mut all, |team, which| row(sides[team as usize & 1] as u32, which));
            }
        }
        // Who that is, on both sides.
        let mut goes: Vec<usize> = vec![0; all.len()];
        for (team, club) in sides.into_iter().enumerate() {
            let own: Vec<usize> = (0..all.len()).filter(|k| all[*k].team == team as u32).collect();
            let mut who = shop.sends(club, size, &own.iter().map(|k| all[*k].which).collect::<Vec<_>>());
            if size.full && team == 1 && p.kick != 0 && p.kick != kicks::GOAL && let Some(deep) = own.iter().position(|k| all[*k].slot == seven::DEEP) {
                // (Whoever is quick and has hands waits for it.)
                if let Some(best) = returner(&now, &shop, cast.as_ref(), club, size) {
                    if let Some(there) = who.iter().position(|k| *k == best) {
                        who[there] = who[deep];
                    }
                    who[deep] = best;
                }
            }
            own.into_iter().zip(who).for_each(|(i, k)| goes[i] = k);
        }
        // (Who kicks with the left comes from the other side, and whoever holds it for them kneels there.)
        if p.kick != 0 && p.kick != kicks::PUNT && let Some(k) = all.iter().position(|l| l.team == 0 && l.slot == 0) {
            if seven::lefty(p, cast.as_ref(), sides[0], goes[k]) {
                all.iter_mut().filter(|l| l.team == 0 && (l.slot == 0 || p.kick == kicks::GOAL && l.slot == seven::RUNNER)).for_each(|l| l.at.z = -l.at.z);
            }
        }
        shop.on = [[0; 2]; 2];
        w.insert(at, shop);
        let mut who = [Entity { index: 0, generation: u32::MAX }; 22];
        for (l, k) in all.iter().zip(goes) {
            let club = sides[l.team as usize & 1];
            let Some(part) = robot(parts, cast.is_some(), club as u32, k, size) else { continue };
            let e = enter(w, parts, rng, (l.team, l.slot, l.job), part, seven::drawn(p, cast.as_ref(), club as u32, k, size.full), seven::lefty(p, cast.as_ref(), club, k), Some((&shop, club, k)), cast.as_ref().map(|c| c.one(club, k)), crate::pace::from(p, l, &all), if l.team == 0 { Vec3::X } else { Vec3::NEG_X });
            who[l.slot as usize] = e;
            path(w, e, &l.path);
            if let (Some(k), Some(a)) = (l.marks, w.get_mut::<Athlete>(e)) {
                a.mark = id(who[k as usize]);
            }
            if let Some(a) = w.get_mut::<Athlete>(e) {
                (a.duty, a.zone, a.post) = (l.duty, l.zone, [l.at.x, l.at.z]);
            }
        }
        (p.snaps, p.muffs) = (0.0, 0);
        let snap = crate::snap::who(p);
        first = who[snap.map_or(0, |s| s[1]) as usize];
        if let Some([from, to]) = snap {
            (p.snaps, p.snapper, p.taker) = (-1.0, from, to);
            p.muffs = (Rng::stream(apart(p, w), "snap").f32() < crate::snap::MUFFS) as u32;
        }
        human = who[if p.side == 0 { snap.map_or(0, |s| s[1]) } else if p.kick != 0 && p.kick != kicks::GOAL { seven::DEEP } else { seven::BACKER } as usize];
    } else if p.drill == PILE {
        p.start = 0.0;
        first = join(w, parts, rng, 0, 0, Job::Runner, Vec3::ZERO, Vec3::X, robots[0]);
        human = first;
        for k in 0..13u32 {
            let (sn, cs) = libm::sincosf(k as f32 / 13.0 * std::f32::consts::TAU);
            let out = Vec3::new(cs, 0.0, sn);
            let far = rng.range(3.0, 5.0);
            join(w, parts, rng, 1, 1 + k, Job::Tackler, out * far, -out, robots[1]);
        }
    } else {
        p.start = -5.0;
        first = join(w, parts, rng, 0, 0, Job::Passer, Vec3::new(p.start, 0.0, 0.0), Vec3::X, 0);
        human = first;
        for k in 0..2u32 {
            let z = [1.0, -1.0][k as usize] * rng.range(6.5, 11.0);
            let r = join(w, parts, rng, 0, 1 + k, Job::Receiver, Vec3::new(-0.6, 0.0, z), Vec3::X, 0);
            let deep = rng.range(-1.0, 2.0);
            let inside = -z.signum();
            // Go, slant, out, curl, post.
            match rng.next_u64() % 5 {
                0 => path(w, r, &[[30.0, z]]),
                1 => path(w, r, &[[3.5 + 0.5 * deep, z], [16.0, z + inside * 15.0]]),
                2 => path(w, r, &[[9.0 + deep, z], [10.0 + deep, z - inside * 13.0]]),
                3 => path(w, r, &[[12.0 + deep, z], [9.0 + deep, z + inside * 1.2]]),
                _ => path(w, r, &[[10.0 + deep, z], [30.0, z + inside * 13.0]]),
            }
            let at = Vec3::new(rng.range(3.5, 7.0), 0.0, z + side(rng, 1.0));
            let d = join(w, parts, rng, 1, 3 + k, Job::Cover, at, Vec3::NEG_X, 0);
            if let Some(a) = w.get_mut::<Athlete>(d) {
                a.mark = id(r);
            }
            if p.side == 1 && k == 0 {
                human = d;
            }
        }
    }
    if p.drill != MATCH {
        (p.kick, p.tries, p.snaps, p.talks, p.hint) = (0, 0, 0.0, 0, 0);
    }
    // The ball goes under the first one's arm; or on the ground, for a foot, or for whoever snaps it.
    if let Some((b, at)) = kicks::lies(p) {
        w.insert(ball, b);
        w.insert(ball, at);
        if let Some(c) = w.get_mut::<Collider>(ball) {
            c.mask = body::GROUND;
        }
    } else if crate::snap::pending(p) {
        if let Some(a) = w.get_mut::<Athlete>(first) {
            (a.carries, a.side, a.secure) = (1, own_hand(a), 0.0);
        }
    } else if let (Some(a), Some(s)) = (w.get::<Athlete>(first).copied(), w.get::<Shape>(first).and_then(|s| parts[s.hull_index()].doll.as_ref())) {
        let mut b = Vec::new();
        // (Into the hand they write with, if that is any good.)
        let side = own_hand(&a) as usize;
        let h = w.get::<Shape>(first).and_then(|x| Hand::of(&parts[x.hull_index()], &s.limbs[body::hand(side)], side));
        if let Some(h) = h.filter(|_| body::gather(w, s, first, &mut b)) {
            grip::hand_over(w, (first, &a, s, &b), &h, side, ball);
            if let Some(c) = w.get_mut::<Collider>(ball) {
                c.mask = grip::ball_mask(Some(a.slot));
            }
        }
        if let Some(a) = w.get_mut::<Athlete>(first) {
            (a.carries, a.side, a.secure) = (1, own_hand(a), 1.0);
        }
    }
    (p.phase, p.clock, p.result, p.gain, p.held, p.button, p.stuck) = (SET, 0.0, 0, 0.0, 0.0, 0, 0.0);
    (p.lost, p.flag, p.flag_at, p.flagged, p.stands) = (0, 0, 0.0, NOBODY, 0);
    (p.load, p.wish, p.loaded, p.swing, p.struck, p.spoilt, p.sways) = (0.0, 0.0, 0, -1.0, 0, 0, 0.0);
    (p.spot, p.spot_high, p.clean, p.hands_on, p.blocked, p.slaps) = ([0.0; 2], 0.0, 0.0, 0, 0, p.tally[SWATS]);
    (p.fair, p.waved, p.fielded, p.fielded_at, p.knelt, p.goes, p.how, p.wide, p.aims) = (0, 0.0, 0, 0.0, 0.0, 0.0, 0, 0, 0.0);
    (p.toss, p.toss_by, p.toss_to, p.tossed_for, p.laterals, p.passed) = (0.0, NOBODY, NOBODY, 9.0, 0, 0);
    (p.human, p.ball) = (id(human), id(ball));
    p.count += 1;
}

/// Who has been touched by one of the others, and whether that is what brought them down: only then is it over for whoever
/// has the ball. Whoever just falls gets up again and goes on, unless somebody gets to them first.
fn meets(men: &mut [Man], grips: &[Held], parts: &[Part], over: bool, dt: f32) {
    let shape = |m: &Man| parts[m.part].doll.as_ref();
    for i in 0..men.len() {
        let m = &men[i];
        let me = id(m.e);
        // (Looked at again a moment later, while it stands: a hand is on it for longer than that.)
        let on = m.a.carries != 0 && !over && (m.a.met > 0.04 || !m.feet()) && (grips.iter().any(|x| x.g.kind == ON_PLAYER && x.g.on == me) || men.iter().filter(|f| f.a.team != m.a.team && f.com.distance_squared(m.com) < 4.0).any(|f| {
            let (Some(s), Some(d)) = (shape(m), shape(f)) else { return false };
            s.limbs.iter().zip(&m.b).any(|(l, b)| {
                let mine = grip::line(l, b);
                d.limbs.iter().zip(&f.b).any(|(k, x)| b.x.pos.distance_squared(x.x.pos) < 0.5 && grip::between(mine, grip::line(k, x)).2 < 0.01)
            })
        }));
        let a = &mut men[i].a;
        a.met = if on { 0.0 } else { a.met + dt };
        let up = matches!(a.mode, UP | LEAP);
        // (What it was hit with a moment ago is still what brings it down.)
        a.felled = (!up && (a.felled != 0 || a.met < if a.mode == FALL { BROUGHT } else { 0.05 })) as u32;
        a.stood = if over && a.mode == UP { a.stood + dt } else { 0.0 };
    }
}

/// For so long after a touch a fall is still because of it (s).
const BROUGHT: f32 = 0.9;

/// Whether somebody with the ball is down, and stays it.
pub fn is_down(m: &Man) -> bool {
    m.a.felled != 0 && matches!(m.a.mode, DOWN | RISE)
}

/// When it begins, and when it is over.
fn referee(men: &mut [Man], pig: &mut Pig, p: &mut Play, grips: &[Held], met: bool, dt: f32) {
    let person = p.auto == 0;
    let passer = passes(p) && p.side == 0;
    // (At a kick everybody gets a moment more to look.)
    let waits = if p.kick != 0 && person { 1.8 } else { 0.7 };
    let end = |p: &mut Play, how: u32, at: f32| {
        (p.phase, p.clock, p.result, p.gain) = (OVER, 0.0, how, at - p.start);
    };
    if p.phase == SET {
        let snap = p.pressed & (A | X | SNAP) != 0 || p.hike != 0;
        let clock = crate::pace::on(p);
        if crate::pace::stands(p) || p.talks != 0 {
            p.hike = 0;
            return;
        }
        if p.moved != 0 && crate::design::moves(men, p) {
            return;
        }
        if eleven::unready(men, p) && if clock { p.waits() > 0.0 } else { p.clock < seven::SNAPS + 3.0 } {
            // (Somebody is still on the way to their place: as soon as they are there.)
            p.hike = (snap && passer && person) as u32;
            return;
        }
        let goes = p.moved != 0 || p.clock > if passer { 0.7 } else { waits } && (if person && passer { snap || p.drill == MATCH && if clock { p.waits() <= 0.0 } else { p.clock > seven::SNAPS } } else { !clock || p.waits() <= crate::pace::snaps(p) });
        if goes && !crate::design::moves(men, p) {
            (p.phase, p.clock, p.hike) = (LIVE, 0.0, 0);
            // (The button that snaps it throws nothing.)
            p.button = if passer && person { p.pressed & (A | X) } else { 0 };
            p.held = -1.0;
        }
        return;
    }
    if p.phase == OVER || p.drill == LANE {
        return;
    }
    match kicks::rules(men, pig, p, grips, dt) {
        kicks::Says::Nothing => {}
        kicks::Says::GoesOn => return,
        kicks::Says::Over(how, x) => return end(p, how, x),
    }
    if crate::toss::flies(p) {
        // (Nobody has it: nothing ends as long as it flies.)
        return;
    }
    let carrier = men.iter().position(|m| m.a.carries != 0);
    if let Some(c) = carrier {
        let m = &mut men[c];
        if m.is(p.unsure) {
            if m.a.tread & lines::OUT != 0 {
                // Never in with it.
                (p.unsure, p.wide) = (NOBODY, 1);
                p.tally[CATCHES] -= p.tally[CATCHES].min(1);
                return end(p, INCOMPLETE, p.start);
            }
            if !lines::complete(m.a.tread) {
                return time(p, x_of(men, c));
            }
            p.unsure = NOBODY;
            p.tally[TOES] += (lines::over(m.com, p.drill == MATCH) > -0.5) as u32;
        }
        if p.drill == MATCH {
            let mut stopped = seven::stood_up(m, &mut p.stuck, dt).then_some(if m.a.team == 0 { TACKLED } else { INTERCEPTED });
            if stopped.is_some() && p.lost != 0 {
                (p.got, stopped) = (m.a.team, Some(FUMBLE));
            }
            if let Some(how) = seven::ends(m, p).or(stopped) {
                if m.a.mode == DOWN {
                    m.a.heat = (m.a.heat + (0.04 * m.a.slam).clamp(0.0, 0.35)).min(1.0);
                }
                let x = m.com.x;
                end(p, how, x);
            }
            return time(p, x_of(men, c));
        }
        let far = if m.a.team == 0 { m.com.x } else { -m.com.x };
        let away = if p.drill == PASSING { 40.0 } else { AWAY };
        if is_down(m) {
            // (Nobody likes to be brought down hard.)
            m.a.heat = (m.a.heat + (0.04 * m.a.slam).clamp(0.0, 0.35)).min(1.0);
            let how = if m.a.team == 1 { INTERCEPTED } else { TACKLED };
            end(p, how, m.com.x);
        } else if m.out {
            end(p, OUT, m.com.x);
        } else if far > away || m.a.team == 1 && pig.b.clock > 4.0 {
            end(p, if m.a.team == 1 { INTERCEPTED } else { AWAY_CLEAN }, m.com.x);
        }
    } else {
        if pig.b.state == THROWN && pig.b.live == 0 && men.iter().any(|m| m.a.tread & lines::OUT != 0) {
            // Somebody has it in their hands and is out before it is theirs.
            (pig.b.dead, p.wide) = (1, 1);
            return end(p, INCOMPLETE, p.start);
        }
        // (Before it can come up again: where it will be at the end of this step.)
        let grounds = met || flight::low(&pig.t) + (pig.v.lin.y * dt).min(0.0) < 0.012;
        if grounds && pig.b.state == THROWN {
            if pig.b.live == 0 {
                // A pass is over the moment it touches the ground, whoever has a hand on it.
                pig.b.dead = 1;
                end(p, INCOMPLETE, p.start);
            } else {
                // (Thrown back and on the ground: a loose one like any.)
                (pig.b.state, pig.b.clock) = (LOOSE, 0.0);
                if p.kick == 0 || p.fielded != 0 {
                    p.tally[FUMBLES] += (p.lost == 0) as u32;
                    p.lost = 1;
                }
            }
        }
        if p.phase == LIVE && pig.b.state == LOOSE {
            if p.given != 0 && p.lost == 0 && pig.b.clock > 0.2 && !grips.iter().any(|x| x.g.kind == ON_BALL) {
                // It never got to him.
                p.lost = 1;
                p.tally[FUMBLES] += 1;
            }
            // Anybody's: until somebody has it, it is over a line, or nobody gets hold of it.
            let at = pig.t.pos;
            let held = grips.iter().any(|x| x.g.kind == ON_BALL);
            let over = at.z.abs() > WIDE || p.drill == MATCH && at.x.abs() > seven::END;
            if over || pig.b.clock > 7.0 && !held {
                pig.b.dead = 1;
                // (Over a line it goes back to who had it last; else to whoever is nearest.)
                let last = men.iter().find(|m| m.is(pig.b.from)).map_or(0, |m| m.a.team);
                p.got = if over { last } else { men.iter().filter(|m| m.a.mode != DOWN).min_by(|a, b| a.com.distance(at).total_cmp(&b.com.distance(at))).map_or(0, |m| m.a.team) };
                end(p, FUMBLE, at.x);
            }
        }
    }
    if p.phase == LIVE && p.clock > if p.drill == MATCH { 20.0 } else { 16.0 } {
        end(p, NO_TIME, pig.t.pos.x);
    }
}

fn x_of(men: &[Man], k: usize) -> f32 {
    men[k].com.x
}

/// A play in a match that goes on for ever is blown dead.
fn time(p: &mut Play, x: f32) {
    if p.phase == LIVE && p.clock > 20.0 {
        (p.phase, p.clock, p.result, p.gain) = (OVER, 0.0, NO_TIME, x - p.start);
    }
}

/// How long everyone is seen after a play.
pub fn after(p: &Play) -> f32 {
    if p.drill == MATCH { if p.over != 0 { 9.0 } else { crate::pace::after(p) } } else { AFTER }
}

/// Grips: which are lost, which are new; throws and catches.
#[allow(clippy::too_many_arguments)]
fn hands(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &mut Play, parts: &[Part], rng: &mut Rng, dt: f32) {
    let shape = |m: &Man| parts[m.part].doll.as_ref().unwrap_or_else(|| unreachable!("gathered with one"));
    let find = |men: &[Man], i: Id| men.iter().position(|m| m.is(i));
    // Those there are. (Both arms round somebody lock: hand on wrist.)
    let both: Vec<Id> = grips.iter().filter(|x| x.g.kind == ON_PLAYER && x.g.side == 0 && grips.iter().any(|y| y.g.kind == ON_PLAYER && y.g.side == 1 && y.g.by == x.g.by)).map(|x| x.g.by).collect();
    let twice: Vec<Id> = grips.iter().filter(|x| x.g.kind == ON_BALL && x.g.side == 0 && grips.iter().any(|y| y.g.kind == ON_BALL && y.g.side == 1 && y.g.by == x.g.by)).map(|x| x.g.by).collect();
    let (mut dropped, mut forward) = (false, false);
    grips.retain_mut(|x| {
        let Some(by) = find(men, x.g.by) else {
            w.despawn(x.e);
            return false;
        };
        x.g.since += dt;
        let s = shape(&men[by]);
        let mut gone = false;
        if x.g.kind == ON_PLAYER {
            match find(men, x.g.on) {
                Some(on) => {
                    let (me, foe) = (&men[on], &men[by]);
                    grip::wear(&mut x.g, &x.h, &foe.a, &me.a, me.o.churn, dt);
                    if me.o.shed {
                        x.g.left -= grip::wrench(&me.a, &foe.a);
                    }
                    // (Whoever is much heavier is slowed the less by it: the other is dragged along.)
                    x.h.most = grip::on_player(&foe.a, x.g.side as usize) * (foe.a.mass / me.a.mass).clamp(0.45, 1.15) * (0.35 + 0.65 * x.g.left.max(0.0)) * if both.contains(&x.g.by) { 1.7 } else { 1.0 };
                    if x.g.left < 0.12 {
                        p.tally[SHED] += 1;
                    } else if grip::lost(x) {
                        p.tally[TORN] += 1;
                    }
                }
                None => gone = true,
            }
            if let Some(h) = &men[by].hands[x.g.side as usize] {
                grip::draws(x, s, h, dt);
            }
            // Let go: nothing left to hold for, or its owner wants to.
            gone |= men[by].o.lets_go || p.phase == OVER && p.clock > 0.9 || loose(&men[by].a, x.g.side);
        } else {
            let m = &men[by];
            // (What takes the speed out of a pass and what carries it aren't as strong.)
            // (One hand holds worse than two, and one whose other hand is busy worst of all.)
            let two = m.a.carries == 0 || m.o.protect || m.o.holds;
            let lone = if m.a.throws >= 0.0 { 0.55 } else if two { 1.0 } else if m.a.swaps >= 0.0 { 0.62 } else if m.o.stiff != Vec3::ZERO { 0.72 } else { 0.90 };
            // (To take a pass with one hand takes good ones.)
            let lone = lone * if m.a.carries == 0 && m.a.catch == catch::ONE_HAND { 0.15 + 0.80 * (m.a.live[traits::HANDS] / 99.0).powi(3) } else { 1.0 };
            // (Before it is theirs it sits loosely in the hands, once these have stopped it.)
            let lone = lone * if m.a.carries == 0 && m.a.secure > 0.0 { grip::slack(&m.a, m.o.crowd.min(1.0)) } else { 1.0 };
            x.h.most = grip::on_ball(&m.a, two) * lone * fingers::firm(&m.a, x.g.side as usize) * if x.g.kind == CRADLE { 0.6 } else { 1.0 };
            if m.a.carries == 0 && x.g.kind == ON_BALL && let Some(h) = &m.hands[x.g.side as usize] {
                // A palm that faces it stops it, however hard the fingers can squeeze; the better the hands, the softer.
                let by = pig.v.lin - m.b[body::hand(x.g.side as usize)].v.lin;
                let faces = -(m.b[body::hand(x.g.side as usize)].r * h.palm).dot(by.normalize_or_zero());
                x.h.most += 1200.0 * faces.max(0.0) * ((by.length() - 2.0) / 8.0).clamp(0.0, 1.0) * (0.25 + 0.75 * m.a.live[traits::HANDS] / 99.0);
            }
            if p.eleven != 0 && m.a.carries != 0 && m.a.throws < 0.0 && !m.o.holds {
                // (In a crowd like that it is squeezed with all there is.)
                x.h.most *= 1.5;
            }
            if m.a.carries != 0 && m.a.jolt > 1.8 && p.phase == LIVE {
                // Knocks wear at it.
                x.g.left -= dt * (m.a.jolt - 1.8) * 0.14 * (1.35 - m.a.live[traits::SECURITY] / 99.0) * if p.eleven != 0 { 0.5 } else { 1.0 } * if m.a.throws >= 0.0 { 5.0 } else if two { 0.35 } else { 1.0 / lone };
            }
            if m.a.carries == 0 && m.a.jolt > 0.9 && p.phase == LIVE {
                // And a knock while it isn't theirs yet gets it out of there quickly.
                x.g.left -= dt * (m.a.jolt - 0.9) * if twice.contains(&x.g.by) { 3.6 } else { 6.5 } * (1.02 - grip::slack(&m.a, m.o.crowd.min(1.0))).max(0.0);
            }
            if let Some(h) = &m.hands[x.g.side as usize] {
                grip::settle(x, s, h, under_arm(m, x.g.side as usize), dt);
            }
            // The second hand comes off once it is tucked away.
            gone |= m.a.carries != 0 && x.g.side != m.a.side && (!m.o.holds && m.a.swaps < 0.0 && m.a.secure > if x.h.gap > 0.045 { 0.18 } else { 0.55 } || m.a.throws >= 0.0);
            gone |= x.g.kind == CRADLE && (m.a.throws >= 0.0 || m.o.holds) || m.o.drops || loose(&m.a, x.g.side);
        }
        if gone || grip::lost(x) {
            w.despawn(x.e);
            men[by].a.sore[x.g.side as usize] = if x.g.kind == ON_PLAYER {
                // (Torn off, a hand is out of it for longer, the worse a tackler it belongs to.)
                if gone { 0.12 } else { 0.12 + 1.1 * (1.0 - men[by].a.live[traits::TACKLING] / 99.0) }
            } else { 0.25 };
            dropped |= x.g.kind != ON_PLAYER;
            return false;
        }
        w.insert(x.e, x.h);
        w.insert(x.e, x.g);
        true
    });
    // Throws.
    // (A person's passer can jump and throw.)
    let (human, auto) = (p.human, p.auto);
    let own = |m: &Man| auto == 0 && m.is(human);
    let downs: Vec<Id> = men.iter().filter(|m| m.a.mode == DOWN || m.a.mode == FALL).map(|m| id(m.e)).collect();
    for i in 0..men.len() {
        let m = &mut men[i];
        if let (Some((to, zip, lead)), true) = (m.o.throw, m.a.carries != 0 && m.a.throws < 0.0 && (m.feet() || own(m) && m.a.mode == LEAP && m.a.dove == 0)) {
            (m.a.throws, m.a.target, m.a.zip, m.a.lead) = (0.0, to, zip, lead);
            (m.a.wild, m.a.shoved, m.a.whip) = (flight::draw(rng), [0.0; 3], 0.0);
        }
        if m.a.throws < 0.0 {
            continue;
        }
        let (long, cool) = (wind_up(&m.a), flight::cool(&m.a));
        // Hit before the arm comes through: whoever keeps their head waits for it to pass and sets again, and is back
        // in it soon; the others are thrown off for longer.
        let mut shoved = Vec3::from_array(m.a.shoved);
        shoved *= 1.0 - ((1.2 + 11.0 * cool * cool) * dt).min(1.0);
        m.a.shoved = shoved.to_array();
        let back = m.a.whip == 0.0 && m.a.carries != 0;
        if back && !matches!(m.a.mode, UP) && !(own(m) && m.a.mode == LEAP && m.a.dove == 0) {
            // (On his way down with the arm still back: he keeps it.)
            m.a.throws = -1.0;
            continue;
        }
        // (Whoever it was for has gone down: he pulls it back in, if nobody else has told him to throw.)
        if back && !(p.auto == 0 && m.is(p.human)) && p.phase == LIVE && downs.contains(&m.a.target) {
            m.a.throws = -1.0;
            continue;
        }
        m.a.throws += dt * if back && shoved.length() > 0.5 { 0.30 + 0.40 * cool } else { 1.0 };
        if m.a.throws >= 0.35 * long && m.a.carries != 0 {
            let me = id(m.e);
            let from = pig.t.pos;
            let a = men[i].a;
            let away = p.phase == OVER;
            let left = (long - a.throws).max(0.0);
            // (It leaves the hand a little further on than it is now.)
            let leaves = from + pig.v.lin * left * 0.5;
            let (q, t, whose) = if away {
                let Some(x) = temper::throws_at(men, i, from) else { continue };
                x
            } else {
                let Some(to) = find(men, a.target) else { continue };
                let (mut q, mut t) = (from, 0.8);
                // A little in front of somebody who runs on, where nobody asked for more: they get there in stride.
                let r = &men[to];
                let leads = if a.lead == [0.0; 2] && !crate::craft::settles(&r.a, -99.0) { level(r.vel) * 0.075 * a.live[traits::VISION] / 99.0 } else { Vec3::ZERO };
                for _ in 0..4 {
                    q = mind::ahead_of(r, t + left) + leads + Vec3::new(a.lead[0], 1.32, a.lead[1]);
                    t = flight::time(&a, level(q - leaves).length(), a.zip);
                }
                (q, t, a.target)
            };
            // (Thrown on the run, or with hands on him, it is wilder: less so for those who are used to it.)
            let (held, _) = grip::on(grips, me);
            let to = level(q - from).normalize_or(Vec3::X);
            let good = if away { 0.8 } else { stood(&men[i], to, held, cool) };
            let wants = flight::release(&a, leaves, q, t, (1.15 - 1.35 * good + 0.4 * a.jolt * (1.0 - 0.8 * cool)).max(-0.35), 0.80 + 0.24 * good, dt, a.wild);
            // What shoved him goes into it: an arm is a long lever.
            let wants = wants + Vec3::from_array(a.shoved) * 2.2 * (1.0 - 0.75 * cool);
            // (Harder ones come through quicker.)
            if a.whip == 0.0 && left > (1.55 / wants.length().max(1.0)).clamp(0.055, 0.125) {
                continue;
            }
            let far = shape(&men[i]).limbs[body::hand(a.side as usize)].at.distance(shape(&men[i]).limbs[body::arm(a.side as usize)].at);
            let out = grip::shoulder(shape(&men[i]), &men[i].b, a.side as usize).distance(men[i].b[body::hand(a.side as usize)].x.pos);
            let there = left < 0.5 * dt || out > 1.12 * far && pig.v.lin.dot(wants) > 0.9 * wants.length_squared();
            if !there {
                men[i].whip = Some(wants);
                (men[i].a.stance, men[i].a.whip) = (good, men[i].a.whip.max(1.0));
                continue;
            }
            // Out of the hand: as fast as the arm got it, and that way. (A little of what is off, the fingers put right.)
            let off = pig.v.lin - wants;
            // (All of it, nearly, with nobody there to bother him.)
            let calm = 1.0 - (held + a.jolt / 1.5 + Vec3::from_array(a.shoved).length()).min(1.0);
            let slack = 0.9 + 0.08 * wants.length() + 3.4 * calm + 1.2 * cool;
            let off = off * (1.0 - slack / off.length().max(slack));
            let v = wants + off;
            let spoilt = (off.length() / 5.0).min(1.0);
            grips.retain(|x| {
                let own = x.g.by == me && x.g.kind != ON_PLAYER;
                if own {
                    w.despawn(x.e);
                }
                !own
            });
            let q = if spoilt > 0.0 { flight::at(from, v, t, dt) } else { q };
            w.insert(pig.e, Velocity { lin: v, ang: Vec3::ZERO });
            pig.v.lin = v;
            pig.b = Ball { state: THROWN, from: me, to: whose, aim: q.to_array(), after: t, dead: away as u32, tight: (0.30 + 0.75 * good - 0.8 * spoilt - 0.25 * rng.f32() * (1.0 - a.live[traits::ACCURACY] / 99.0)).clamp(0.0, 1.0), live: (!away && (q.x - from.x) * if a.team == 0 { 1.0 } else { -1.0 } < -0.4) as u32, ..Default::default() };
            men[i].a.stance = good;
            if let Some(c) = w.get_mut::<Collider>(pig.e) {
                c.mask = grip::ball_mask(Some(a.slot));
            }
            men[i].a.carries = 0;
            dropped = false;
            if away {
                // (Nobody goes for that one.)
                continue;
            }
            crate::brink::watches(&men[i], pig, p);
            crate::brink::topples(&mut men[i]);
            p.tally[THROWS] += 1;
            wear::threw(&mut men[i].a, a.zip, level(q - from).length());
            men.iter_mut().for_each(|m| m.a.reads = 0);
            // How well each who goes for it judges it.
            for m in men.iter_mut() {
                // (One that wobbles is harder to get hold of, and one that was never meant for you.)
                let off = (0.035 + 0.16 * (1.0 - m.a.live[traits::HANDS] / 99.0)) * (1.45 - 0.45 * pig.b.tight) * if m.a.team == a.team { 1.0 } else { 3.4 };
                m.a.miss = [0; 3].map(|_| (rng.f32() + rng.f32() - 1.0) * off);
                (m.a.reads_it, m.a.catch) = ([0; 3].map(|_| rng.f32() + rng.f32() - 1.0), 0);
            }
            // The person goes on as the one it is meant for.
            if p.side == 0 {
                p.human = pig.b.to;
            }
        }
        if men[i].a.throws > 2.1 * wind_up(&men[i].a) {
            men[i].a.throws = -1.0;
        }
    }
    if pig.b.state == THROWN && pig.b.clock > 0.35 && let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = u32::MAX;
    }
    // One at the head: nobody likes that either.
    if p.phase == OVER && pig.b.state == THROWN && pig.b.touched == 0 && let Some(k) = find(men, pig.b.to) {
        let m = &mut men[k];
        if m.b[HEAD].x.pos.distance(pig.t.pos) < 0.40 {
            pig.b.touched = 1;
            m.a.foe = pig.b.from;
            m.a.heat = (m.a.heat + 0.35).min(1.0);
        }
    }
    // The ball from one hand into the other, a second hand on it, and back under the arm.
    for m in men.iter_mut().filter(|m| m.a.carries != 0 && m.a.throws < 0.0 && !m.o.drops) {
        let (me, other) = (id(m.e), 1 - m.a.side.min(1) as usize);
        if m.a.swaps >= 0.0 {
            m.a.swaps = if m.a.swaps > 0.8 || m.a.mode != UP || p.phase != LIVE { -1.0 } else { m.a.swaps + dt };
        }
        let there = moves::hands_on(grips, me);
        if (m.a.swaps >= 0.0 || m.o.holds) && !there[other] && m.a.sore[other] <= 0.0 {
            grip::take_ball(w, (m.e, &m.a, shape(m), &m.b), None, other, (pig.e, &pig.t), Vec3::ZERO);
        }
        if m.a.swaps >= 0.0 && there[other] {
            grips.retain(|x| {
                let old = x.g.by == me && x.g.kind != ON_PLAYER && x.g.side == m.a.side;
                if old {
                    w.despawn(x.e);
                }
                !old
            });
            (m.a.side, m.a.swaps, m.a.secure) = (other as u32, -1.0, 0.6);
        }
        let arm = grips.iter().any(|x| x.g.by == me && x.g.kind == CRADLE);
        if !arm && !m.o.holds && m.a.swaps < 0.0 && m.a.secure > 0.1 && there[m.a.side.min(1) as usize] {
            grip::cradle(w, (m.e, &m.a, shape(m), &m.b), m.a.side as usize, (pig.e, &pig.t));
        }
    }
    // New ones.
    let has = men.iter().position(|m| m.a.carries != 0);
    // (Whoever goes for it gives way with the arms: only hands, chest and head are in its way, not the elbow of somebody
    // who looks at it.)
    for m in men.iter() {
        let gives = m.a.catch != 0 && m.a.carries == 0 && pig.b.dead == 0 && pig.b.state == THROWN;
        for k in [body::arm(0), body::fore(0), body::arm(1), body::fore(1)] {
            if let Some(c) = w.get_mut::<Collider>(m.b[k].e).filter(|c| c.mask != 0 && (c.mask & body::BALL == 0) != gives) {
                c.mask ^= body::BALL;
            }
        }
    }
    for i in 0..men.len() {
        let mut on_it = grips.iter().any(|x| x.g.kind == ON_BALL && x.g.by == id(men[i].e));
        for side in 0..2 {
            let m = &mut men[i];
            m.a.sore[side] = if loose(&m.a, side as u32) || m.a.fits >= 0.0 { 1.0 } else { (m.a.sore[side] - dt).max(0.0) };
            let me = id(m.e);
            let busy = grips.iter().any(|x| x.g.by == me && x.g.side == side as u32);
            if busy || m.a.sore[side] > 0.0 || m.a.mode == DOWN && m.a.clock > 0.5 && pig.b.state != LOOSE {
                continue;
            }
            let m = &men[i];
            let comes = (pig.v.lin - m.b[body::hand(side)].v.lin) * dt;
            // (Those who defend look at a man first and at the ball last: what comes in hard often only bounces off them.)
            let slips = m.a.team == 1 && !m.o.swats && pig.b.state == THROWN && pig.b.touched == 0 && pig.b.dead == 0 && !m.is(pig.b.to) && (pig.v.lin - m.vel).length() > 7.0 && grip::meets_ball(shape(m), &m.b, side, &pig.t, comes).is_some() && {
                let u = rng.f32();
                u > 0.10 + 0.9 * (m.a.live[traits::HANDS] / 99.0 - 0.60).max(0.0)
            };
            // (Knocked off its way it tumbles: hard to get hold of, for anybody.)
            let slips = slips || !on_it && !m.o.swats && pig.b.state == THROWN && pig.b.touched > 0 && pig.b.dead == 0 && (pig.v.lin - m.vel).length() > 2.5 && grip::meets_ball(shape(m), &m.b, side, &pig.t, comes).is_some() && rng.f32() > 0.10 + 0.75 * ((m.a.live[traits::HANDS] - 50.0) / 49.0).clamp(0.0, 1.0);
            if (m.o.swats || slips) && pig.b.state == THROWN && pig.b.dead == 0 {
                // A hand through it, not round it.
                if let Some(n) = grip::meets_ball(shape(m), &m.b, side, &pig.t, comes) {
                    let mut v = pig.v.lin * 0.30 + m.b[body::hand(side)].v.lin * 0.45 + n * 1.6 + Vec3::new(rng.f32() - 0.5, 0.6 * rng.f32(), rng.f32() - 0.5) * 2.0;
                    // Down, as they are taught; now and then it goes up all the same, and is anybody's.
                    if rng.f32() > 0.42 - 0.30 * m.a.live[traits::COVERAGE] / 99.0 {
                        v.y = v.y.min(-0.6 - 1.6 * rng.f32());
                    }
                    w.insert(pig.e, Velocity { lin: v, ang: Vec3::new(rng.f32() - 0.5, rng.f32() - 0.5, rng.f32() - 0.5) * 24.0 });
                    pig.v.lin = v;
                    pig.b.touched += 1;
                    p.tally[SWATS] += 1;
                    men[i].a.sore = [0.35; 2];
                    // Whatever hands are on it already lose some of their hold, good ones less.
                    let me = id(men[i].e);
                    for x in grips.iter_mut().filter(|x| x.g.kind == ON_BALL && x.g.by != me) {
                        let good = men.iter().find(|m| m.is(x.g.by)).map_or(0.5, |m| 0.5 * (m.a.live[traits::HANDS] + m.a.live[traits::SECURITY]) / 99.0);
                        x.g.left -= (1.25 - 0.85 * good) * (0.45 + 0.75 * rng.f32()) * 1.7;
                        w.insert(x.e, x.g);
                    }
                }
                continue;
            }
            // (Out of the hands of whoever holds it out to him.)
            let given = m.o.takes.is_some_and(|q| men[q].o.gives == Some(i) && men[q].a.carries != 0);
            // (One that is for somebody else of theirs goes by.)
            if m.o.leaves && pig.b.state == THROWN {
                continue;
            }
            if (matches!(pig.b.state, THROWN | LOOSE) || given) && pig.b.dead == 0 && m.a.throws < 0.0 && grip::take_ball(w, (m.e, &m.a, shape(m), &m.b), m.hands[side].as_ref(), side, (pig.e, &pig.t), if given { Vec3::ZERO } else { comes }) {
                p.tally[TOUCHES] += 1;
                pig.b.touched += 1;
                on_it = true;
                continue;
            }
            // Whoever has the ball and is touched by a hand of the others is held by it, whatever it was there for. (Not by
            // a shoulder on its way in: that comes first.)
            let near = || has.filter(|k| men[*k].a.team != m.a.team && (m.a.boom < 0.0 || m.a.boomed != 0));
            if let Some(foe) = m.o.wrap.or_else(near).filter(|_| m.a.carries == 0 && p.phase == LIVE) {
                let f = &men[foe];
                if grip::take_player(w, (m.e, &m.a, shape(m), &m.b), side, (f.e, shape(f), &f.b)) {
                    p.tally[GRABS] += 1;
                    (men[i].a.foe, men[foe].a.foe) = (id(men[foe].e), me);
                }
            }
        }
    }
    // Who has the ball.
    grip::all(w, grips);
    passes_on(w, men, grips, pig, p);
    let had = men.iter().find(|m| m.a.carries != 0).map_or(NOBODY, |m| id(m.e));
    // Two who won't let go of it: after a moment it is whose hands are better, and in doubt whoever it was meant for.
    let caught = grips.iter().any(|x| x.g.kind == ON_BALL);
    let mut wins = None;
    if p.phase == LIVE && !men.iter().any(|m| m.a.carries != 0) {
        p.stuck = if caught { p.stuck + dt } else { 0.0 };
        if p.stuck > if pig.b.state == THROWN { 0.85 } else { 1.3 } {
            let score = |m: &Man| grip::has_ball(grips, id(m.e)) as f32 * (m.a.live[traits::HANDS] + if pig.b.to == id(m.e) { 25.0 } else { 0.0 });
            wins = men.iter().max_by(|a, b| score(a).total_cmp(&score(b))).map(|m| id(m.e));
            grips.retain(|x| {
                let out = x.g.kind == ON_BALL && Some(x.g.by) != wins;
                if out {
                    w.despawn(x.e);
                }
                !out
            });
            p.stuck = 0.0;
        }
    }
    let teams: [(Id, u32); 2] = [men.iter().find(|m| m.is(pig.b.from)).map_or((NOBODY, 0), |m| (pig.b.from, m.a.team)), (NOBODY, 9)];
    for m in men.iter_mut() {
        let me = id(m.e);
        let n = grip::has_ball(grips, me);
        let others = grips.iter().any(|x| x.g.kind == ON_BALL && x.g.by != me);
        if m.a.carries != 0 {
            m.a.secure += dt;
            if n == 0 {
                (m.a.carries, m.a.secure) = (0, 0.0);
                dropped = true;
                // (With the arm on its way forward it is still a throw, if a bad one.)
                forward = m.a.whip > 0.0;
                m.a.throws = -1.0;
            }
            continue;
        }
        // Caught: it goes with the hands, and nobody else has a say.
        // (How soon, their hands decide ([`grip::takes`]): the best have it as soon as it is in them.)
        // (A kick comes down hard: that has to be out of it before it goes under the arm.)
        let kicked = p.kick != 0 && m.a.team == 1 && pig.b.state == THROWN && m.is(pig.b.to);
        let calm = (pig.v.lin - m.vel).length() < if kicked { 2.8 } else { 3.5 } + if kicked { 0.0 } else { 5.0 } * ((m.a.live[traits::HANDS] - 85.0) / 10.0).clamp(0.0, 1.0);
        // (Put right into the arms it is theirs much sooner than out of the air.)
        let put = if p.given != 0 && p.lost == 0 && m.a.slot == seven::RUNNER { 3.0 } else if kicked { 2.4 } else { 1.0 };
        // (And it has to lie in one of them, not still be on its way in.)
        let lies = grips.iter().any(|x| x.g.by == me && x.g.kind == ON_BALL && x.h.gap < 0.075);
        m.a.secure = if n > 0 && calm && lies && !others { m.a.secure + dt * n as f32 * put } else { 0.0 };
        // (With somebody else's hands in it, it takes longer, and a knock starts it over.)
        if m.o.crowd > 0.0 && m.a.jolt > 1.2 {
            // (Not all the way: good hands hardly notice.)
            m.a.secure *= 1.0 - (dt * 9.0 * (m.a.jolt - 1.2).min(2.0) * (1.25 - m.a.live[traits::HANDS] / 99.0)).min(1.0);
        }
        if wins == Some(me) && n > 0 {
            m.a.secure = 9.0;
        }
        if m.a.secure > 2.0 * grip::takes(&m.a, m.o.crowd.min(1.0)) && pig.b.dead == 0 && matches!(p.phase, LIVE) {
            // (Under the arm they like, if that hand has it.)
            let own = m.a.left.min(1);
            let side = if grips.iter().any(|x| x.g.by == me && x.g.kind == ON_BALL && x.g.side == own) { own } else { 1 - own };
            (m.a.carries, m.a.side, m.a.secure) = (1, side, 0.0);
            p.stuck = 0.0;
            grip::cradle(w, (m.e, &m.a, shape(m), &m.b), side as usize, (pig.e, &pig.t));
            let handed = p.given != 0 && p.lost == 0 && m.a.slot == seven::RUNNER;
            // (Thrown back, it is no pass: whoever of the others picks it out of the air has a loose ball.)
            let back = pig.b.state == THROWN && pig.b.live != 0 && (p.kick == 0 || p.fielded != 0);
            p.lost |= (back && teams.iter().any(|x| x.0 == pig.b.from && x.1 != m.a.team)) as u32;
            p.tally[HANDED] += handed as u32;
            p.tally[SCOOPS] += (pig.b.state == LOOSE && m.a.mode == UP && !handed) as u32;
            // (A fumble is anybody's who gets hold of it; a pass has to be caught with both feet in.)
            p.unsure = if pig.b.state == THROWN && pig.b.live == 0 && !handed && !lines::complete(m.a.tread) { me } else { NOBODY };
            pig.b.state = HELD;
            pig.b.clock = 0.0;
            p.tally[CATCHES] += !(handed || back) as u32;
            if m.a.catch != 0 {
                let k = m.a.catch as usize;
                p.tally[if k <= 7 { MANNERS + k - 1 } else { LATER + (k - 8).min(2) }] += 1;
            }
            // In a match the person is whoever of theirs has it.
            if p.drill == MATCH && m.a.team == p.side {
                p.human = me;
            }
            dropped = false;
            if let Some(c) = w.get_mut::<Collider>(pig.e) {
                c.mask = grip::ball_mask(Some(m.a.slot));
            }
        }
    }
    if dropped && !men.iter().any(|m| m.a.carries != 0) && pig.b.state == HELD {
        pig.b = if p.phase == LIVE && forward {
            p.tally[THROWS] += 1;
            Ball { state: THROWN, from: had, to: NOBODY, aim: flight::at(pig.t.pos, pig.v.lin, 0.6, dt).to_array(), after: 0.6, touched: 1, tight: 0.2, ..Default::default() }
        } else if p.phase == LIVE && pig.b.from != NOBODY && pig.b.live == 0 && p.unsure == had && had != NOBODY {
            // It never was a catch: it is still that pass.
            Ball { state: THROWN, touched: pig.b.touched + 1, clock: pig.b.after, ..pig.b }
        } else {
            p.tally[FUMBLES] += (p.phase == LIVE) as u32;
            p.lost = (p.phase == LIVE) as u32;
            Ball { state: LOOSE, dead: (p.phase == OVER) as u32, live: 1, from: had, ..Default::default() }
        };
        if let Some(c) = w.get_mut::<Collider>(pig.e) {
            c.mask = u32::MAX;
        }
    }
    if let Some(b) = w.get_mut::<RigidBody>(pig.e) {
        // (It bounces off the ground, not out of the hands.)
        b.restitution = if pig.t.pos.y < 0.5 { 0.45 } else { 0.0 };
    }
}

/// The ball held out, and somebody's hands on it: whoever holds it lets go.
fn passes_on(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &mut Play) {
    if p.keeps != 0 && p.given == 0 && p.phase == LIVE && let Some(q) = men.iter().find(|m| m.a.carries != 0 && m.a.slot == 0) {
        // (Pulled back out of the runner's arms: those let it go.)
        grips.retain(|x| {
            let his = x.g.kind != ON_PLAYER && !q.is(x.g.by) && men.iter().any(|m| m.is(x.g.by) && m.a.team == q.a.team);
            if his {
                w.despawn(x.e);
            }
            !his
        });
    }
    let Some(q) = men.iter().position(|m| m.o.gives.is_some() && m.a.carries != 0) else { return };
    let r = men[q].o.gives.unwrap_or(q);
    if r == q || p.phase != LIVE {
        return;
    }
    // (While it goes from one to the other it doesn't bump into either.)
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = grip::ball_mask(Some(men[q].a.slot)) & grip::ball_mask(Some(men[r].a.slot));
    }
    let (from, to) = (id(men[q].e), id(men[r].e));
    let n = grip::has_ball(grips, to);
    // (With one hand, if he is by already.)
    let d = level(men[r].com - men[q].com);
    if n == 0 || n == 1 && d.dot(level(men[r].vel - men[q].vel)) < 0.0 {
        return;
    }
    grips.retain(|x| {
        let his = x.g.by == from && x.g.kind != ON_PLAYER;
        if his {
            w.despawn(x.e);
        }
        !his
    });
    (men[q].a.carries, men[q].a.secure, men[q].a.sore) = (0, 0.0, [0.9; 2]);
    p.given = 1;
    pig.b = Ball { state: LOOSE, live: 1, from, to, ..Default::default() };
    // (The person goes on as him from that moment, not only when he has it for good.)
    if p.human == from {
        p.human = to;
    }
}

/// A ball that isn't quite theirs yet jumps out of the hands if it meets the ground. Whether it did.
fn pops(w: &mut World, men: &mut [Man], grips: &mut Vec<Held>, pig: &mut Pig, p: &Play, rng: &mut Rng, dt: f32) -> bool {
    let on = |m: &Man, g: &grip::Grip| g.kind != ON_PLAYER && m.is(g.by);
    let Some(i) = men.iter().position(|m| m.a.carries == 0 && grips.iter().any(|x| on(m, &x.g))) else { return false };
    if men.iter().any(|m| m.a.carries != 0) || p.phase != LIVE {
        return false;
    }
    let m = &men[i];
    // (One that was picked up off the ground is on it for a moment.)
    let since = grips.iter().filter(|x| on(m, &x.g)).fold(0.0f32, |t, x| t.max(x.g.since));
    let low = flight::low(&pig.t) + (pig.v.lin.y * dt).min(0.0) < 0.012;
    let hard = pig.v.lin.y < -0.7 || level(pig.v.lin).length() > 2.2;
    if !low || pig.b.state == LOOSE && (since < 0.15 || !hard) {
        return false;
    }
    let who = id(men[i].e);
    grips.retain(|x| {
        let ball = x.g.kind != ON_PLAYER;
        if ball {
            w.despawn(x.e);
        }
        !ball
    });
    let mut one = || rng.f32() - 0.5;
    let v = level(pig.v.lin) * 0.65 + Vec3::new(one() * 2.4, 1.7 + 1.6 * (one() + 0.5), one() * 2.4);
    pig.v = Velocity { lin: v, ang: Vec3::new(one(), one(), one()) * 22.0 };
    w.insert(pig.e, pig.v);
    for m in men.iter_mut().filter(|m| m.is(who) || m.a.secure > 0.0) {
        (m.a.secure, m.a.sore) = (0.0, [0.45; 2]);
    }
    if let Some(c) = w.get_mut::<Collider>(pig.e) {
        c.mask = u32::MAX;
    }
    true
}

/// Seconds from the call for a throw to the ball leaving the hand.
pub fn wind_up(a: &Athlete) -> f32 {
    0.58 - 0.26 * a.live[traits::RELEASE] / 99.0
}

/// Whether a ball in that hand is tucked away.
fn under_arm(m: &Man, side: usize) -> bool {
    m.a.carries != 0 && m.a.side as usize == side && m.a.throws < 0.0 && !m.o.holds && m.a.swaps < 0.0 && m.a.secure > 0.12
}

/// The arm coming through, with the ball: from the feet through the chest into the hand, no harder than this body can
/// just now. Whoever is hit, held or off their feet gets less into it, or it goes elsewhere.
fn whip(w: &mut World, s: &DollShape, m: &mut Man, pig: &mut Pig, to: Vec3, dt: f32) {
    let left = (wind_up(&m.a) - m.a.throws).max(dt);
    let cool = flight::cool(&m.a);
    let side = m.a.side.min(1) as usize;
    let from = grip::shoulder(s, &m.b, side);
    // Where it leaves the hand: in front of the shoulder and above it.
    let way = level(to).normalize_or(Vec3::X);
    let long = s.limbs[body::hand(side)].mid.distance(s.limbs[body::arm(side)].at);
    let ends = (way * 0.44 + Vec3::Y * (0.66 + 0.10 * (1.0 - m.a.zip)) + way.cross(Vec3::Y) * 0.12 * sign(side)) * long;
    // The smoothest way there from where it is, to be there in time with that speed.
    let (at, v) = (pig.t.pos - from, pig.v.lin - m.vel);
    let dv = if left < 1.6 * dt { to - pig.v.lin } else { ((ends - at) * 6.0 / (left * left) - (v * 4.0 + (to - m.vel) * 2.0) / left) * dt };
    let platform = if m.feet() { 0.50 + 0.50 * m.a.footing } else { 0.45 + 0.15 * cool };
    let bothered = (1.0 - 0.24 * m.n.held.min(2.0) * (1.0 - 0.55 * cool)) * (1.0 - 0.40 * (m.a.jolt / 3.0).min(1.0) * (1.0 - 0.75 * cool));
    let most = to.length() * (32.0 + 16.0 * cool) * platform * bothered;
    // (Some of what an arm does stays in its joints: it reckons with as much of it as there was a moment ago.)
    let lost = if m.a.whip > 1.5 { Vec3::from_array(m.a.sent) - pig.v.lin } else { Vec3::ZERO };
    let dv = russet_core::muscle::capped(dv * 1.05 + lost, most * dt);
    // The arm as it hangs together: how shoulder and elbow turn so that the ball goes there, each no more than it must.
    let [up, fore, hand] = [body::arm(side), body::fore(side), body::hand(side)];
    let elbow = body::point(s, &m.b, fore, s.limbs[fore].at);
    let axis = m.b[fore].r * s.limbs[fore].axis;
    let (r, bends) = (pig.t.pos - from, axis.cross(pig.t.pos - elbow));
    let cross = |a: Vec3, b: Vec3| Mat3::from_cols(a * b.x, a * b.y, a * b.z);
    let by = (Mat3::from_diagonal(Vec3::splat(r.length_squared() + 0.004)) - cross(r, r) + cross(bends, bends)).inverse() * dv;
    let (at_shoulder, at_elbow) = (r.cross(by), axis * bends.dot(by));
    let gets = |p: Vec3, below: bool| at_shoulder.cross(p - from) + if below { at_elbow.cross(p - elbow) } else { Vec3::ZERO };
    let dv = gets(pig.t.pos, true);
    let mut back = dv * grip::BALL_MASS;
    for (k, below) in [(up, false), (fore, true), (hand, true)] {
        let dv = gets(m.b[k].x.pos, below);
        m.b[k].v.lin += dv;
        m.b[k].v.ang += at_shoulder + if below { at_elbow } else { Vec3::ZERO };
        back += dv * s.limbs[k].mass;
    }
    let rest = m.a.mass - [up, fore, hand].iter().map(|k| s.limbs[*k].mass).sum::<f32>();
    for (k, x) in m.b.iter_mut().enumerate() {
        if ![up, fore, hand].contains(&k) {
            x.v.lin -= back / rest;
        }
        if let Some(v) = w.get_mut::<Velocity>(x.e) {
            *v = x.v;
        }
    }
    pig.v.lin += dv + Vec3::Y * body::G * dt;
    if let Some(v) = w.get_mut::<Velocity>(pig.e) {
        v.lin = pig.v.lin;
    }
    // (Its weight pulls it down again before this is seen.)
    (m.a.sent, m.a.whip) = ((pig.v.lin - Vec3::Y * body::G * dt).to_array(), 2.0);
}

/// What everybody's fingers do: round whatever each hand has, or as they are told; and how they are drawn.
fn curl(w: &mut World, men: &mut [Man], grips: &[Held], pig: &Pig, parts: &[Part], dt: f32) {
    // (Somebody's limb a hand is on, by its hold; else the ball, if it is near.)
    let on: Vec<[Option<fingers::Thing>; 2]> = men.iter().map(|m| [0, 1].map(|side| {
        let h = &m.b[body::hand(side)];
        let mine = grips.iter().find(|x| x.g.by == id(m.e) && x.g.side == side as u32 && x.g.kind != CRADLE);
        if let Some(x) = mine.filter(|x| x.g.kind == ON_PLAYER) {
            let f = men.iter().find(|f| f.is(x.g.on))?;
            let k = x.g.limb as usize;
            return Some(fingers::Thing::limb(h, &parts[f.part].doll.as_ref()?.limbs[k], &f.b[k]));
        }
        (mine.is_some() || h.x.pos.distance_squared(pig.t.pos) < 0.12).then(|| fingers::Thing::ball(h, &pig.t))
    })).collect();
    for (m, on) in men.iter_mut().zip(on) {
        let Some(mut f) = w.get::<Fingers>(m.e).copied() else { continue };
        for side in 0..2 {
            let has = grips.iter().any(|x| x.g.by == id(m.e) && x.g.side == side as u32);
            let shape = if has { fingers::Shape::Close } else { m.n.fingers[side] };
            if let Some(h) = &m.hands[side] {
                let share = fingers::step(&mut f, h, side, shape, on[side], dt);
                m.a.grasp[side] += ((if has { share } else { 0.0 }) - m.a.grasp[side]) * (30.0 * dt).min(1.0);
            }
        }
        let turns = fingers::shown(&f, &m.hands, parts[m.part].bones.len());
        w.insert(m.e, f);
        w.insert(m.e, turns);
        w.insert(m.e, m.a);
    }
}

/// How well a throw is stood behind (0 to 1): both feet good, chest round to where it goes, stepping into it rather
/// than falling away. What a run or hands on him take from it, the `cool` ones (0 to 1) mostly keep.
fn stood(m: &Man, to: Vec3, held: f32, cool: f32) -> f32 {
    let v = level(m.vel);
    let steps = (v.dot(to) / 1.7).clamp(-1.3, 1.0);
    let beside = (v - to * v.dot(to)).length();
    let square = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]).dot(to);
    let feet = if m.feet() { m.a.footing } else { 0.0 };
    let all = 0.32 + 0.34 * feet + 0.24 * steps + 0.24 * ((square - 0.2) / 0.7).clamp(-0.6, 1.0) - 0.075 * (beside - 0.8).max(0.0) - 0.22 * held;
    let all = all.clamp(0.0, 1.0);
    all + (1.0 - all) * 0.70 * cool
}

/// From the nearest of the others on their feet to this one, level (m).
fn nearest(men: &[Man], i: usize) -> Option<Vec3> {
    men.iter().filter(|x| x.a.team != men[i].a.team && x.a.mode != DOWN).map(|x| level(men[i].com - x.com)).min_by(|a, b| a.length().total_cmp(&b.length()))
}

/// What the order means for the body: feet, lean, and where the hands go.
fn bear(men: &mut [Man], i: usize, grips: &[Held], pig: &Pig, p: &mut Play, parts: &[Part], dt: f32) {
    let me = id(men[i].e);
    let half = |k: usize, limb: usize| parts[k].doll.as_ref().map_or(glam::Vec2::splat(0.158), |d| d.limbs[limb].block.unwrap_or(glam::Vec2::splat(d.limbs[limb].wide)));
    let own = half(men[i].part, CHEST).x;
    let (held, legs) = grip::on(grips, me);
    let foe = men[i].o.wrap.map(|k| (men[k].b[PELVIS].x.pos, men[k].b[CHEST].x.pos, men[k].vel, half(men[k].part, PELVIS).y, half(men[k].part, CHEST).y));
    let shoved = men[i].o.shove.map(|k| men[k].chest());
    let o = men[i].o;
    // The nearest of the others, and which way is away from them.
    let away = nearest(men, i);
    let (near_foe, from_foe) = (away.map_or(99.0, Vec3::length), away.map(|d| d.normalize_or_zero()));
    let blocks = o.block.map(|k| (men[k].chest(), men[k].vel, half(men[k].part, CHEST).x));
    // (The hand that pushed: the one on his side.)
    let pushed = (men[i].a.parts > craft::PUSHES).then(|| {
        let (me, a) = (&men[i], men[i].a.ahead);
        men.iter().filter(|x| x.a.team != me.a.team).min_by(|x, y| x.com.distance(me.com).total_cmp(&y.com.distance(me.com))).map(|x| {
            let d = x.chest() - me.chest();
            (x.chest() + level(d).normalize_or_zero() * 0.1, if d.dot(Vec3::new(-a[1], 0.0, a[0])) > 0.0 { 0 } else { 1 })
        })
    }).flatten();
    // Where each hand has hold of somebody.
    let has: [Option<Vec3>; 2] = [0, 1].map(|k| {
        let x = grips.iter().find(|x| x.g.by == me && x.g.side == k as u32 && x.g.kind == ON_PLAYER)?;
        let b = &men.iter().find(|f| f.is(x.g.on))?.b[x.g.limb as usize];
        Some(b.x.pos + b.x.rot * x.h.at_b)
    });
    // And what of whoever it is after each hand can get to: the nearest there is of them by the time it is there.
    let reaches: [Option<(Vec3, Vec3)>; 2] = [0, 1].map(|k| {
        let (m, f) = (&men[i], &men[men[i].o.wrap?]);
        let (s, d) = (parts[m.part].doll.as_ref()?, parts[f.part].doll.as_ref()?);
        let from = grip::shoulder(s, &m.b, k);
        let out = m.b[CHEST].r * Vec3::Z * sign(k);
        [CHEST, PELVIS, body::arm(0), body::arm(1), body::fore(0), body::fore(1), body::thigh(0), body::thigh(1)].into_iter().map(|l| {
            let b = &f.b[l];
            let by = (b.v.lin - m.vel) * 0.055;
            let half = d.limbs[l].block.map_or(Vec3::splat(d.limbs[l].wide), |q| Vec3::new(q.x, d.limbs[l].long + d.limbs[l].wide, q.y));
            // (A little under the skin of it: a hand that only gets there closes on nothing.)
            let at = b.x.pos + b.x.rot * (b.x.rot.inverse() * (from - b.x.pos - by)).clamp(-half * 0.75, half * 0.75) + by;
            (at, (b.x.pos + by - at).normalize_or(m.b[CHEST].r * Vec3::X), at.distance(from) - 0.18 * (at - from).normalize_or_zero().dot(out))
        }).min_by(|a, b| a.2.total_cmp(&b.2)).filter(|x| x.0.distance(from) < 0.82).map(|x| (x.0, x.1))
    });
    let drag = grip::drag(grips, me, men[i].a.mass, |by| men.iter().find(|m| m.is(by)).map_or(0.0, |m| m.a.mass));
    let urge = if matches!(men[i].a.mode, DOWN | RISE) { crate::rise::urge(men, i, pig, p) } else { 0.0 };
    // Where whoever is to get the ball will have his arms.
    let belly = o.gives.map(|k| men[k].chest() - Vec3::Y * 0.22 + (men[k].vel - men[i].vel) * 0.10);
    let toss_to = men.iter().find(|x| x.is(p.toss_to)).map(|x| x.com);
    let m = &mut men[i];
    m.a.drag = drag;
    let go = level(o.go).clamp_length_max(if drag > 0.0 { top_speed(&m.a) * (1.0 - drag) } else { 99.0 });
    let mut n = Intent { go, face: o.face, churn: o.churn, held, legs_held: legs, low: o.low, over: p.phase == OVER, pinned: o.pinned, waits: o.waits || m.a.mode == DOWN && low::slides(&m.a) && pig.b.state == THROWN && pig.b.dead == 0 && m.a.clock < 0.7, room: o.room, urge, dips: o.dips, ..Default::default() };
    let r = m.b[CHEST].r;
    let ahead = Vec3::new(m.a.ahead[0], 0.0, m.a.ahead[1]);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    m.a.wait = (m.a.wait - dt).max(0.0);
    m.a.spin = (m.a.spin - dt).max(0.0);
    if o.shed {
        (m.a.wait, m.a.spin) = (0.75, 0.40);
        // It turns out of the hands, and drives.
        m.a.effort[traits::STRENGTH] += 0.3;
    }
    if m.a.throws < 0.0 {
        m.a.lead = [0.0; 2];
    }
    if m.a.spin > 0.0 {
        n.twist = 0.9 * body::wave(m.a.spin / 0.40) * m.a.bend;
    }
    n.twist += o.turns;
    if o.leap != Vec3::ZERO && m.feet() && m.a.footing > 0.5 {
        body_leap(m, o.leap);
    }
    let mine_on = [0, 1].map(|k| grips.iter().any(|x| x.g.by == me && x.g.kind == ON_BALL && x.g.side == k as u32));
    let flies_free = pig.b.state == THROWN && pig.b.dead == 0 && m.a.carries == 0 && (pig.b.from != me || pig.b.touched > 0);
    if o.dive != Vec3::ZERO && m.a.dove == 0 {
        // (Asked for between two steps it is kept until a foot can do it.)
        (m.a.dive_for, m.a.boom_way) = (0.30, [o.dive.x, o.dive.z]);
    }
    if o.slides != 0 && m.feet() && m.a.dove == 0 && m.a.dive_for <= 0.0 {
        // Its legs go out from under it, and it goes on the way it went.
        let way = level(m.vel).normalize_or(ahead);
        let face = if o.slides == low::KNEES { level(pig.t.pos - m.com).normalize_or(way) } else { way };
        body_leap(m, Vec3::Y * (-0.15 - m.vel.y));
        if let Some(s) = parts[m.part].doll.as_ref() {
            body::sprung(s, &mut m.b, m.com, m.vel, ahead);
        }
        (m.a.dove, m.a.boom_way, m.a.boom, m.a.juke) = (o.slides, [face.x, face.z], -1.0, -1.0);
        p.tally[SLIDES] += 1;
    }
    m.a.dive_for = (m.a.dive_for - dt).max(0.0);
    if m.a.dive_for > 0.0 && m.feet() && m.a.footing > 0.12 {
        // Where it was asked to go, whoever is there or not.
        let way = Vec3::new(m.a.boom_way[0], 0.0, m.a.boom_way[1]).normalize_or(ahead);
        let quick = m.a.live[traits::AGILITY] / 99.0;
        let along = m.vel.dot(way);
        let push = (2.6 + 1.3 * quick).min((top_speed(&m.a) + 2.6 - along).max(0.8));
        let aside = level(m.vel) - way * along;
        // (At a ball in the air: as far and as high as that takes.)
        let to_it = if flies_free { low::hurls(m, pig, way) } else { None };
        if let Some((dv, _)) = to_it {
            let way = level(dv).normalize_or(way);
            if level(dv).length() > 0.5 {
                m.a.boom_way = [way.x, way.z];
            }
            body_leap(m, dv);
        } else {
            body_leap(m, way * push - aside * 0.45 + Vec3::Y * if m.a.carries != 0 { 1.9 } else { 1.5 });
        }
        (m.a.dive_for, m.a.dove, m.a.boom, m.a.juke) = (0.0, 1, -1.0, -1.0);
    }
    if o.stiff != Vec3::ZERO && m.a.carries != 0 && m.a.swaps < 0.0 && m.a.secure > 1.2 && held == 0.0 && m.feet() {
        // The hand that is free has to be on their side (once: it isn't thrown to and fro).
        if o.stiff.dot(right) * sign(m.a.side.min(1) as usize) > 0.22 * o.stiff.length() {
            m.a.swaps = 0.0;
        }
    }
    if m.a.mode != LEAP {
        m.a.hurdle = -1.0;
    } else if m.a.hurdle >= 0.0 {
        m.a.hurdle += dt;
    }
    if o.hurdles && m.feet() && m.a.footing > 0.45 && m.a.carries != 0 && held + legs == 0.0 && m.a.wait <= 0.0 && level(m.vel).length() > 2.5 {
        let up = moves::over(&m.a);
        body_leap(m, Vec3::Y * (up - m.vel.y));
        if let Some(s) = parts[m.part].doll.as_ref() {
            body::sprung(s, &mut m.b, m.com, m.vel, ahead);
        }
        (m.a.hurdle, m.a.flight, m.a.wait, m.a.juke) = (0.0, 2.0 * up / body::G, 0.9, -1.0);
        p.tally[HURDLES] += 1;
    }
    if m.a.mode == LEAP && (o.dives || m.a.dove == low::DIVE) {
        n.lean = ahead;
        if flies_free && (m.a.catch != 0 || mine_on[0] || mine_on[1]) {
            // (Not flat on its front whatever comes: the chest goes round to where the ball comes from.)
            // (And once it is in a hand it goes over onto its back with it, or as far as there is time: under it, not on it.)
            n.fronts = if mine_on[0] || mine_on[1] { Vec3::Y * 1.8 + right * right.dot(m.vel - pig.v.lin).signum() * 0.3 } else { (m.vel - pig.v.lin).normalize_or_zero() * 0.20 };
        }
    }
    if m.a.shook > 0.0 {
        n.twist += 0.50 * body::shaking(&m.a);
    }
    let out = m.a.shove >= temper::DRAWN;
    if let Some(at) = shoved.filter(|_| out && m.feet()) {
        // From the legs, through the arms.
        n.kick = level(at - m.chest()).normalize_or(ahead) * 9.0;
        n.lean = level(at - m.chest()).normalize_or(ahead) * 0.30;
    }
    // (An arm somebody else has, or one that has somebody, is no good for a catch.)
    let free = [0, 1].map(|k| !loose(&m.a, k as u32) && !grips.iter().any(|x| x.g.kind == ON_PLAYER && (x.g.by == me && x.g.side == k as u32 || x.g.on == me && [body::arm(k), body::fore(k), body::hand(k)].contains(&(x.g.limb as usize)))));
    let catches = if m.a.carries == 0 { catch::plan(m, pig, own, free, dt) } else { None };
    if let Some(c) = &catches {
        let (round, bend, over) = catch::trunk(m, c);
        (n.twist, n.bend, n.still) = (n.twist + round, bend, 1.0);
        n.lean += over;
    }
    // One hand has it, or half of it: the other one comes to help.
    let covers = p.phase == LIVE && catch::covers(&m.a, near_foe);
    // (On its way down through the air the ball comes in high, away from the ground; else it goes to the far side of
    // whoever is near, and the shoulders after it.)
    let falls = matches!(m.a.mode, LEAP | FALL | DOWN) && m.a.hurdle < 0.0;
    if covers && !falls && let Some(d) = from_foe {
        n.twist -= (0.65 * d.dot(right).clamp(-1.0, 1.0)) * (1.0 - m.a.secure / 0.9).clamp(0.0, 1.0);
        n.low = n.low.max(0.22);
    }
    if covers && falls {
        n.twist += 0.45 * sign(m.a.side.min(1) as usize);
    }
    let speed = m.vel.length();
    // A ball in both hands: where it is to be, and how each hand lies on it (palms towards each other, fingers up its
    // sides and a little on, its nose the way he faces).
    let both = m.a.throws < 0.0 && m.a.carries != 0 && m.a.swaps < 0.0 && (o.holds || o.protect);
    let ball_to = m.chest() + r * if o.holds { Vec3::new(own + 0.13, 0.05, 0.05 * sign(m.a.side.min(1) as usize)) } else { Vec3::new(own + 0.10, -0.10, 0.0) };
    let ball_to = belly.map_or(ball_to, |at| m.chest() + (at - m.chest()).clamp_length_max(0.66));
    let takes = o.takes.filter(|_| m.a.carries == 0 && m.a.mode == UP).map(|_| eleven::arms(m, pig.t.pos, pig.v.lin, own));
    let on_ball = |k: usize, z: f32| {
        let palm = (r * Vec3::new(-0.22, 0.0, -z)).normalize();
        let along = r * Vec3::new(0.34, 0.94, 0.0);
        let at = m.hands[k].as_ref().map_or(Vec3::ZERO, |h| h.turned(palm, along) * h.seat());
        (palm, along, at)
    };
    // (Hands out for the ball: from when it comes, and before that already right behind whoever snaps it.)
    let flies = crate::toss::flies(p);
    let gets = crate::snap::pending(p) && (if flies { m.is(p.toss_to) } else { m.a.team == 0 && m.a.slot == p.taker }) && pig.b.state == flight::HELD && m.a.mode == UP && (p.phase == LIVE || p.phase == SET && p.line - m.com.x < 2.3 && eleven::off(m) < 0.55);
    let tosses = toss_to.and_then(|to| crate::toss::arm(p, m, to));
    n.leg = kicks::leg(m, pig, p);
    n.kneels = o.tees.is_some();
    if let Some(q) = &o.party {
        n.kneels = q.kneels;
    } else if n.kneels {
        n.lean = ahead * 0.22;
    }
    n.look = o.look;
    m.a.ready = if o.reach.is_some() { (m.a.ready + dt).min(1.0) } else { (m.a.ready - 2.0 * dt).max(0.0) };
    for k in 0..2 {
        let z = sign(k);
        // (Just above the shoulder.)
        let from = parts[m.part].doll.as_ref().map_or(m.chest(), |s| grip::shoulder(s, &m.b, k)) + r * Vec3::Y * 0.096;
        let mine = grips.iter().find(|x| x.g.by == me && x.g.side == k as u32 && x.g.kind != CRADLE);
        let on_man = mine.filter(|x| x.g.kind == ON_PLAYER);
        let carrying = m.a.carries != 0 && m.a.side == k as u32;
        // How the hand is turned, and what its fingers do, unless something below says otherwise.
        let up = |d: Vec3| (Vec3::Y * 0.85 + d * 0.30).normalize();
        let ball = (pig.t.pos - m.b[body::hand(k)].x.pos).normalize_or(ahead);
        n.fingers[k] = if m.a.hurdle >= 0.0 || speed > 3.0 { fingers::Shape::Half } else { fingers::Shape::Loose };
        let mut palm = None;
        n.arms[k] = if let Some(at) = crate::snap::on_it(m, p, pig.t.pos, k).filter(|_| p.phase == SET && m.a.mode == UP && !crate::pace::huddles(p)) {
            (palm, n.fingers[k]) = (Some((Vec3::NEG_Y, ahead)), fingers::Shape::Close);
            Arm { at: Some(at), tone: 1.0, firm: 1.3 }
        } else if gets && let (at, s) = if flies { crate::toss::waits(m, pig.t.pos, z) } else { crate::snap::waits(m, p, pig.t.pos, z) } {
            (palm, n.fingers[k]) = (Some(((pig.t.pos - at).normalize_or(ahead), (ahead * 0.7 - Vec3::Y * 0.4 + right * z * 0.3).normalize())), s);
            Arm { at: Some(at), tone: 1.2, firm: 1.6 }
        } else if let Some(at) = tosses.filter(|_| m.a.side == k as u32) {
            // Low, and through, the palm after it.
            (palm, n.fingers[k]) = (Some((level(at).normalize_or(ahead), (Vec3::NEG_Y * 0.8 + ahead * 0.4).normalize())), if carrying { fingers::Shape::Close } else { fingers::Shape::Wide });
            Arm { at: Some(from + at), tone: 1.6, firm: 2.4 }
        } else if m.a.throws >= 0.0 {
            let (arm, face) = throwing(&m.a, m.a.side == k as u32, from, right * z, men_dir(pig, m.com, &m.a, ahead), m.b[body::hand(k)].x.pos, pig.v.lin, m.whip.is_some());
            palm = face;
            n.fingers[k] = if m.a.side == k as u32 { fingers::Shape::Loose } else { fingers::Shape::Half };
            arm
        } else if m.a.carries != 0 && m.a.swaps >= 0.0 {
            // From one to the other, in front of the ribs.
            let at = if carrying { m.chest() + r * Vec3::new(own + 0.17, -0.06, -0.02 * z) } else { pig.t.pos + r * Vec3::new(0.02, 0.0, 0.075 * z) };
            Arm { at: Some(at), tone: 1.3, firm: 1.8 }
        } else if let Some(at) = crate::punch::arm(&m.a, k, from, ahead, right, pig.t.pos + level(pig.v.lin - m.vel) * crate::punch::leads(&m.a)) {
            (palm, n.fingers[k]) = (Some((Vec3::NEG_Y, (at - from).normalize_or(ahead))), fingers::Shape::Fist);
            Arm { at: Some(at), tone: 3.0, firm: 3.0 }
        } else if let Some((h, s)) = o.party.and_then(|q| q.hands[k]).filter(|_| m.a.mode != RISE) {
            n.fingers[k] = if carrying { fingers::Shape::Close } else { s };
            Arm { at: Some(from + r * Vec3::new(h.x, h.y, h.z * z)), tone: 1.0, firm: 1.3 }
        } else if both && (o.holds || !carrying) {
            // Both hands on it, high in front of the chest; or the free one over it.
            let (p, a, seat) = on_ball(k, z);
            palm = Some((p, a));
            // (The second one comes to where the ball is; once it is there both go where it is to be.)
            let there = o.holds && (carrying || mine.is_some());
            let at = if there { ball_to } else { pig.t.pos + pig.v.lin * 0.02 };
            n.fingers[k] = if mine.is_some() { fingers::Shape::Close } else { fingers::Shape::Wide };
            Arm { at: Some(at - seat), tone: 1.5, firm: 2.4 }
        } else if carrying {
            // Under the arm, against the ribs: hand in front, elbow bent behind.
            let p = if covers && falls { Vec3::new(0.21, 0.02, z * -0.15) } else if p.phase == OVER && matches!(m.a.mode, DOWN | RISE) {
                // (Out from under it, to the side: nobody gets up over a ball.)
                Vec3::new(0.12, -0.26, z * 0.10)
            } else { Vec3::new(0.25, if o.protect { -0.13 } else { -0.20 }, z * if o.protect { -0.12 } else { -0.03 }) };
            // (Just caught: from in front of the chest, no quicker than it can be brought along.)
            let u = (m.a.secure / 0.50).clamp(0.0, 1.0);
            let first = m.chest() + r * Vec3::new(own + 0.16, -0.02, 0.07 * z);
            // (The palm turns to lie over its nose.)
            palm = parts[m.part].doll.as_ref().filter(|_| u > 0.3).map(|s| (m.b[body::fore(k)].r * Vec3::X, m.b[body::fore(k)].r * s.limbs[body::fore(k)].way));
            Arm { at: Some(first.lerp(from + r * p, u * u * (3.0 - 2.0 * u))), tone: 0.9, firm: 1.6 }
        } else if m.a.carries != 0 && (o.protect || covers || m.a.secure < 0.5) {
            palm = Some((ball, up(ahead)));
            // (Right away when it has only just been caught: no arm stays up there by itself.)
            let quick = (1.0 - m.a.secure / 0.40).clamp(0.0, 1.0);
            let at = pig.t.pos + pig.v.lin * 0.03 * quick + r * Vec3::new(0.10, 0.02, 0.05 * z);
            let at = if quick > 0.0 { round_to(from, m.b[body::hand(k)].x.pos, at, ahead) } else { at };
            n.fingers[k] = if quick > 0.0 { fingers::Shape::Wide } else { n.fingers[k] };
            Arm { at: Some(at), tone: 0.8 + 0.8 * quick, firm: 1.0 + 1.2 * quick }
        } else if let Some(x) = on_man {
            // Pulls in what it has, to its own chest.
            n.hangs += x.h.load;
            palm = has[k].map(|p| ((p - m.b[body::hand(k)].x.pos).normalize_or(ahead), (Vec3::Y * 0.4 + ahead * 0.6 - right * z * 0.5).normalize()));
            Arm { at: Some(m.chest() + ahead * (own + 0.18) + right * z * 0.14 + Vec3::Y * if o.low > 0.3 { -0.18 } else { -0.05 }), tone: 1.0, firm: 1.2 }
        } else if mine.is_some() {
            // Has the ball, or part of it: draws it in.
            palm = Some((ball, up(ahead)));
            // (On its front in the air: out ahead of the head and up, so that the forearms come down first and not the ball.)
            let prone = falls && (r * Vec3::X).y < -0.30;
            let to = if prone { m.chest() + level(r * Vec3::Y).normalize_or(ahead) * 0.36 + Vec3::Y * 0.17 + level(r * Vec3::Z).normalize_or(right) * 0.07 * z } else { m.chest() + r * if falls { Vec3::new(own + 0.11, 0.09, 0.06 * z) } else { Vec3::new(own + 0.14, 0.02, 0.07 * z) } };
            Arm { at: Some(to), tone: if prone { 1.7 } else if falls { 1.2 } else { 0.9 }, firm: if prone { 2.2 } else if falls { 1.5 } else { 1.0 } }
        } else if mine_on[1 - k] && free[k] && m.a.carries == 0 {
            // (Over the top of it from the other side.)
            let at = round_to(from, m.b[body::hand(k)].x.pos, pig.t.pos + pig.v.lin * 0.03 + r * Vec3::new(0.02, 0.03, 0.075 * z), ahead);
            (palm, n.fingers[k]) = (Some(((pig.t.pos - at).normalize_or(ahead), up(ahead))), fingers::Shape::Wide);
            Arm { at: Some(at), tone: 1.3, firm: 1.8 }
        } else if let Some(at) = o.tees.filter(|at| (at - m.chest()).dot(right) * z > 0.0) {
            (palm, n.fingers[k]) = (Some((Vec3::NEG_Y, (at - from).normalize_or(ahead))), fingers::Shape::Half);
            Arm { at: Some(at + Vec3::Y * 0.04), tone: 1.4, firm: 1.8 }
        } else if p.kick != 0 && m.is(pig.b.to) && p.fair != 0 && p.waved < 0.7 && k == 0 && pig.b.state == THROWN {
            // A hand up, and across: not me.
            Arm { at: Some(from + Vec3::Y * 0.62 + right * z * 0.20 * body::wave(p.waved * 2.6)), tone: 1.4, firm: 1.6 }
        } else if let Some(h) = takes.map(|t| t[k]) {
            (palm, n.fingers[k]) = (Some((h.palm, h.along)), fingers::Shape::Wide);
            Arm { at: Some(h.at), tone: 1.2, firm: 1.8 }
        } else if let Some((at, v, deep)) = blocks.filter(|_| m.feet()) {
            // Both hands on their chest, elbows bent, and drive.
            let d = level(at - m.chest()).normalize_or(ahead);
            let across = Vec3::new(-d.z, 0.0, d.x) * z * 0.15;
            if level(at - m.chest()).length() < 0.95 + deep {
                n.kick = d * seven::shoves(&m.a) * if p.eleven != 0 && eleven::runs(p) { eleven::FIRES[m.a.team.min(1) as usize] } else { 1.0 };
            }
            (palm, n.fingers[k]) = (Some((d, up(d))), fingers::Shape::Flat);
            Arm { at: Some(at + v * 0.03 - d * (deep + 0.02) + across - Vec3::Y * 0.04), tone: 1.3, firm: 1.6 }
        } else if let Some(h) = catches.as_ref().and_then(|c| c.0[k]) {
            (palm, n.fingers[k]) = (Some((h.palm, h.along)), fingers::Shape::Wide);
            Arm { at: Some(h.at), tone: 1.6, firm: 2.2 }
        } else if let Some(at) = shoved {
            // Hands to the chest, then out against theirs, and through.
            let d = (at - m.chest()).normalize_or(ahead);
            let across = d.cross(Vec3::Y).normalize_or(right) * z * 0.12;
            (palm, n.fingers[k]) = (Some((d, up(d))), fingers::Shape::Flat);
            if out { Arm { at: Some(at + d * 0.30 + across), tone: 2.2, firm: 2.6 } } else { Arm { at: Some(m.chest() + d * (own + 0.10) + across), tone: 1.3, firm: 1.5 } }
        } else if m.a.parts > craft::PUSHES && m.a.carries == 0 && let Some((at, side)) = pushed.filter(|x| x.1 == k) {
            let _ = side;
            n.fingers[k] = fingers::Shape::Flat;
            palm = Some(((at - m.chest()).normalize_or(ahead), up(ahead)));
            Arm { at: Some(at), tone: 1.6, firm: 2.0 }
        } else if let Some(at) = o.reach.filter(|_| foe.is_none() && !matches!(m.a.mode, DOWN | RISE)) {
            if o.swats {
                // Both up into the way of it.
                let d = (at - from).normalize_or(ahead);
                let across = d.cross(Vec3::Y).normalize_or(right) * z;
                (palm, n.fingers[k]) = (Some(((d - across * 0.25).normalize(), up(d))), fingers::Shape::Wide);
                Arm { at: Some(from + (d + Vec3::Y * 0.42).normalize_or(ahead) * 0.47), tone: 1.0, firm: 1.5 }
            } else {
                // Ready for it: both together, where it will come through.
                let h = catch::ready(m, at, k);
                (palm, n.fingers[k]) = (Some((h.palm, h.along)), fingers::Shape::Wide);
                Arm { at: Some(h.at), tone: 1.0, firm: 1.5 }
            }
        } else if m.a.shook > 0.0 && m.feet() {
            // Arms loose, hands flung out by it.
            let s = body::wave(m.a.shook * 2.8 + 0.25 * k as f32);
            Arm { at: Some(from - Vec3::Y * (0.44 - 0.06 * s.abs()) + right * z * (0.16 + 0.10 * s) + ahead * 0.08), tone: 0.7, firm: 0.8 }
        } else if let Some((at, into)) = reaches[k].filter(|x| foe.is_some() && (m.a.mode != RISE || m.a.rises > 0.80 || x.0.distance(from) < 0.60)) {
            // There: right at it.
            n.fingers[k] = fingers::Shape::Wide;
            let d = (at - from).normalize_or(ahead);
            palm = Some(((into + d * 0.6).normalize_or(d), (d + Vec3::Y * 0.10).normalize_or(ahead)));
            Arm { at: Some(at), tone: 1.6, firm: 2.0 }
        } else if let Some((hips, chest, v, low, high)) = foe.filter(|f| m.a.mode != RISE || m.a.rises > 0.80 || level(f.0 - m.com).length() < 0.9) {
            let u = if o.low > 0.3 { 0.15 } else { 0.55 };
            let c = hips.lerp(chest, u) + v * 0.05;
            let broad = low + (high - low) * u;
            let d = level(c - m.com).normalize_or(ahead);
            let across = Vec3::new(-d.z, 0.0, d.x) * z;
            n.fingers[k] = fingers::Shape::Wide;
            palm = Some(((c - m.b[body::hand(k)].x.pos).normalize_or(d), (d * 0.9 - across * 0.2 + Vec3::Y * 0.15).normalize_or(d)));
            if c.distance(from) < if m.a.dove != 0 { 0.72 } else { 1.25 } {
                // Round both sides of them, closing on the way.
                Arm { at: Some(c + across * (broad + 0.03) + d * 0.10), tone: 1.2, firm: 1.5 }
            } else {
                Arm { at: Some(from + ahead * 0.36 + across * 0.14 - Vec3::Y * 0.22), tone: 0.7, firm: 0.9 }
            }
        } else if o.stiff != Vec3::ZERO && m.a.carries != 0 {
            (palm, n.fingers[k]) = (Some((o.stiff.normalize_or(ahead), up(o.stiff))), fingers::Shape::Flat);
            Arm { at: Some(from + (o.stiff + Vec3::Y * 0.05).normalize_or(ahead) * 0.80), tone: 1.6, firm: 2.0 }
        } else if !matches!(m.a.mode, UP | DOWN | RISE) && (o.dives || m.a.dove == low::DIVE) {
            // (Only on the way there: whoever gets up again needs both hands for that.)
            (palm, n.fingers[k]) = (Some((Vec3::NEG_Y, ahead)), fingers::Shape::Wide);
            Arm { at: Some(from + ahead * 0.55 - Vec3::Y * 0.10), tone: 1.0, firm: 1.0 }
        } else if let Some((h, s)) = o.idle.and_then(|q| q.hands[k]) {
            n.fingers[k] = s;
            Arm { at: Some(from + r * Vec3::new(h.x, h.y, h.z * z) * m.size.arm), tone: 0.8, firm: 1.1 }
        } else {
            if matches!(m.a.mode, FALL | RISE) || m.a.reel > 0.0 {
                n.fingers[k] = fingers::Shape::Wide;
            }
            Arm::default()
        };
        n.palms[k] = palm;
    }
    n.lean += o.lean;
    if m.a.throws >= 0.0 {
        // Side on as the arm goes back; the hips come round first, the chest after them, and it follows the ball.
        let u = m.a.throws / wind_up(&m.a);
        let way = men_dir(pig, m.com, &m.a, ahead);
        let turn = curve(u, &[(0.0, -0.15), (0.45, -0.95), (0.72, -0.45), (1.0, 0.45), (1.35, 0.80), (1.9, 0.25)]);
        n.twist = turn * sign(m.a.side as usize);
        n.lean += way * curve(u, &[(0.0, 0.0), (0.42, -0.13), (0.95, 0.16), (1.3, 0.30), (1.9, 0.05)]);
        n.low = n.low.max(curve(u, &[(0.0, 0.0), (0.45, 0.22), (1.0, 0.12), (1.8, 0.0)]));
        if u < 1.7 && m.feet() && speed < 3.2 && o.go.dot(way) > -0.8 {
            n.stance = way * curve(u, &[(0.0, 0.34), (0.35, 0.36), (0.80, 0.80), (1.7, 0.74)]);
            (n.front, n.lifts) = (1 - m.a.side.min(1) as usize, curve(u, &[(0.0, 0.0), (0.25, 0.0), (0.50, 0.13), (0.78, 0.0), (1.7, 0.0)]));
        }
        if u < 1.0 && m.feet() {
            // The front foot goes out, and the weight onto it.
            n.kick += way * curve(u, &[(0.0, 0.0), (0.30, 1.0), (0.70, 5.0), (1.0, 2.0)]) * if o.go.dot(way) < -1.0 { 0.0 } else { 1.0 };
        }
    }
    crate::brink::leans(m, &mut n, p);
    if p.phase == SET {
        n.low = 0.28;
    }
    if let Some(q) = &o.idle {
        (n.low, n.dips) = (q.low, q.dips.max(o.dips));
        n.twist += q.twist;
        n.lean += ahead * q.lean[0] + right * q.lean[1];
        if n.look.is_none() && let Some([side, up]) = q.look {
            let (sn, cs) = libm::sincosf(side);
            n.look = Some(m.b[body::HEAD].x.pos + (ahead * cs + right * sn) * 6.0 + Vec3::Y * 6.0 * up);
        }
        if q.stance > 0.0 && speed < 0.5 && level(o.go).length() < 0.6 {
            (n.stance, n.front, n.lifts) = (ahead * q.stance, q.front, q.lifts);
        }
    }
    if o.holds && m.a.throws < 0.0 && m.a.carries != 0 && speed < 0.7 && level(o.go).length() < 0.9 {
        // Set to throw: one foot behind the other, knees bent.
        (n.stance, n.front, n.low) = (ahead * 0.38, 1 - m.a.side.min(1) as usize, n.low.max(0.16));
    }
    // How much each trait is asked for.
    let mut e = [0.0; traits::COUNT];
    let flat_out = top_speed(&m.a);
    if m.feet() {
        e[traits::SPEED] = if o.sprint || speed > 0.75 * flat_out { 0.72 * speed / flat_out } else { 0.35 * speed / flat_out };
        let turn = (level(o.go) - level(m.vel)).length();
        e[traits::AGILITY] = if speed > 2.0 && turn > 2.5 { (0.16 * turn).min(0.85) } else { 0.0 } + if m.a.juke >= 0.0 || m.a.reel > 0.0 { 1.0 } else { 0.0 };
    }
    if m.a.hurdle >= 0.0 {
        e[traits::AGILITY] = 1.2;
    }
    if held > 0.0 {
        e[traits::STRENGTH] = 1.1;
    } else if o.stiff != Vec3::ZERO {
        e[traits::STRENGTH] = 0.8;
    }
    if n.hangs > 0.0 {
        e[traits::TACKLING] = 1.2;
    } else if o.wrap.is_some() && foe.is_some_and(|f| f.0.distance(m.com) < 2.2) {
        e[traits::TACKLING] = 0.9;
    }
    if m.a.throws >= 0.0 {
        e[if m.a.zip > 0.5 { traits::POWER } else { traits::ACCURACY }] = 1.3;
    } else if m.a.job == Job::Passer as u32 && m.a.carries != 0 && p.phase == LIVE && !o.sprint {
        e[traits::VISION] = 0.6;
    }
    if pig.b.state == THROWN {
        let near = m.com.distance(pig.t.pos) < 9.0 && (pig.b.to == me || m.a.team == 1 && pig.t.pos.distance(m.com) < 4.0);
        if near {
            e[traits::HANDS] = 1.15;
        }
        if m.a.job == Job::Cover as u32 {
            e[traits::COVERAGE] = 0.75;
            // (Whether to go for it is a question of wits.)
            e[traits::INTELLIGENCE] = if m.a.reads != 0 && near { 1.0 } else { 0.0 };
        }
    } else if m.a.carries != 0 && m.a.jolt > 1.2 {
        e[traits::SECURITY] = 1.15;
    } else if m.a.secure > 0.0 && m.a.secure < 0.4 && m.a.job != Job::Passer as u32 && m.a.job != Job::Runner as u32 {
        e[traits::HANDS] = 1.15;
    }
    for k in 0..traits::COUNT {
        // (Quick to notice, slow to forget.)
        let rate = if e[k] > m.a.effort[k] { 9.0 } else { 2.6 };
        m.a.effort[k] += (e[k] - m.a.effort[k]) * (rate * dt).min(1.0);
    }
    m.n = n;
}

fn body_leap(m: &mut Man, dv: Vec3) {
    // (Told to the engine by `drive`: here only what changes.)
    (m.a.mode, m.a.clock) = (LEAP, 0.0);
    for x in m.b.iter_mut() {
        x.v.lin += dv;
    }
}

/// Which way a throw goes.
fn men_dir(pig: &Pig, com: Vec3, a: &Athlete, ahead: Vec3) -> Vec3 {
    if a.carries == 0 && pig.b.state == THROWN { level(Vec3::from_array(pig.b.aim) - com).normalize_or(ahead) } else { ahead }
}

/// An arm in a throw: up and back behind the ear, then over the top and through.
/// Between places given at certain times, smoothly.
fn curve(u: f32, at: &[(f32, f32)]) -> f32 {
    let k = at.partition_point(|x| x.0 <= u);
    if k == 0 || k >= at.len() {
        return at[k.min(at.len()).saturating_sub(1).min(at.len() - 1)].1;
    }
    let (a, b) = (at[k - 1], at[k]);
    let t = (u - a.0) / (b.0 - a.0);
    a.1 + (b.1 - a.1) * t * t * (3.0 - 2.0 * t)
}

///
/// While it comes through (`whips`) it only goes along: what moves it then is [`whip`]. Also how the hand is turned: the
/// palm in, the ball's nose the way it will go, and thumb down after it has left.
#[allow(clippy::too_many_arguments)]
fn throwing(a: &Athlete, it: bool, from: Vec3, out: Vec3, way: Vec3, hand: Vec3, v: Vec3, whips: bool) -> (Arm, Option<(Vec3, Vec3)>) {
    let u = a.throws / wind_up(a);
    // Of the hand from the shoulder: along the throw, up, and out to its own side.
    let place = |k: [&[(f32, f32)]; 3]| from + way * curve(u, k[0]) + Vec3::Y * curve(u, k[1]) + out * curve(u, k[2]);
    if !it {
        // The other one goes along with the ball at first, points the way, then pulls in against the ribs and brings the
        // chest round.
        let at = place([&[(0.0, 0.26), (0.16, 0.30), (0.45, 0.54), (0.70, 0.34), (1.0, 0.12), (1.9, 0.14)], &[(0.0, -0.14), (0.45, 0.02), (0.70, -0.12), (1.0, -0.30), (1.9, -0.36)], &[(0.0, -0.08), (0.45, 0.04), (1.0, 0.12), (1.9, 0.14)]]);
        return (Arm { at: Some(at), tone: 1.1, firm: 1.5 }, None);
    }
    let along = way * curve(u, &[(0.0, 0.20), (0.35, -0.10), (0.60, -0.42), (1.0, -0.12), (1.12, 0.60), (1.5, 0.80)]) + Vec3::Y * curve(u, &[(0.0, 0.95), (1.0, 0.98), (1.12, 0.60), (1.5, -0.70)]);
    let palm = -out * curve(u, &[(0.0, 1.0), (1.0, 0.95), (1.25, -0.50), (1.7, -0.30)]) + way * curve(u, &[(0.0, -0.15), (0.6, 0.0), (1.0, 0.28), (1.3, 0.0)]) - Vec3::Y * curve(u, &[(0.0, 0.0), (1.0, 0.10), (1.25, 0.70), (1.7, 0.50)]);
    let face = Some((palm.normalize_or(-out), along.normalize_or(Vec3::Y)));
    if whips {
        return (Arm { at: Some(hand + v * 0.022), tone: 0.02, firm: 0.1 }, face);
    }
    // Out of both hands, down a little and back, up past the ear, laid back; then, once it has gone, out in front and
    // down across to the other hip. A lob is let go higher.
    let high = 0.10 + 0.10 * (1.0 - a.zip);
    let at = place([
        &[(0.0, 0.22), (0.18, 0.10), (0.38, -0.16), (0.60, -0.27), (1.0, 0.30), (1.18, 0.50), (1.6, 0.30), (2.0, 0.16)],
        &[(0.0, -0.12), (0.18, -0.14), (0.38, 0.04), (0.60, 0.20), (1.0, 0.36), (1.18, high), (1.6, -0.38), (2.0, -0.46)],
        &[(0.0, -0.06), (0.18, 0.08), (0.38, 0.24), (0.60, 0.22), (1.0, 0.08), (1.18, -0.06), (1.6, -0.30), (2.0, -0.32)],
    ]);
    (Arm { at: Some(at), tone: if u > 1.0 { 1.0 } else { 1.9 }, firm: if u > 1.0 { 1.4 } else { 2.6 } }, face)
}

/// Where a hand goes next on its way to `at`, if that is far round the shoulder: in front of whoever it is, never behind
/// the head, which is as short a way for an arm that is straight up.
fn round_to(from: Vec3, hand: Vec3, at: Vec3, ahead: Vec3) -> Vec3 {
    let (a, b) = ((hand - from).normalize_or(ahead), (at - from).normalize_or(ahead));
    let far = libm::acosf(a.dot(b).clamp(-1.0, 1.0));
    if far < 0.9 {
        return at;
    }
    let by = (a.lerp(b, 0.8 / far) + ahead * 0.35 * (far - 0.9).min(1.0)).normalize_or(ahead);
    from + by * ((hand - from).length() * 0.5 + (at - from).length() * 0.5).clamp(0.25, 0.50)
}

/// A hand whose arm only hangs there holds nothing (with the other one gone too, what is laid in it stays).
fn loose(a: &Athlete, side: u32) -> bool {
    let side = side.min(1) as usize;
    wear::broken(a, wear::an_arm(side)) && !wear::broken(a, wear::an_arm(1 - side))
}

/// The hand the ball goes to first: the better one, if there is still something to it.
pub fn own_hand(a: &Athlete) -> u32 {
    let own = a.left.min(1);
    if loose(a, own) { 1 - own } else { own }
}

/// What there is of all of it just now, worn and tired as it is.
fn now(a: &mut Athlete) {
    let mut live = std::array::from_fn(|k| traits::live(&a.top, &a.gap, &a.at, a.form, k));
    wear::left(a, &mut live);
    a.live = live;
}

/// Its traits wander on, and the one that is asked for most is the one that shows.
fn range(a: &mut Athlete, rng: &mut Rng, dt: f32) {
    Wander { at: &mut a.at, goes: &mut a.goes, to: &mut a.to }.step(rng, dt);
    now(a);
    a.shown_for += dt;
    let best = (0..traits::COUNT).fold(0, |b, k| if a.effort[k] > a.effort[b] { k } else { b });
    let now = a.shows as usize % traits::COUNT;
    if best != now && a.effort[best] > a.effort[now] + 0.12 && a.shown_for > 0.35 {
        (a.shows, a.shown_for) = (best as u32, 0.0);
    }
}

/// Where it is drawn, and whether its lamps are on.
fn shown(w: &mut World, m: &Man, s: &DollShape, waits: bool) {
    let mid = &m.b[PELVIS];
    // (The lamps on its hands are on from when the ball is theirs.)
    if let Some(a) = w.get_mut::<Animator>(m.e) {
        a.clip = 1 + (m.a.carries != 0 && !waits) as u32;
    }
    w.insert(m.e, Transform { pos: mid.x.pos - mid.r * s.limbs[PELVIS].mid, rot: mid.r, scale: 1.0 });
    w.insert(m.e, mid.v);
    w.insert(m.e, m.a);
}

/// Buttons a throw goes by, and whom to.
pub const TO: [(u32, u32); 5] = [(A, 1), (X, 2), (Y, 3), (B, 4), (FIFTH | RB, eleven::TIGHT)];
