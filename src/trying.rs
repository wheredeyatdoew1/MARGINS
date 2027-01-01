//! Plays tried out one after the other, each a few times against whatever the others call: whether the ball gets where it
//! is drawn, and what comes of it.

use crate::{ENDED, Args, game};
use margins::play::{self, MATCH, Play};
use margins::{Athlete, books, design, eleven};
use rayon::prelude::*;
use russet_core::ecs::Entity;
use glam::Vec3;
use serde_json::{Value, json};

/// A book with everything in it.
pub fn whole() -> u32 {
    let all = books::Kept { plays: Vec::new(), books: vec![books::List { name: "EVERYTHING".into(), about: String::new(), plays: (0..books::given()).map(|k| books::play(k).name.to_string()).collect() }], quick: None };
    books::takes(&all);
    books::find("EVERYTHING").unwrap_or(0)
}

/// Makes `call` the next play from their own thirty, first down.
pub fn next(app: &mut russet_core::app::App, call: u32, book: u32, cover: Option<u32>) {
    let (e, mut p) = game(app);
    p.then_spot = (30.0 - 50.0) * margins::seven::YARD;
    (p.then_down, p.then_first, p.then_try, p.then_kick, p.phase, p.left, p.quarter) = (1, p.then_spot + 10.0 * margins::seven::YARD, 0, 0, play::FRESH, 200.0, 1);
    p.books = [book; 2];
    p.wants = 1 + books::book(book).plays.iter().position(|k| *k == call).unwrap_or(0) as u32;
    app.world.insert(e, p);
    if let Some(c) = cover {
        // (Lined up first, then told what to play.)
        (0..3).for_each(|_| app.frame(app.cfg.frame_ns));
        if let Some(p) = app.world.get_mut::<Play>(e) {
            p.asks = margins::seven::asks(c, false, true);
        }
    }
}

/// Where everybody is now, and the ball, from where it lay.
pub fn seen(app: &russet_core::app::App, p: &Play) -> Value {
    let men: Vec<Value> = app.world.query_ref::<(Entity, &Athlete)>().filter_map(|(e, a)| {
        let at = app.world.query_ref::<(&russet_core::doll::Limb, &russet_core::components::Transform)>().find(|(l, _)| l.of == [e.index, e.generation] && l.limb == 0)?.1.pos;
        Some(json!([a.team, a.slot, ((at.x - p.line) * 100.0).round() / 100.0, (at.z * 100.0).round() / 100.0, a.carries, a.mode]))
    }).collect();
    let ball = app.world.query_ref::<(&margins::flight::Ball, &russet_core::components::Transform)>().next().map_or(Vec3::ZERO, |b| b.1.pos);
    json!({ "t": if p.phase == play::LIVE { p.clock } else { -1.0 }, "stage": p.stage, "faked": p.faked, "men": men, "ball": [ball.x - p.line, ball.z] })
}

/// One play, from the huddle to the whistle.
pub fn one(app: &mut russet_core::app::App, call: u32, tell: bool) -> Value {
    let c = books::play(call);
    let (mut frames, mut stage, mut hands, mut live) = (0, 0, Vec::new(), 0.0f32);
    let (mut last, mut off, mut lost, mut passer) = (None::<Entity>, false, 0, 99);
    // (MARGINS_DOTS=DIR: where everybody was all the time, to be drawn from above.)
    let dots = std::env::var("MARGINS_DOTS").ok();
    let mut all: Vec<Value> = Vec::new();
    loop {
        app.frame(app.cfg.frame_ns);
        frames += 1;
        let p = game(app).1;
        if dots.is_some() && frames % 4 == 0 && (p.phase == play::LIVE || p.moved != 0) {
            all.push(seen(app, &p));
        }
        if p.phase == play::LIVE {
            live = p.clock;
            let has = app.world.query_ref::<(Entity, &Athlete)>().find(|x| x.1.carries != 0).map(|(e, a)| (e, *a));
            if let Some((e, a)) = has && Some(e) != last && !margins::snap::pending(&p) {
                last = Some(e);
                let at = app.world.query_ref::<(&russet_core::doll::Limb, &russet_core::components::Transform)>().find(|(l, _)| l.of == [e.index, e.generation] && l.limb == 0).map_or(Vec3::ZERO, |x| x.1.pos);
                hands.push(format!("{}{} {:.1}s ({:.1}, {:.1})", if a.team == 0 { "" } else { "!" }, if a.team == 0 { design::who(a.slot).map_or("?", |k| design::SHORT[k]) } else { "DEF" }, p.clock, at.x - p.line, at.z));
            }
            if p.stage == design::OFF { off = true } else { stage = stage.max(p.stage) }
            lost = lost.max(p.lost);
            if p.passed != 0 && passer == 99 {
                passer = p.passed;
            }
        }
        if p.phase == play::OVER || frames > 60 * 60 {
            let v = json!({ "play": c.name, "end": ENDED[p.result.min(16) as usize], "yards": (p.gain / margins::seven::YARD * 10.0).round() / 10.0, "stage": stage, "off": off, "lost": lost, "thrown": passer != 99, "time": live, "cover": p.cover, "hands": hands, "flag": p.flag });
            if let Some(d) = &dots {
                let _ = std::fs::write(format!("{d}/{}_{}.json", c.name.replace(' ', "_"), p.count), json!({ "what": v, "frames": all }).to_string());
            }
            if tell {
                eprintln!("{v}");
            }
            return v;
        }
    }
}

/// `--plays` times each of them; `--name` only those with that in their name (`@`: those of the first book).
pub fn tries(a: &Args) -> Result<Value, String> {
    let book = whole();
    // (MARGINS_COVER=N: always against this defense.)
    let cover = std::env::var("MARGINS_COVER").ok().and_then(|v| v.parse().ok());
    let want = a.name.clone().unwrap_or_default().to_uppercase();
    let list: Vec<u32> = (0..books::given()).filter(|k| if want == "@" { books::play(*k).design.is_none() } else if want.is_empty() { books::play(*k).design.is_some() } else { books::play(*k).name.contains(&want) }).collect();
    let each: Vec<Value> = list.par_iter().map(|k| -> Result<Value, String> {
        let mut app = crate::alone(a.seed + *k as u64, if a.drill == MATCH { MATCH } else { crate::ELEVEN }, [0; 2], a.clubs)?;
        app.frame(app.cfg.frame_ns);
        let all: Vec<Value> = (0..a.plays).map(|_| { next(&mut app, *k, book, cover); one(&mut app, *k, a.tell) }).collect();
        let n = all.len().max(1) as f64;
        let of = |f: &dyn Fn(&Value) -> bool| all.iter().filter(|v| f(v)).count() as f64 / n;
        let c = books::play(*k);
        let need = c.design.map_or(0, |d| d.steps.iter().enumerate().take_while(|(i, _)| *i == 0 || !d.steps[i - 1].runs).count() as u64 - 1);
        let yards: f64 = all.iter().filter_map(|v| v["yards"].as_f64()).sum::<f64>() / n;
        Ok(json!({ "play": c.name, "kind": format!("{:?}", c.kind), "as_drawn": of(&|v| v["stage"].as_u64() >= Some(need)), "off": of(&|v| v["off"] == true), "lost": of(&|v| v["lost"] != 0), "yards": yards,
            "caught": of(&|v| v["thrown"] == true && !matches!(v["end"].as_str(), Some("incomplete" | "INTERCEPTED"))), "thrown": of(&|v| v["thrown"] == true), "picked": of(&|v| v["end"] == "INTERCEPTED"), "time": all.iter().filter_map(|v| v["time"].as_f64()).sum::<f64>() / n }))
    }).collect::<Result<_, _>>()?;
    for v in &each {
        let f = |k: &str| v[k].as_f64().unwrap_or(0.0);
        println!("{:22} {:5} drawn {:4.0}% off {:3.0}% lost {:3.0}% yards {:6.1} thrown {:4.0}% caught {:4.0}% picked {:3.0}% time {:.1}", v["play"].as_str().unwrap_or(""), v["kind"].as_str().unwrap_or(""), 100.0 * f("as_drawn"), 100.0 * f("off"), 100.0 * f("lost"), f("yards"), 100.0 * f("thrown"), 100.0 * f("caught"), 100.0 * f("picked"), f("time"));
    }
    let mean = |k: &str| each.iter().filter_map(|v| v[k].as_f64()).sum::<f64>() / each.len().max(1) as f64;
    let _ = eleven::PLAYS.len();
    Ok(json!({ "plays": each.len(), "as_drawn": mean("as_drawn"), "off": mean("off"), "lost": mean("lost"), "yards": mean("yards"), "thrown": mean("thrown"), "caught": mean("caught"), "picked": mean("picked") }))
}

// ---- For whoever draws one and wants to see it.

/// Somebody at one moment: where (from the ball, up the field and across), whether he is theirs, whether he has it, and
/// which of the eleven he is.
pub struct Dot {
    pub at: [f32; 2],
    pub theirs: bool,
    pub has: bool,
    pub who: usize,
}
pub struct Frame {
    pub men: Vec<Dot>,
    pub ball: [f32; 2],
}
/// A play from above: so many pictures a second, from a moment before the snap to the whistle, and what came of it.
pub struct Trace {
    pub frames: Vec<Frame>,
    /// When the ball is snapped (s).
    pub snap: f32,
    pub end: String,
}
const RATE: f32 = 30.0;
impl Trace {
    pub fn long(&self) -> f32 {
        self.frames.len() as f32 / RATE
    }
    pub fn at(&self, t: f32) -> Option<&Frame> {
        self.frames.get(((t * RATE) as usize).min(self.frames.len().max(1) - 1))
    }
    /// Where the ball has been by then.
    pub fn ball(&self, t: f32) -> Vec<[f32; 2]> {
        let (a, b) = ((self.snap * RATE) as usize, ((t * RATE) as usize).min(self.frames.len()));
        self.frames.iter().take(b).skip(a).step_by(2).map(|f| f.ball).collect()
    }
}

/// Plays it out once.
pub fn watch(app: &mut russet_core::app::App, d: design::Design) -> Option<Trace> {
    // (By a name nobody gives a play of their own, so that it is never taken for the one that is kept.)
    let name = format!("~{}", d.name);
    books::takes(&books::Kept { plays: vec![design::Design { name: name.clone(), ..d }], books: vec![books::List { name: "~".into(), about: String::new(), plays: vec![name.clone()] }], quick: None });
    let (call, book) = (books::named(&name)?, books::find("~")?);
    app.frame(app.cfg.frame_ns);
    next(app, call, book, None);
    let mut out = Trace { frames: Vec::new(), snap: 0.0, end: String::new() };
    let mut live = false;
    for n in 0..60 * 50u32 {
        app.frame(app.cfg.frame_ns);
        let p = game(app).1;
        // (A second of it while they still stand there, or somebody is in motion.)
        if n % 2 == 0 && p.call == call && (p.phase == play::SET || p.phase == play::LIVE || p.phase == play::OVER) {
            let side = if p.flip == 0 { 1.0 } else { -1.0 };
            let at: std::collections::HashMap<[u32; 2], Vec3> = app.world.query_ref::<(&russet_core::doll::Limb, &russet_core::components::Transform)>().filter(|x| x.0.limb == 0).map(|(l, t)| (l.of, t.pos)).collect();
            let men: Vec<Dot> = app.world.query_ref::<(Entity, &Athlete)>().filter_map(|(e, a)| {
                let q = at.get(&[e.index, e.generation])?;
                Some(Dot { at: [q.x - p.line, side * q.z], theirs: a.team == 1, has: a.carries != 0, who: design::who(a.slot).unwrap_or(99) })
            }).collect();
            let ball = app.world.query_ref::<(&margins::flight::Ball, &russet_core::components::Transform)>().next().map_or(Vec3::ZERO, |b| b.1.pos);
            out.frames.push(Frame { men, ball: [ball.x - p.line, side * ball.z] });
            if p.phase == play::SET && p.moved == 0 && out.frames.len() > RATE as usize {
                out.frames.remove(0);
            }
            if p.phase == play::LIVE && !live {
                (live, out.snap) = (true, out.frames.len() as f32 / RATE);
            }
        }
        if p.phase == play::OVER && live && p.clock > 0.7 {
            let yards = (p.gain / margins::seven::YARD).round() as i32;
            let much = format!("{yards:+} YARD{}", if yards.abs() == 1 { "" } else { "S" });
            out.end = match ENDED[p.result.min(16) as usize] {
                _ if p.flag != 0 => "A FLAG".into(),
                "tackled" | "out" => much,
                e => e.to_uppercase(),
            };
            return Some(out);
        }
    }
    None
}
