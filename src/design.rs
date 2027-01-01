//! Plays that are drawn rather than called by one of a few formations: where each of the eleven stands, what they do, who
//! gets the ball out of the middle, and from whom to whom it goes after that. Whoever has it runs, throws, gives it away or
//! makes up their mind on the way. Those that come with the game are written down in `plays/plays.txt`; what somebody draws
//! is kept the same way ([`crate::books`]).

use crate::body::top_speed;
use crate::eleven::{self, Block, CENTER, GUARDS, Kind, TACKLES, TIGHT, called};
use crate::mind::{Order, along};
use crate::play::{LIVE, Man, Play, WIDE};
use crate::seven::{self, END, Place, RUNNER};
use crate::toss;
use crate::traits::{INTELLIGENCE, Job, VISION};
use crate::{DOWN, UP};
use glam::Vec3;
use russet_core::components::Rng;
use russet_core::muscle::level;
use serde::{Deserialize, Serialize};

/// Which slot each of the eleven has, and what they are called for short: who throws, the two wide ones, the one between,
/// the runner, the tight end, and the five in the middle from left to right.
pub const SLOTS: [u32; 11] = [0, 1, 2, 3, RUNNER, TIGHT, TACKLES[0], GUARDS[0], CENTER, GUARDS[1], TACKLES[1]];
pub const SHORT: [&str; 11] = ["QB", "X", "Z", "H", "RB", "Y", "LT", "LG", "C", "RG", "RT"];
pub const MOST_STEPS: usize = 5;
/// So many corners a way can have.
pub const CORNERS: usize = 4;

/// Which of the eleven has this slot.
pub fn who(slot: u32) -> Option<usize> {
    SLOTS.iter().position(|s| *s == slot)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Does {
    /// In the way of theirs: on the line, in front of whoever runs, or out wide.
    #[default]
    Blocks,
    /// Runs his way, and a pass may go to him.
    Runs,
}

/// One of the eleven: where he stands (so far from the line, and across), what he does, and which way he runs (places
/// from the line on; never more than [`CORNERS`]). For whoever is to run with the ball it is the way he takes with it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Spot {
    pub at: [f32; 2],
    #[serde(default)]
    pub does: Does,
    #[serde(default)]
    pub way: Vec<[f32; 2]>,
    /// Where he is on his way by when the ball is snapped, if he goes in motion.
    #[serde(default)]
    pub moves: Option<[f32; 2]>,
}

/// Whose ball it is for a while, and what he may do with it. If there is another step after it, he may give it to whoever
/// that is about: at once if he may do nothing else, or if that looks better to him.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Step {
    pub who: u8,
    #[serde(default)]
    pub runs: bool,
    #[serde(default)]
    pub throws: bool,
    /// Whom he looks as if he gave it to first.
    #[serde(default)]
    pub fakes: Option<u8>,
    /// It goes through the air to the next one, not from hand to hand, and no sooner than this after he has it (s).
    #[serde(default)]
    pub tosses: bool,
    #[serde(default)]
    pub after: f32,
}

/// A whole play.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Design {
    pub name: String,
    /// What the formation is called.
    pub from: String,
    pub men: Vec<Spot>,
    /// Who snaps it, and who gets it.
    pub snap: [u8; 2],
    pub steps: Vec<Step>,
    /// Whom the passer looks at first.
    #[serde(default)]
    pub first: Option<u8>,
    /// How the line blocks a run ([`Block`], from 1 on; 0: whatever fits).
    #[serde(default)]
    pub line: u8,
}

/// [`Play::stage`]: it went another way than it was drawn.
pub const OFF: u32 = 99;

impl Design {
    /// What kind of a play it is, for whoever calls it and for the list.
    pub fn kind(&self) -> Kind {
        let throws = self.steps.iter().any(|s| s.throws);
        let runs = self.steps.iter().any(|s| s.runs && !s.throws);
        let picks = self.steps.iter().enumerate().any(|(k, s)| s.runs && k + 1 < self.steps.len());
        match (throws, runs) {
            (true, true) => Kind::Rpo,
            (true, false) if self.steps.len() > 1 || self.steps[0].fakes.is_some() => Kind::Fake,
            (true, false) => Kind::Pass,
            _ if picks => Kind::Read,
            _ => Kind::Run,
        }
    }

    /// Whether anything about it can't be; in words, for whoever draws it.
    pub fn wrong(&self) -> Option<String> {
        let n = |k: u8| SHORT.get(k as usize).copied().unwrap_or("NOBODY");
        if self.men.len() != 11 || self.snap.iter().chain(self.steps.iter().map(|s| &s.who)).any(|k| *k > 10) || self.steps.iter().any(|s| s.fakes.is_some_and(|k| k > 10)) {
            return Some("A PLAY NEEDS ELEVEN PLAYERS".into());
        }
        if self.snap[0] == self.snap[1] {
            return Some(format!("{} CAN'T SNAP IT TO THEMSELVES", n(self.snap[0])));
        }
        let at = self.men[self.snap[0] as usize].at;
        if at[1].abs() > 0.3 || at[0] < -0.9 {
            return Some(format!("{} SNAPS IT, SO THEY HAVE TO STAND AT THE BALL", n(self.snap[0])));
        }
        match self.steps.first() {
            None => return Some("NOBODY HAS THE BALL AFTER THE SNAP".into()),
            Some(s) if s.who != self.snap[1] => return Some(format!("THE SNAP GOES TO {}, SO THEIR STEP COMES FIRST", n(self.snap[1]))),
            _ => {}
        }
        if self.steps.len() > MOST_STEPS {
            return Some("TOO MANY HANDOFFS IN ONE PLAY".into());
        }
        if self.steps.windows(2).any(|w| w[0].who == w[1].who) {
            return Some("A PLAYER CAN'T HAND THE BALL TO THEMSELVES".into());
        }
        if let Some(s) = self.steps.last().filter(|s| !s.runs && !s.throws) {
            return Some(format!("{} HAS THE BALL BUT NO ACTION", n(s.who)));
        }
        if self.steps.iter().any(|s| s.throws) && !(0..11).any(|k| self.catches(k)) {
            return Some("SOMEBODY THROWS, BUT NOBODY RUNS A ROUTE".into());
        }
        for (i, a) in self.men.iter().enumerate() {
            if a.at[0] > -0.35 || a.at[1].abs() > WIDE - 0.6 {
                return Some(format!("{} STANDS OFF SIDE", SHORT[i]));
            }
            if a.way.len() > CORNERS {
                return Some(format!("{}'S ROUTE HAS TOO MANY CORNERS", SHORT[i]));
            }
            if let Some(j) = (0..i).find(|j| apart(a.at, self.men[*j].at) < NEXT) {
                return Some(format!("{} AND {} ARE TOO CLOSE TOGETHER", SHORT[j], SHORT[i]));
            }
        }
        None
    }

    /// Whether a pass may go to this one of them: he runs a route, and doesn't throw it himself at the end.
    pub fn catches(&self, k: usize) -> bool {
        let m = &self.men[k];
        m.does == Does::Runs && !m.way.is_empty() && !self.steps.iter().rposition(|s| s.throws).is_some_and(|t| self.steps[t].who as usize == k)
    }

    /// Whether all he does is block, somewhere he goes first or right where he is. (Somebody with no way to run can't do
    /// anything else.)
    pub fn blocks(&self, k: usize) -> bool {
        self.men[k].does == Does::Blocks || self.men[k].way.is_empty()
    }

    /// The first step of `from` on where somebody does more with it than to give it away.
    fn next(&self, from: usize) -> Option<&Step> {
        self.steps.iter().skip(from).find(|s| s.runs || s.throws)
    }

    /// Is it blocked like a run, when it has got as far as step `k`?
    fn run(&self, k: usize) -> bool {
        self.next(k).is_none_or(|s| !s.throws)
    }

    /// Where it is to go through when it has got that far (across), as it is drawn.
    fn hole(&self, k: usize) -> f32 {
        let s = self.steps.iter().skip(k).rfind(|s| s.runs && !self.men[s.who as usize].way.is_empty()).or_else(|| self.steps.iter().skip(k).find(|s| s.runs)).filter(|_| self.run(k) || either(self, k)).or_else(|| self.next(k));
        s.map_or(1.0, |s| self.through(s))
    }
    /// Where this one goes through with it.
    fn through(&self, s: &Step) -> f32 {
        let m = &self.men[s.who as usize];
        let mut was = m.moves.unwrap_or(m.at);
        for q in &m.way {
            if q[0] >= 0.4 {
                let u = ((0.4 - was[0]) / (q[0] - was[0]).max(0.1)).clamp(0.0, 1.0);
                return was[1] + (q[1] - was[1]) * u;
            }
            was = *q;
        }
        // (Not drawn that far: on the way he was going.)
        if m.way.is_empty() { if was[1].abs() > 0.4 { -was[1].signum() * 1.2 } else { 1.2 } } else { was[1] * 1.1 }
    }

    fn block(&self) -> Block {
        match self.line {
            1 => Block::Inside,
            2 => Block::Outside,
            3 => Block::Power,
            4 => Block::Counter,
            _ => if self.hole(0).abs() > 3.4 { Block::Outside } else { Block::Inside },
        }
    }

    /// The same as the rest of the game knows plays ([`eleven::Call`]).
    pub fn call(self) -> eleven::Call {
        let d: &'static Design = Box::leak(Box::new(self));
        eleven::Call {
            name: &d.name,
            from: eleven::DRAWN,
            kind: d.kind(),
            block: d.block(),
            to: 1.0,
            routes: [&[]; 5],
            snap: d.snap.map(|k| SLOTS[k as usize]),
            first: d.first.map(|k| k as usize),
            design: Some(d),
        }
    }

    /// One of the plays with a formation of its own, drawn out: to be changed into something else.
    pub fn of(c: &eleven::Call, k: u32) -> Design {
        if let Some(d) = c.design {
            return d.clone();
        }
        let p = Play { eleven: 1, call: k, line: 0.0, first: 9.0, down: 1, ..Default::default() };
        let all = eleven::line_up(&p);
        let find = |slot: u32| all.iter().find(|l| l.slot == slot);
        let mut men: Vec<Spot> = SLOTS.iter().map(|s| find(*s).map_or(Spot::default(), |l| {
            let runs = !l.path.is_empty() && matches!(l.job, Job::Receiver | Job::Runner) && !(matches!(c.kind, Kind::Run | Kind::Read) && l.slot != RUNNER);
            Spot { at: [(l.at.x * 10.0).round() / 10.0, (l.at.z * 10.0).round() / 10.0], does: if runs { Does::Runs } else { Does::Blocks }, way: if runs { short(&l.path) } else { Vec::new() }, moves: None }
        })).collect();
        let (q, r) = (0u8, 4u8);
        let give = Step { who: q, ..Default::default() };
        let run = Step { who: r, runs: true, ..Default::default() };
        let throw = Step { who: q, throws: true, ..Default::default() };
        let mut snap = [8, 0];
        let steps = match c.kind {
            Kind::Run => vec![give, run],
            Kind::Read => {
                // (The other way round: he runs, and gives it away if he had better.)
                men[0].way = vec![[-2.5, -men[4].way.last().map_or(1.0, |q| q[1]).signum() * 4.0], [3.0, -men[4].way.last().map_or(1.0, |q| q[1]).signum() * 5.0]];
                vec![Step { runs: true, ..give }, run]
            }
            Kind::Rpo => vec![Step { throws: true, ..give }, run],
            Kind::Fake => vec![Step { fakes: Some(r), ..throw }],
            Kind::Pass => vec![throw],
        };
        if matches!(c.kind, Kind::Run | Kind::Read | Kind::Rpo) {
            men[4].does = Does::Blocks;
        }
        if c.snap != [CENTER, 0] {
            snap = c.snap.map(|s| who(s).unwrap_or(0) as u8);
        }
        let near = 2u8;
        let first = c.first.filter(|_| c.kind != Kind::Run).map(|f| [near, 1, 3, 4, 5][f.min(4)]);
        Design { name: c.name.into(), from: eleven::FORMATIONS[c.from as usize].into(), men, snap, steps, first, line: match c.block { Block::Inside => 1, Block::Outside => 2, Block::Power => 3, Block::Counter => 4 } }
    }
}

/// How near to each other two of them can stand (m).
pub const NEXT: f32 = 0.88;
fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// A way as it is drawn: what goes on to the end of the field ends where that is plain.
fn short(way: &[[f32; 2]]) -> Vec<[f32; 2]> {
    way.iter().map(|q| [(q[0].min(24.0) * 10.0).round() / 10.0, (q[1] * 10.0).round() / 10.0]).collect()
}

// ---- Written down.

/// The routes that have a name: places so far up the field and so far towards the middle from where he stands, for a
/// break after `d` metres (0: where it is usual).
pub const NAMED: [(&str, f32); 21] = [
    ("GO", 0.0), ("SLANT", 2.5), ("OUT", 9.0), ("IN", 10.0), ("POST", 11.0), ("CORNER", 10.0), ("CURL", 10.5), ("HITCH", 5.0), ("COMEBACK", 13.0), ("FLAT", 1.5), ("DRAG", 2.5),
    ("CROSS", 6.5), ("SEAM", 0.0), ("WHEEL", 1.0), ("FADE", 0.0), ("BUBBLE", 0.0), ("SWING", 0.0), ("SCREEN", 0.0), ("WHIP", 4.0), ("ANGLE", 2.0), ("SIT", 4.5),
];
pub fn route(name: &str, d: f32) -> Option<Vec<[f32; 2]>> {
    let usual = NAMED.iter().find(|n| n.0 == name)?.1;
    let d = if d > 0.0 { d } else { usual };
    Some(match name {
        "GO" => vec![[24.0, 0.0]],
        "SEAM" => vec![[6.0, 1.0], [24.0, 1.0]],
        "FADE" => vec![[5.0, -1.0], [22.0, -2.4]],
        "SLANT" => vec![[d, 0.0], [d + 9.0, 7.5]],
        "OUT" => vec![[d, 0.0], [d + 0.8, -8.0]],
        "IN" => vec![[d, 0.0], [d + 0.5, 10.0]],
        "POST" => vec![[d, 0.0], [d + 12.0, 6.3]],
        "CORNER" => vec![[d, 0.0], [d + 11.0, -7.6]],
        "CURL" | "HITCH" | "SIT" => vec![[d, 0.0], [d - 1.9, 1.0]],
        "COMEBACK" => vec![[d, 0.0], [d - 2.4, -2.6]],
        "FLAT" => vec![[d, -4.5], [d + 1.4, -9.5]],
        "DRAG" => vec![[d, 1.0], [d + 1.5, 13.0]],
        "CROSS" => vec![[d, 0.6], [d + 4.0, 14.0]],
        "WHEEL" => vec![[d - 1.4, -5.0], [d + 4.0, -7.6], [24.0, -8.2]],
        "BUBBLE" => vec![[-1.9, -4.5], [2.4, -7.8]],
        "SWING" => vec![[-5.0, -4.6], [-2.0, -8.6]],
        "SCREEN" => vec![[-4.4, -5.6], [-3.8, -8.8]],
        "WHIP" => vec![[d, 2.4], [d + 0.6, -5.4]],
        "ANGLE" => vec![[d, -3.4], [d + 7.0, 3.0]],
        _ => return None,
    })
}

/// That route for somebody who stands `at`; `out`: which side of him is away from the middle (0: whichever it is).
pub fn laid(name: &str, d: f32, at: [f32; 2], out: f32) -> Option<Vec<[f32; 2]>> {
    let s = if out != 0.0 { out.signum() } else if at[1].abs() > 0.05 { at[1].signum() } else { 1.0 };
    let edge = WIDE - 1.3;
    Some(route(name, d)?.into_iter().map(|[x, z]| [x, (at[1] - s * z).clamp(-edge, edge)]).collect())
}

/// Where the eleven stand in the formations that have a name (the five in the middle are always the same, unless it says).
pub fn formation(name: &str) -> Option<Vec<[f32; 2]>> {
    let (six, five): ([[f32; 2]; 6], Option<[[f32; 2]; 5]>) = match name {
        "GUN SPREAD" => ([[-5.0, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.4, 7.2], [-5.2, -1.9], [-0.9, -3.55]], None),
        "GUN DOUBLES" => ([[-5.0, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.4, 7.2], [-5.2, 1.9], [-1.4, -7.4]], None),
        "GUN TRIPS" => ([[-5.0, 0.0], [-0.7, -14.0], [-0.7, 16.0], [-1.4, 10.4], [-5.2, -1.9], [-1.0, 5.4]], None),
        "GUN BUNCH" => ([[-5.0, 0.0], [-0.7, -14.0], [-1.6, 9.4], [-1.6, 6.6], [-5.2, -1.9], [-0.8, 8.0]], None),
        "GUN EMPTY" => ([[-5.0, 0.0], [-0.7, -15.0], [-0.7, 16.0], [-1.4, 10.6], [-1.4, -7.8], [-0.9, 4.6]], None),
        "GUN TWINS" => ([[-5.0, 0.0], [-0.7, -15.0], [-1.4, -10.8], [-1.4, 7.4], [-5.2, 1.9], [-0.9, 3.55]], None),
        "PISTOL" => ([[-3.7, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.4, 7.2], [-6.7, 0.0], [-0.9, -3.55]], None),
        "PISTOL WING" => ([[-3.7, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.9, 4.7], [-6.7, 0.0], [-0.9, 3.55]], None),
        "ACE" => ([[-1.55, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.6, 5.4], [-6.4, 0.0], [-0.9, 3.55]], None),
        "ACE TIGHT" => ([[-1.55, 0.0], [-0.7, -8.0], [-0.7, 8.0], [-1.8, -4.8], [-6.4, 0.0], [-0.9, 3.55]], None),
        "I FORM" => ([[-1.55, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-4.1, 0.1], [-6.6, 0.0], [-0.9, 3.55]], None),
        "STRONG I" => ([[-1.55, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-4.1, 1.7], [-6.6, 0.0], [-0.9, 3.55]], None),
        "WISHBONE" => ([[-1.55, 0.0], [-0.7, -15.0], [-6.0, 2.0], [-6.0, -2.0], [-4.4, 0.0], [-0.9, 3.55]], None),
        "FLEXBONE" => ([[-1.55, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.9, 4.5], [-4.7, 0.0], [-1.9, -4.5]], None),
        "FULL HOUSE" => ([[-1.55, 0.0], [-0.9, -4.0], [-5.6, 2.2], [-5.6, -2.2], [-6.0, 0.0], [-0.9, 3.55]], None),
        "GOAL LINE" => ([[-1.55, 0.0], [-0.9, -3.7], [-1.3, 4.9], [-4.1, 0.1], [-6.4, 0.0], [-0.9, 3.55]], None),
        "WILDCAT" => ([[-0.9, -13.0], [-1.6, -6.6], [-0.7, 15.0], [-1.9, 4.7], [-5.0, 0.0], [-0.9, 3.55]], None),
        "RB UNDER CENTER" => ([[-5.6, -2.6], [-0.7, -15.0], [-0.7, 15.0], [-1.4, 7.2], [-1.55, 0.0], [-0.9, 3.55]], None),
        "SWINGING GATE" => ([[-5.0, 0.0], [-0.8, -17.0], [-0.7, 13.0], [-2.6, -13.4], [-5.2, 1.9], [-0.9, -15.4]], Some([[-0.75, -14.2], [-0.75, -13.0], [-0.55, 0.0], [-0.75, -11.8], [-0.75, -10.6]])),
        "TACKLE OVER" => ([[-5.0, 0.0], [-0.7, -15.0], [-0.7, 15.0], [-1.4, 7.2], [-5.2, -1.9], [-0.9, -2.35]], Some([[-0.95, 3.55], [-0.75, -1.15], [-0.55, 0.0], [-0.75, 1.15], [-0.95, 2.35]])),
        _ => return None,
    };
    Some(six.into_iter().chain(five.unwrap_or(LINE)).collect())
}
/// The five in the middle.
pub const LINE: [[f32; 2]; 5] = [[-0.95, -2.35], [-0.75, -1.15], [-0.55, 0.0], [-0.75, 1.15], [-0.95, 2.35]];
pub const NAMES: [&str; 20] = [
    "GUN SPREAD", "GUN DOUBLES", "GUN TRIPS", "GUN BUNCH", "GUN EMPTY", "GUN TWINS", "PISTOL", "PISTOL WING", "ACE", "ACE TIGHT", "I FORM", "STRONG I", "WISHBONE", "FLEXBONE", "FULL HOUSE", "GOAL LINE", "WILDCAT",
    "RB UNDER CENTER", "SWINGING GATE", "TACKLE OVER",
];

/// One play out of a line of text: `NAME | FORMATION | who gets it and what he does with it | what the others do`.
///
/// `C>QB; QB hands; H runs` is a sweep: whoever hands or tosses it gives it to the next one there. `QB runs tosses 0.6;
/// RB runs` is an option, `QB fakes RB throws` looks like a run first. The others: `X slant`, `RB swing left`, `Z post 9`,
/// `LG way -2 3, 4 5` (blocks after that), `H runs -5 6, 2 10` (a route of its own), `H motion -5.4 2`; whoever isn't
/// there blocks. `first Z` is whom the passer looks at first, `line power` how the line blocks.
pub fn read(text: &str) -> Result<Design, String> {
    let part: Vec<&str> = text.split('|').map(str::trim).collect();
    let [name, from, ball, rest] = part[..] else { return Err(format!("{text}: four parts")) };
    let bad = |what: &str| format!("{name}: {what}");
    let at = formation(from).ok_or_else(|| bad(from))?;
    let man = |t: &str| SHORT.iter().position(|s| *s == t).ok_or_else(|| bad(t));
    let mut d = Design { name: name.into(), from: from.into(), men: at.into_iter().map(|at| Spot { at, ..Default::default() }).collect(), ..Default::default() };
    let mut steps = ball.split(';').map(str::trim);
    let (a, b) = steps.next().and_then(|s| s.split_once('>')).ok_or_else(|| bad("who snaps it"))?;
    d.snap = [man(a)? as u8, man(b)? as u8];
    for s in steps {
        let mut w = s.split_whitespace();
        let mut step = Step { who: man(w.next().unwrap_or(""))? as u8, ..Default::default() };
        while let Some(t) = w.next() {
            match t {
                "runs" => step.runs = true,
                "throws" => step.throws = true,
                "hands" => step.tosses = false,
                "tosses" => step.tosses = true,
                "fakes" => step.fakes = Some(man(w.next().unwrap_or(""))? as u8),
                t => step.after = t.parse().map_err(|_| bad(t))?,
            }
        }
        d.steps.push(step);
    }
    let two = |t: &str| -> Result<[f32; 2], String> {
        let v: Vec<f32> = t.split_whitespace().map(|x| x.parse().map_err(|_| bad(t))).collect::<Result<_, _>>()?;
        if let [a, b] = v[..] { Ok([a, b]) } else { Err(bad(t)) }
    };
    for s in rest.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let (a, what) = s.split_once(' ').ok_or_else(|| bad(s))?;
        let what = what.trim();
        match a {
            "first" => { d.first = Some(man(what)? as u8); continue }
            "line" => { d.line = match what { "inside" => 1, "outside" => 2, "power" => 3, "counter" => 4, _ => return Err(bad(what)) }; continue }
            _ => {}
        }
        let k = man(a)?;
        let (how, list) = what.split_once(' ').unwrap_or((what, ""));
        let m = &mut d.men[k];
        match how {
            "at" => m.at = two(list)?,
            "motion" => m.moves = Some(two(list)?),
            "way" => m.way = list.split(',').map(two).collect::<Result<_, _>>()?,
            "runs" => (m.does, m.way) = (Does::Runs, list.split(',').map(two).collect::<Result<_, _>>()?),
            _ => {
                let (mut deep, mut out) = (0.0, 0.0);
                for t in list.split_whitespace() {
                    match t {
                        "left" => out = -1.0,
                        "right" => out = 1.0,
                        t => deep = t.parse().map_err(|_| bad(t))?,
                    }
                }
                m.way = laid(&how.to_uppercase(), deep, m.moves.unwrap_or(m.at), out).ok_or_else(|| bad(how))?;
                m.does = Does::Runs;
            }
        }
    }
    match d.wrong() {
        Some(w) => Err(bad(&w)),
        None => Ok(d),
    }
}

// ---- On the field.

/// The play that is called, if it is one of these.
pub fn of(p: &Play) -> Option<&'static Design> {
    if p.eleven == 0 || p.kick != 0 { None } else { called(p).design }
}
/// The sign of everything that goes across.
fn side(p: &Play) -> f32 {
    if p.flip == 0 { 1.0 } else { -1.0 }
}
pub const NONE: u32 = 99;
/// Which button throws to whom (a slot; [`NONE`]: to no one). Whoever has one in the usual plays keeps it; who else
/// may catch it in a drawn one gets what is left.
pub fn to(p: &Play) -> [(u32, u32); 5] {
    let mut out = crate::play::TO;
    let Some(d) = of(p) else { return out };
    let has = |slot: u32| who(slot).is_some_and(|k| d.catches(k));
    let mut more = (0..11).filter(|k| d.catches(*k) && !crate::play::TO.iter().any(|t| t.1 == SLOTS[*k])).map(|k| SLOTS[k]);
    for t in out.iter_mut().filter(|t| !has(t.1)) {
        t.1 = more.next().unwrap_or(NONE);
    }
    out
}
/// How far it has got, if it goes as it is drawn.
fn step<'a>(p: &Play, d: &'a Design) -> Option<&'a Step> {
    d.steps.get(p.stage as usize)
}

/// Whether a pass may go to this slot now.
pub fn catches(p: &Play, slot: u32) -> bool {
    match of(p) {
        // (Whoever still is to have it before that has something else to do.)
        Some(d) => who(slot).is_some_and(|k| d.catches(k) && !d.steps.iter().skip(p.stage as usize).any(|s| s.who as usize == k)),
        None => eleven::eligible(slot),
    }
}
pub fn first(p: &Play, d: &Design, slot: u32) -> bool {
    p.kick == 0 && d.first.is_some() && d.first == who(slot).map(|k| k as u8)
}

/// Whether whoever has it in step `k` may throw it, or else let the next one take it out of his hands.
fn either(d: &Design, k: usize) -> bool {
    d.steps.get(k).is_some_and(|s| s.throws && !s.tosses) && k + 1 < d.steps.len()
}
/// Is it blocked like a run just now? (Also as long as he hasn't said whether he throws it.)
pub fn runs(p: &Play, d: &Design) -> bool {
    p.stage == OFF || d.run(p.stage as usize) || p.faked == 0 && either(d, p.stage as usize)
}
/// Does it look like one, to whoever doesn't know better? As long as it isn't whose turn it is to throw.
pub fn sells(p: &Play, d: &Design) -> bool {
    runs(p, d) || step(p, d).is_some_and(|s| !s.throws || s.fakes.is_some() && p.faked == 0)
}
/// Nobody who could throw it is there.
pub fn only_runs(d: &Design) -> bool {
    !d.steps.iter().any(|s| s.throws)
}
/// Is there somebody right behind him who blocks for whoever runs?
pub fn leads(d: &Design, slot: u32) -> bool {
    who(slot).is_some_and(|k| { let m = &d.men[k]; d.blocks(k) && m.at[0] < -2.2 && m.at[1].abs() < 6.0 && !d.steps.iter().any(|s| s.who as usize == k) })
}
/// Both of them behind him, one in front of the other.
pub fn heavy(d: &Design) -> bool {
    d.men[3].at[0] < -2.5 && d.men[3].at[1].abs() < 2.5
}

/// The side with more of those who may catch it (1: to the right), the one the tight end is on, and the one it goes to.
pub fn sides(p: &Play, d: &Design) -> (f32, f32, f32) {
    let f = side(p);
    let more: f32 = (0..6).filter(|k| *k != d.snap[1] as usize).map(|k| d.men[k].at[1].clamp(-1.0, 1.0)).sum();
    let s = if more < -0.5 { -f } else { f };
    let t = if d.men[5].at[1].abs() < 0.3 { s } else { f * d.men[5].at[1].signum() };
    let h = hole(p, d);
    (s, t, if h.abs() < 0.05 { t } else { h.signum() })
}
/// Where it is to go through (z).
pub fn hole(p: &Play, d: &Design) -> f32 {
    if let Some(s) = step(p, d).filter(|s| p.faked != 0 && s.runs && !s.tosses) {
        return side(p) * d.through(s);
    }
    hole_of(p, d, if p.stage == OFF { d.steps.len() - 1 } else { p.stage as usize })
}
fn hole_of(p: &Play, d: &Design, k: usize) -> f32 {
    side(p) * d.hole(k)
}

/// Where somebody goes, from the table to the field; `on`: what doesn't come back goes on for as long as there is field.
fn ways(p: &Play, m: &Spot, on: bool) -> Vec<[f32; 2]> {
    let f = side(p);
    let (edge, deep) = (WIDE - 1.3, END - 1.6);
    let mut way: Vec<[f32; 2]> = m.way.iter().take(CORNERS).map(|q| [(p.line + q[0]).min(deep), (f * q[1]).clamp(-edge, edge)]).collect();
    let n = way.len();
    if !on || n == 0 {
        return way;
    }
    let from = m.moves.unwrap_or(m.at);
    let was = if n > 1 { m.way[n - 2] } else { from };
    let leg = [m.way[n - 1][0] - was[0], f * (m.way[n - 1][1] - was[1])];
    let long = (leg[0] * leg[0] + leg[1] * leg[1]).sqrt();
    // (Out of the backfield only a little further.)
    let short = m.way[n - 1][0] < 1.0;
    if leg[0] >= -0.4 && long > 0.5 {
        let end = way[n - 1];
        let mut far = if short { 6.0f32 } else { 90.0 };
        for (at, by, lo, hi) in [(end[0], leg[0] / long, -deep, deep), (end[1], leg[1] / long, -edge, edge)] {
            if by.abs() > 1e-3 {
                far = far.min(((if by > 0.0 { hi } else { lo }) - at) / by);
            }
        }
        way[n - 1] = [end[0] + leg[0] / long * far.max(0.0), end[1] + leg[1] / long * far.max(0.0)];
    }
    way
}

/// Those who attack: everybody's place. Also who of them is outside on both sides, who is next to those, and who else may
/// catch it, by slot, for whoever has to cover them.
pub fn line_up(p: &Play, d: &Design) -> (Vec<Place>, [u32; 5]) {
    let f = side(p);
    let lead = heavy(d);
    let out: Vec<Place> = d.men.iter().enumerate().map(|(k, m)| {
        let slot = SLOTS[k];
        let near = m.at[1].abs() < 5.8 && m.at[0] > -2.2;
        let job = match k {
            0 => Job::Passer,
            _ if d.blocks(k) && (near || k > 5) && !d.steps.iter().any(|s| s.who as usize == k) => Job::Blocker,
            4 => Job::Runner,
            _ => Job::Receiver,
        };
        let which = match k { 0 => 3, 1 => 6, 2 => 5, 3 => if lead { crate::wear::LEADS } else { 4 }, 4 => 2, 5 => 10, 6 => 8, 7 => 0, 8 => 7, 9 => 1, _ => 9 };
        // (With the ball he takes his way as it is drawn, and looks for himself after that.)
        let with = d.steps.iter().any(|s| s.who as usize == k && (s.runs || s.throws));
        let at = Vec3::new((p.line + m.at[0]).clamp(-END + 1.0, END - 1.5), 0.0, f * m.at[1]);
        Place { slot, team: 0, job, which, at, path: ways(p, m, m.does == Does::Runs && !with), marks: None, duty: 0, zone: [0.0; 3] }
    }).collect();
    // From left to right, whoever may catch it; if that aren't five, whoever else stands furthest out.
    let mut may: Vec<usize> = (0..11).filter(|k| *k != d.snap[0] as usize && (d.catches(*k) || (1..6).contains(k))).collect();
    may.sort_by_key(|k| (!d.catches(*k), !(1..6).contains(k), -(d.men[*k].at[1].abs() * 100.0) as i32));
    may.truncate(5);
    may.sort_by(|a, b| (f * d.men[*a].at[1]).total_cmp(&(f * d.men[*b].at[1])));
    let (left, right) = (may.remove(0), may.pop().unwrap_or(0));
    // (Whoever comes out of the backfield belongs to those who start in the middle.)
    may.sort_by_key(|k| (d.men[*k].at[0] < -2.4, -(d.men[*k].at[1].abs() * 100.0) as i32));
    (out, [left, right, may[0], may[1], may[2]].map(|k| SLOTS[k]))
}

/// Where whoever is in motion has to be when it is snapped.
pub fn motion(p: &Play, slot: u32) -> Option<Vec3> {
    let d = of(p)?;
    let to = d.men[who(slot)?].moves?;
    Some(Vec3::new(p.line + to[0], 0.0, side(p) * to[1]))
}
/// Whether somebody still has to go in motion or is on his way, now that it is to be snapped.
pub fn moves(men: &[Man], p: &mut Play) -> bool {
    let Some(d) = of(p).filter(|d| d.men.iter().any(|m| m.moves.is_some())) else { return false };
    if p.moved == 0 {
        (p.moved, p.staged) = (1, p.clock);
    }
    // (Whoever is in his way for good: it is snapped all the same.)
    p.clock - p.staged < 4.0 && d.men.iter().enumerate().filter(|(_, m)| m.moves.is_some()).any(|(k, m)| {
        let Some(x) = men.iter().find(|x| x.a.team == 0 && x.a.slot == SLOTS[k]) else { return false };
        let Some(to) = motion(p, SLOTS[k]) else { return false };
        let from = Vec3::new(p.line + m.at[0], 0.0, side(p) * m.at[1]);
        let left = to - level(x.com);
        // (There, or by.)
        left.length() > 0.8 && left.dot(to - from) > 0.0 && x.a.mode == UP
    })
}
/// And how he goes there: round the others. (Once he is there he waits for the ball, should it not come yet.)
pub fn trots(men: &[Man], i: usize, p: &Play) -> Option<[Vec3; 2]> {
    let m = &men[i];
    if p.moved == 0 || m.a.team != 0 {
        return None;
    }
    let to = motion(p, m.a.slot)?;
    let (left, course) = (to - level(m.com), to - Vec3::new(m.a.post[0], 0.0, m.a.post[1]));
    if left.dot(course) <= 0.0 || left.length() < 0.35 {
        return Some([(left * 2.4).clamp_length_max(2.0), Vec3::X]);
    }
    let way = left.normalize_or(Vec3::Z);
    Some([crate::traffic::steers(men, i, way * (2.6 * left.length() + 2.6).min(5.6), 0.80, |x| x.a.mode == UP), way])
}

/// Follows whose ball it is, step by step, before anybody thinks.
pub fn follow(men: &mut [Man], p: &mut Play) {
    let Some(d) = of(p) else { return };
    if p.phase != LIVE {
        return;
    }
    if p.clock < 0.02 {
        (p.stage, p.staged, p.faked) = (0, 0.0, 0);
        settle(men, p, d);
    }
    let Some(c) = men.iter().position(|m| m.a.carries != 0) else { return };
    if p.stage == OFF {
        return;
    }
    let k = who(men[c].a.slot).filter(|_| men[c].a.team == 0);
    let now = p.stage as usize;
    let is = |s: usize| d.steps.get(s).is_some_and(|x| Some(x.who as usize) == k);
    if !is(now) {
        p.stage = if is(now + 1) { now as u32 + 1 } else { OFF };
        (p.staged, p.faked) = (p.clock, 0);
        settle(men, p, d);
    }
    // (Is it in the hands of whoever is to run with it?)
    p.given = (p.stage == OFF || step(p, d).is_some_and(|s| s.runs) && runs(p, d)) as u32;
}

/// Who throws, and who doesn't any more.
fn settle(men: &mut [Man], p: &Play, d: &Design) {
    let still = |k: usize| d.steps.iter().skip(p.stage as usize).any(|s| s.who as usize == k);
    let now = step(p, d);
    for m in men.iter_mut().filter(|m| m.a.team == 0) {
        let Some(k) = who(m.a.slot) else { continue };
        if now.is_some_and(|s| s.who as usize == k && s.throws) {
            m.a.job = Job::Passer as u32;
            m.a.throws = -1.0;
        } else if m.a.job == Job::Passer as u32 && !still(k) {
            m.a.job = if !d.blocks(k) { Job::Receiver } else { Job::Runner } as u32;
        }
    }
}

/// How long whoever is to throw it has had to look by now (s), and how much of a hurry he is in because the others block for
/// something else.
pub fn has_had(p: &Play, d: &Design) -> (f32, f32) {
    let t = p.clock - p.staged;
    // (Whoever goes back to somebody and keeps it has looked on the way.)
    if p.faked != 0 && either(d, p.stage as usize) { (t + 1.1, 1.7) } else if p.faked != 0 { (t + 0.4, 0.0) } else { (t, 0.0) }
}

/// He only has it to give it away: a person's player does that by itself.
pub fn gives(p: &Play) -> bool {
    p.phase == LIVE && of(p).and_then(|d| step(p, d)).is_some_and(|s| !s.runs && !s.throws)
}
/// It is up to whoever has it whether somebody else gets it: he lets them have it, or he throws it or runs with it himself.
pub fn offers(p: &Play) -> bool {
    p.phase == LIVE && p.faked == 0 && of(p).is_some_and(|d| d.steps.len() > p.stage as usize + 1 && step(p, d).is_some_and(|s| (s.throws || s.runs) && !s.tosses && s.fakes.is_none()))
}
/// He may toss it on to whoever has it next in the play, or run with it himself.
pub fn tosses(p: &Play) -> bool {
    p.phase == LIVE && of(p).is_some_and(|d| d.steps.len() > p.stage as usize + 1 && step(p, d).is_some_and(|s| s.runs && s.tosses))
}
/// Whom it is meant for next.
pub fn next(men: &[Man], p: &Play) -> Option<usize> {
    let d = of(p)?;
    step(p, d)?;
    let slot = SLOTS[d.steps.get(p.stage as usize + 1)?.who as usize];
    men.iter().position(|m| m.a.team == 0 && m.a.slot == slot && m.a.mode == UP)
}

/// Can it get from `i` to `r` through the air now, and does nobody of theirs stand there?
fn clear(men: &[Man], i: usize, r: usize, p: &Play) -> bool {
    if !toss::may(men, i, r, p) {
        return false;
    }
    let (a, b) = (level(men[i].com), level(men[r].com));
    let long = (b - a).length().max(0.1);
    !men.iter().any(|f| {
        let e = level(f.com) - a;
        let along = e.dot(b - a) / long;
        f.a.team == 1 && f.a.mode != DOWN && along > 0.3 && along < long - 0.2 && (e - (b - a) * (along / long)).length() < 0.85
    })
}

/// What one of those who attack does behind the line. `c`: who has it. `None`: the same as in any other play.
pub fn think(men: &mut [Man], i: usize, c: usize, p: &mut Play, d: &Design, rng: &mut Rng) -> Option<Order> {
    let k = who(men[i].a.slot)?;
    let now = p.stage as usize;
    if c == i && !(toss::flies(p) && men[i].is(p.toss_to)) && !crate::snap::pending(p) {
        return holds(men, i, p, d, rng, false);
    }
    // (He threw it himself, or kept it: whoever came for it goes on as if he had it.)
    let pulled = p.faked != 0 && step(p, d).is_some_and(|s| !s.tosses && s.fakes.is_none()) && d.steps.get(now + 1).is_some_and(|s| s.who as usize == k);
    if pulled {
        return Some(eleven::stays_in(men, i, p).unwrap_or(Order { go: (Vec3::new(p.line - 0.6, 0.0, hole(p, d)) - level(men[i].com)).clamp_length_max(3.0), face: Vec3::X, ..Default::default() }));
    }
    let late = d.steps.iter().enumerate().skip(if p.stage == OFF { d.steps.len() } else { now }).find(|(_, s)| s.who as usize == k).map(|x| x.0);
    if let Some(j) = late {
        if j == now {
            // (On its way to him.)
            return Some(waits(men, i, p, d));
        }
        return comes(men, i, c, j, p, d);
    }
    if step(p, d).is_some_and(|s| s.fakes == Some(k as u8)) && p.faked == 0 && p.clock - p.staged < 1.6 {
        return Some(by(men, i, c, p, d));
    }
    let run = runs(p, d);
    let m = &d.men[k];
    if m.does == Does::Runs && !m.way.is_empty() {
        return if p.stage != OFF || d.steps.iter().any(|s| s.throws) { None } else { Some(eleven::stalks(men, i, p, men[c].com.z)) };
    }
    // Somewhere first, and then whoever is there.
    if !m.way.is_empty() && !d.steps.iter().any(|s| s.who as usize == k) && men[i].a.next < men[i].a.places {
        let me = &men[i];
        let near = seven::foes(men, 0, me.com).filter(|x| x.0 < 1.7 && men[x.1].com.x > me.com.x - 0.2 && p.clock > 0.5);
        if near.is_none() {
            let pace = top_speed(&me.a);
            let (go, done) = along(me, me.a.next as usize, level(me.com), 0.86 * pace);
            men[i].a.next += done as u32;
            return Some(Order { go, sprint: true, face: go * 0.6 + Vec3::X, ..Default::default() });
        }
        men[i].a.next = men[i].a.places;
    }
    let near = m.at[0] > -2.2 && m.at[1].abs() < 5.8;
    let hole = if p.stage == OFF { men[c].com.z } else { hole(p, d) };
    if d.steps.iter().any(|s| s.who as usize == k) {
        // He had it and gave it away.
        return Some(Order { go: Vec3::new(-0.6, 0.0, -hole.signum() * 2.0), ..Default::default() });
    }
    // (Drawn out there to block on a pass: that is where they do it, and not back in the pocket.)
    if let Some(q) = m.way.last().filter(|q| k < 6 && !run && q[1].abs() > 3.0) {
        let post = Vec3::new(p.line + q[0], 0.0, side(p) * q[1]);
        let foe = (0..men.len()).filter(|x| men[*x].a.team == 1 && men[*x].a.mode == UP && level(men[*x].com - post).length() < 5.0).min_by(|a, b| level(men[*a].com - men[i].com).length().total_cmp(&level(men[*b].com - men[i].com).length()));
        return Some(foe.map_or_else(|| Order { go: (post - level(men[i].com)).clamp_length_max(3.0), face: Vec3::X, ..Default::default() }, |x| seven::wall(men, i, x, level(men[c].com), 0.72)));
    }
    Some(match (near || k > 5, run) {
        (true, true) => eleven::digs(men, i, p, hole),
        (true, false) => eleven::protects(men, i, p),
        (false, true) if leads(d, SLOTS[k]) => eleven::digs(men, i, p, hole),
        (false, false) if m.at[0] < -2.2 => eleven::stays_in(men, i, p).unwrap_or(Order { go: (Vec3::new(p.line - 3.6, 0.0, men[i].com.z.clamp(-2.5, 2.5)) - level(men[i].com)).clamp_length_max(1.6), face: Vec3::X, ..Default::default() }),
        _ => eleven::stalks(men, i, p, hole),
    })
}

/// Whoever is about to get it out of the middle.
fn waits(men: &[Man], i: usize, p: &Play, d: &Design) -> Order {
    let m = &men[i];
    // (With somewhere to go he leans that way already.)
    let on = step(p, d).filter(|s| s.runs).and_then(|_| m.a.path.first()).filter(|_| m.a.places > 0).map_or(Vec3::ZERO, |q| (Vec3::new(q[0], 0.0, q[1]) - level(m.com)).normalize_or_zero() * 0.6);
    Order { go: on, face: Vec3::X, ..Default::default() }
}

/// Along his own way with it, and through the line where there is room.
fn lane(men: &mut [Man], i: usize, p: &Play, rng: &mut Rng, aim: f32) -> Order {
    let m = &men[i];
    let pace = top_speed(&m.a);
    if m.a.next < m.a.places && m.com.x < p.line + 0.5 {
        let (go, done) = along(m, m.a.next as usize, level(m.com), 0.94 * pace);
        let to = m.a.path[m.a.next.min(3) as usize];
        // (Whoever is right in it: round them, as with any run.)
        let near = seven::foes(men, 0, m.com).filter(|x| x.0 < 1.9 && level(men[x.1].com - m.com).dot(go) > 0.0);
        men[i].a.next += done as u32;
        if near.is_none() && to[0] < p.line + 0.6 {
            return Order { go, sprint: true, churn: true, ..Default::default() };
        }
    }
    eleven::carry(men, i, p, rng, aim)
}

/// Whoever has it. `hand`: a person's player, who does by himself only what he has it for.
pub fn holds(men: &mut [Man], i: usize, p: &mut Play, d: &Design, rng: &mut Rng, hand: bool) -> Option<Order> {
    let aim = if p.stage == OFF { men[i].com.z } else { hole(p, d) };
    let Some(s) = step(p, d).copied() else { return Some(eleven::carry(men, i, p, rng, aim)) };
    let t = p.clock - p.staged;
    let r = next(men, p);
    let danger = seven::foes(men, 0, men[i].com).map_or(9.0, |x| x.0);
    if let Some(f) = s.fakes.filter(|_| p.faked == 0) {
        // To whoever is to look as if he had it, the ball out to him, and back with it.
        let x = men.iter().position(|m| m.a.team == 0 && m.a.slot == SLOTS[f as usize] && m.a.mode == UP);
        let e = x.map(|x| level(men[x].com - men[i].com));
        if e.is_none_or(|e| e.length() < 1.05 && t > 0.15) || t > 1.5 || danger < 1.2 {
            (p.faked, p.staged) = (1, p.clock);
        } else if let Some(e) = e {
            let go = stand(p, &men[i]) - level(men[i].com);
            return Some(Order { holds: true, face: if e.length() < 3.4 { e } else { Vec3::X }, go: (go * 3.0).clamp_length_max(3.2), ..Default::default() });
        }
    }
    if (s.throws || s.runs) && !s.tosses && p.faked == 0 && s.fakes.is_none() && let Some(r) = r {
        // To the one who comes for it, and a look at the others on the way: he lets him have it, or he doesn't.
        let e = level(men[r].com - men[i].com);
        let near = e.length() < 1.35 && t > 0.08;
        let m = &men[i];
        let wits = m.a.live[INTELLIGENCE] / 99.0;
        // (A person says so with a button.)
        let keeps = if hand {
            false
        } else if s.throws {
            near && seven::best(men, i, p).map_or(-9.0, |x| x.1) > 3.1 - 0.5 * wits
        } else {
            // (Whoever is at the end on the side he would go to, and has nobody in front of him.)
            let side = -hole_of(p, d, p.stage as usize + 1).signum();
            let end = men.iter().filter(|x| x.a.team == 1 && x.a.job == Job::Rusher as u32 && x.com.z * side > 0.0).max_by(|a, b| a.com.z.abs().total_cmp(&b.com.z.abs()));
            near && end.is_some_and(|x| x.a.mode != UP || x.com.z.abs() < 2.9 && x.vel.z * side < -0.5)
        };
        if keeps || t > 2.4 || danger < 1.0 && t > 0.3 {
            (p.faked, p.staged) = (1, p.clock);
        } else if near && clear(men, i, r, p) {
            return Some(Order { toss: Some(r), face: e, go: stand(p, m) - level(m.com), ..Default::default() });
        } else {
            return Some(Order { holds: true, face: if e.length() < 3.4 { e } else { Vec3::X }, go: ((stand(p, m) - level(m.com)) * 3.0).clamp_length_max(3.2), ..Default::default() });
        }
    }
    if hand && (s.throws || s.runs) {
        return None;
    }
    // (What came of that stays so.)
    let r = r.filter(|_| s.tosses || !s.runs && !s.throws || hand);
    if s.throws {
        let mut o = seven::pocket(men, i, p, rng);
        let m = &men[i];
        if m.a.next < m.a.places && m.com.x < p.line - 1.0 && !o.churn {
            // Out of the pocket as it is drawn, his eyes up the field.
            let (go, done) = along(m, m.a.next as usize, level(m.com), 0.62 * top_speed(&m.a));
            if m.a.throws < 0.0 {
                o.go = go;
                o.sprint = false;
            }
            men[i].a.next += done as u32;
        }
        return Some(o);
    }
    let Some(r) = r else {
        if d.steps.len() > p.stage as usize + 1 && p.faked == 0 {
            // (Nobody there for it any more.)
            p.stage = OFF;
        }
        return Some(lane(men, i, p, rng, aim));
    };
    let e = level(men[r].com - men[i].com);
    let far = e.length();
    let after = d.steps[p.stage as usize + 1];
    if !s.runs {
        let ready = if s.tosses { t >= s.after.max(0.12) && clear(men, i, r, p) } else { far < 1.45 && t > s.after.max(0.08) };
        if ready {
            return Some(Order { toss: Some(r), face: e, go: stand(p, &men[i]) - level(men[i].com), ..Default::default() });
        }
        let patience = s.after + if s.tosses { 1.6 } else if p.stage > 0 { 3.0 } else { 2.4 };
        // Somebody is on him, or it takes too long: to him through the air if that goes, else he makes the best of it.
        let tight = if p.stage > 0 { 0.75 } else { 1.1 };
        if (danger < tight && t > 0.35 || t > patience) && men[i].a.mode == UP {
            if far < 11.0 && clear(men, i, r, p) {
                return Some(Order { toss: Some(r), face: e, ..Default::default() });
            }
            if t > patience || danger < tight - 0.25 {
                p.stage = OFF;
                return if hand { None } else { Some(eleven::carry(men, i, p, rng, aim)) };
            }
        }
        // (A runner who is to throw it back goes at the line until then.)
        let slot = men[i].a.slot;
        let m = &men[i];
        if !s.tosses && m.a.next < m.a.places {
            // On his way with it, to where the next one comes by.
            let (go, done) = along(m, m.a.next as usize, level(m.com), 0.66 * top_speed(&m.a));
            men[i].a.next += done as u32;
            return Some(Order { go: if far < 2.6 { go * 0.6 } else { go }, face: go.normalize_or(Vec3::X) + e.normalize_or_zero() * 0.5, sprint: far > 4.0, ..Default::default() });
        }
        let go = if s.tosses && p.stage > 0 { Vec3::X * 3.2 } else { ((stand(p, &men[i]) - level(men[i].com)) * 3.2).clamp_length_max(3.4) };
        return Some(Order { holds: slot == 0, go, face: if far < 5.0 || s.tosses && t > s.after - 0.25 { e } else { Vec3::X }, ..Default::default() });
    }
    if hand {
        return None;
    }
    // He runs, and may still give it away: to somebody who throws if one is free, else to whoever goes along when it gets
    // tight in front of him.
    let m = &men[i];
    if t >= s.after.max(0.25) && m.com.x < p.line + 0.3 && men[i].a.mode == UP && m.n.held < 0.6 && clear(men, i, r, p) {
        let wits = 0.5 * (m.a.live[INTELLIGENCE] + m.a.live[VISION]) / 99.0;
        let ahead = Vec3::new(0.75, 0.0, 0.5 * (aim - m.com.z).clamp(-1.0, 1.0)).normalize_or(Vec3::X);
        let blocked = |x: &Man| men.iter().any(|b| b.a.team == 0 && b.a.slot != m.a.slot && b.a.mode == UP && level(b.com - x.com).length() < 1.15);
        let front = men.iter().filter(|x| x.a.team == 1 && x.a.mode != DOWN && !blocked(x)).map(|x| level(x.com + x.vel * 0.25 - m.com)).filter(|e| e.dot(ahead) > 0.0).map(|e| e.length()).fold(9.0f32, f32::min);
        let room = seven::foes(men, 0, men[r].com).map_or(9.0, |x| x.0);
        let better = if after.throws {
            let good = seven::best(men, r, p).map_or(-9.0, |x| x.1);
            good > 3.2 - 0.6 * wits || front < 2.6 && good > 1.2 && room > 2.4
        } else {
            front < 2.2 + 0.8 * wits && room > 2.6
        };
        if better && room > 1.6 {
            return Some(Order { toss: Some(r), face: e, go: level(m.vel) * 0.6, ..Default::default() });
        }
    }
    Some(lane(men, i, p, rng, aim))
}

/// Where whoever only gives it away waits for whoever comes for it.
fn stand(p: &Play, m: &Man) -> Vec3 {
    let x = m.a.post[0] - p.line;
    // (From right behind the line two steps back.)
    Vec3::new(p.line + if x > -2.5 { -3.3 } else { x }, 0.0, m.a.post[1])
}

/// Past whoever has it, close enough for it to change hands, or to look as if.
fn by(men: &[Man], i: usize, c: usize, p: &Play, d: &Design) -> Order {
    let (m, q) = (&men[i], &men[c]);
    let pace = top_speed(&m.a);
    let e = level(q.com - m.com);
    let far = e.length();
    // In front of him, or behind, on the side he comes from; whoever comes from behind him, on the side he goes on to.
    let x = m.a.post[0] - q.a.post[0];
    let off = if x < -1.2 && (m.a.post[1] - q.a.post[1]).abs() < 3.0 {
        Vec3::new(0.0, 0.0, hole(p, d).signum() * 0.70)
    } else {
        Vec3::new(if q.a.post[0] > p.line - 2.5 { -0.80 } else { 0.85 }, 0.0, 0.0)
    };
    let to = level(q.com) + off - level(m.com);
    // (He doesn't wait there: it comes along with him.)
    let speed = if far < 1.4 { 3.4 } else { (3.2 + 1.6 * (far - 1.0)).min(0.86 * pace) };
    let on = Vec3::new(p.line + 0.6, 0.0, hole(p, d)) - level(m.com);
    let way = if to.length() > 0.45 { to.normalize_or(Vec3::X) } else { on.normalize_or(Vec3::X) };
    Order { go: way * speed, sprint: false, face: way + if far < 1.8 { e.normalize_or_zero() * 0.6 } else { Vec3::ZERO }, ..Default::default() }
}

/// Whoever will have it later, in step `j`: to where he gets it.
fn comes(men: &mut [Man], i: usize, c: usize, j: usize, p: &mut Play, d: &Design) -> Option<Order> {
    let now = p.stage as usize;
    let from = d.steps[j - 1];
    let g = men.iter().position(|m| m.a.team == 0 && m.a.slot == SLOTS[from.who as usize])?;
    let me = level(men[i].com);
    let pace = top_speed(&men[i].a);
    let q = level(men[g].com);
    if d.steps[j].throws {
        // He is to throw it: back to where he can, off to the side of where they all are, and looks for it.
        let post = Vec3::new((p.line - 6.6).min(men[i].a.post[0]).max(-END + 2.0), 0.0, men[i].a.post[1] * 0.8);
        let away = seven::foes(men, 0, men[i].com).filter(|x| x.0 < 3.0).map_or(Vec3::ZERO, |x| (me - level(men[x.1].com)).normalize_or_zero() * 2.6);
        return Some(Order { go: ((post - me) * 1.8).clamp_length_max(4.0) + away, face: q - me, ..Default::default() });
    }
    if from.runs {
        // Along with whoever runs with it, behind him and outside.
        let s = hole(p, d).signum();
        let to = q + level(men[g].vel) * 0.35 + Vec3::new(-1.5, 0.0, s * 4.0) - me;
        // (Not in front of him, whatever happens.)
        return Some(Order { go: (to * 2.4).clamp_length_max(pace), sprint: to.length() > 2.0, face: q - me + Vec3::X * 2.0, ..Default::default() });
    }
    if from.tosses {
        // His own way already, so that it is there when it is.
        let m = &men[i];
        if m.a.next < m.a.places {
            let (go, _) = along(m, m.a.next as usize, me, 0.62 * pace);
            let left = Vec3::new(m.a.path[m.a.next as usize][0], 0.0, m.a.path[m.a.next as usize][1]) - me;
            // (Never past the line without it.)
            let go = if me.x > p.line - 1.6 && go.x > 0.0 { Vec3::new(0.0, 0.0, go.z) } else { go };
            if left.length() < 1.2 && m.a.next + 1 < m.a.places && m.a.path[m.a.next as usize + 1][0] < p.line - 1.0 {
                men[i].a.next += 1;
            }
            return Some(Order { go, face: go.normalize_or_zero() + (q - me).normalize_or_zero() * 0.8, ..Default::default() });
        }
        return Some(Order { go: Vec3::Z * hole(p, d).signum() * 3.0, face: q - me, ..Default::default() });
    }
    if from.after > 0.0 && j == now + 1 && p.clock - p.staged < from.after - if level(men[i].com - men[g].com).length() < 3.5 { 0.30 } else { 1.0 } {
        // (As if it was something else, until then.)
        return Some(Order { go: (Vec3::new(men[i].a.post[0], 0.0, men[i].a.post[1]) - me) * 2.0, face: Vec3::X, ..Default::default() });
    }
    if j == now + 1 && c == g && !(toss::flies(p) && men[c].is(p.toss_to)) {
        return Some(by(men, i, c, p, d));
    }
    // (He doesn't have it yet himself: towards him, without getting there first.)
    let ahead = q + level(men[g].vel) * 0.5;
    let e = ahead + Vec3::new(if men[i].a.post[0] < men[g].a.post[0] - 1.2 { -0.9 } else { 0.2 } - 0.7, 0.0, 0.0) - me;
    let far = e.length();
    let speed = if j == now + 1 { (1.4 * (far - 1.2)).clamp(0.0, 0.8 * pace) } else { (1.3 * (far - 3.2)).clamp(0.0, 0.8 * pace) };
    Some(Order { go: e.normalize_or_zero() * speed, sprint: speed > 5.0, face: e, ..Default::default() })
}
