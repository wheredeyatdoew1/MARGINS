//! What is written about a game, before it and after it. Seventeen outlets, each with a beat, and the loud ones online.
//! None of them can see more than anybody else: they go by what scouts say (which is wrong by a few points, always the
//! same way for the same person) and by the box score. So they disagree with one another, they are wrong often, and
//! nothing they write changes anything. An outlet with nothing to say about a game says nothing.

use super::people::{FRONT, LINE, Line, Person, Pos, Uid, rating};
use super::record::{End, Snap, Totals, quarters};
use super::{Game, League, Stage};
use crate::stage::CLUBS;
use crate::traits::*;
use russet_core::components::Rng;

/// How an outlet goes about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Measured: numbers, and what they don't say.
    Analytical,
    /// Columns, radio and blogs: provocation first.
    Scornful,
    /// Nobody checked this before it went out.
    Viral,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Story {
    pub outlet: &'static str,
    pub beat: &'static str,
    pub tone: Tone,
    pub head: String,
    pub body: String,
    pub game: u32,
    pub after: bool,
}

/// By how many points the press is off about somebody.
const BLUR: f32 = 5.0;

/// "MANTAS" as it stands in a sentence.
pub fn nick(c: u8) -> String {
    let n = &CLUBS[c as usize % CLUBS.len()].name;
    n[..1].to_uppercase() + &n[1..].to_lowercase()
}
/// Somebody's whole name, as it stands in a sentence.
pub fn full(p: &Person) -> String {
    p.said()
}

struct Done<'a> {
    winner: u8,
    loser: u8,
    tie: bool,
    by: i32,
    score: String,
    upset: bool,
    star: &'a Person,
    goat: &'a Person,
    sl: Line,
    gl: Line,
    t: [Totals; 2],
    snaps: &'a [Snap],
    lines: &'a std::collections::BTreeMap<Uid, Line>,
    who: &'a [Vec<Uid>; 2],
}

/// Everything there is to go by.
struct Ctx<'a> {
    l: &'a League,
    g: &'a Game,
    /// Who should win, who shouldn't, how likely that is, and by how much they are thought better.
    fav: u8,
    dog: u8,
    odds: f32,
    gap: f32,
    strong: [f32; 2],
    series: [u32; 3],
    last: Option<([u32; 2], u32, u32)>,
    done: Option<Done<'a>>,
}

impl<'a> Ctx<'a> {
    fn new(l: &'a League, g: &'a Game) -> Ctx<'a> {
        let o = g.played.as_ref().map_or_else(|| l.odds(g.home, g.away), |p| p.odds);
        let home = o.home >= 0.5;
        let (fav, dog) = if home { (g.home, g.away) } else { (g.away, g.home) };
        let (series, last) = l.series(fav, dog, g.id);
        let done = g.played.as_ref().map(|p| {
            let tie = p.score[0] == p.score[1];
            let (w, x) = if p.score[0] >= p.score[1] { (0, 1) } else { (1, 0) };
            let c = g.clubs();
            let of = |u: Uid| p.lines.get(&u).copied().unwrap_or_default();
            Done {
                winner: c[w],
                loser: c[x],
                tie,
                by: p.score[w] as i32 - p.score[x] as i32,
                score: format!("{}-{}", p.score[w], p.score[x]),
                upset: !tie && c[w] == dog,
                star: l.p(p.star),
                goat: l.p(p.goat),
                sl: of(p.star),
                gl: of(p.goat),
                t: p.totals,
                snaps: &p.snaps,
                lines: &p.lines,
                who: &p.who,
            }
        });
        Ctx { l, g, fav, dog, odds: if home { o.home } else { 1.0 - o.home }, gap: (o.strong[0] - o.strong[1]).abs(), strong: if home { o.strong } else { [o.strong[1], o.strong[0]] }, series, last, done }
    }

    fn men(&self, c: u8) -> Vec<&'a Person> {
        self.l.club(c).sheet.iter().map(|u| self.l.p(*u)).collect()
    }
    /// The best at a place, as far as anybody can tell from outside.
    fn best(&self, c: u8, pos: Pos) -> &'a Person {
        self.men(c).into_iter().filter(|p| p.pos == pos).max_by(|a, b| a.seen_overall(BLUR).total_cmp(&b.seen_overall(BLUR))).unwrap_or_else(|| self.l.p(self.l.club(c).sheet[0]))
    }
    /// Their best three.
    fn stars(&self, c: u8) -> Vec<&'a Person> {
        let mut m = self.men(c);
        m.sort_by(|a, b| b.seen_overall(BLUR).total_cmp(&a.seen_overall(BLUR)));
        m.truncate(3);
        m
    }
    /// How good a group looks at something.
    fn group(&self, c: u8, who: &[Pos], what: &[usize]) -> f32 {
        let m: Vec<_> = self.men(c).into_iter().filter(|p| who.contains(&p.pos)).collect();
        m.iter().map(|p| what.iter().map(|k| p.seen(*k, BLUR)).sum::<f32>() / what.len() as f32).sum::<f32>() / m.len().max(1) as f32
    }
    fn total(&self, c: u8) -> Totals {
        self.done.as_ref().map_or(Totals::default(), |d| d.t[self.g.side(c)])
    }
    /// The one of a club with the most of something, if anybody has any.
    fn most(&self, c: u8, f: impl Fn(&Line) -> i32) -> Option<(&'a Person, Line)> {
        let d = self.done.as_ref()?;
        d.who[self.g.side(c)].iter().filter_map(|u| Some((self.l.p(*u), *d.lines.get(u)?))).max_by_key(|x| f(&x.1)).filter(|x| f(&x.1) > 0)
    }
    /// How a game went: who was ahead when.
    fn led(&self, c: u8, quarter: usize) -> i32 {
        let Some(d) = &self.done else { return 0 };
        let q = quarters(d.snaps)[quarter.clamp(1, 4) - 1];
        let s = self.g.side(c);
        q[s] as i32 - q[1 - s] as i32
    }
}

fn pct(x: f32) -> u32 {
    (x * 100.0).round() as u32
}
/// What a scout's word for it is, in lower case.
fn word(x: f32) -> &'static str {
    ["dirt low", "low", "noticeable", "considerable", "high", "very high", "superstar level"][super::people::tier(x)]
}
fn grade(x: f32) -> &'static str {
    match x {
        x if x >= 88.0 => "A",
        x if x >= 84.0 => "A-",
        x if x >= 81.0 => "B+",
        x if x >= 78.0 => "B",
        x if x >= 75.0 => "B-",
        x if x >= 72.0 => "C+",
        x if x >= 68.0 => "C",
        _ => "D",
    }
}
fn s(n: i32) -> &'static str {
    if n == 1 { "" } else { "s" }
}
/// What somebody did, in a clause: whatever stands out most.
pub fn did(l: &Line) -> String {
    let mut v: Vec<(f32, String)> = Vec::new();
    let mut add = |w: f32, t: String| if w > 0.0 { v.push((w, t)) };
    if l.att > 4 {
        add(l.pass as f32 * 0.035 + 4.0 * l.pass_td as f32 + 2.0, format!("{} of {} for {} yards", l.cmp, l.att, l.pass));
    }
    add(5.0 * l.pass_td as f32, format!("{} thrown for a score", l.pass_td));
    if l.rec > 0 {
        add(l.recv as f32 * 0.09 + 0.4 * l.rec as f32, format!("{} catch{} for {} yards", l.rec, if l.rec == 1 { "" } else { "es" }, l.recv));
    }
    if l.car > 2 {
        add(l.rush as f32 * 0.09, format!("{} carries for {} yards", l.car, l.rush));
    }
    add(5.0 * l.touchdowns() as f32, format!("{} touchdown{}", l.touchdowns(), s(l.touchdowns() as i32)));
    add(4.5 * l.ints as f32, format!("{} interception{}", l.ints, s(l.ints as i32)));
    add(2.6 * l.sacks as f32, format!("{} sack{}", l.sacks, s(l.sacks as i32)));
    if l.tackles > 3 {
        add(0.7 * l.tackles as f32, format!("{} tackles", l.tackles));
    }
    if l.goals[1] > 0 {
        add(2.4 * l.goals[0] as f32 + 0.1, format!("{} of {} field goals", l.goals[0], l.goals[1]) + &if l.far >= 40 { format!(", the longest from {}", l.far) } else { String::new() });
    }
    if l.punts > 2 {
        add(0.4 * l.punts as f32, format!("{} punts, {} yards each", l.punts, l.punted / l.punts as i32));
    }
    add(3.0 * l.blocks as f32, format!("{} kick{} blocked", l.blocks, s(l.blocks as i32)));
    if l.brought > 40 {
        add(0.05 * l.brought as f32, format!("{} yards on returns", l.brought));
    }
    add(1.2 * l.broke_up as f32, format!("{} ball{} knocked away", l.broke_up, s(l.broke_up as i32)));
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.truncate(2);
    match v.len() {
        0 => "nothing the box score has a column for".into(),
        1 => v.remove(0).1,
        _ => format!("{} and {}", v[0].1, v[1].1),
    }
}
/// And what somebody did wrong.
pub fn wrong(l: &Line) -> String {
    let many = |n: u32, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    let mut v = Vec::new();
    if l.picked > 0 {
        v.push(many(l.picked, "interception thrown", "interceptions thrown"));
    }
    if l.fum > 0 {
        v.push(many(l.fum, "fumble", "fumbles"));
    }
    if l.drops > 0 {
        v.push(many(l.drops, "dropped pass", "dropped passes"));
    }
    if l.sacked > 1 {
        v.push(format!("{} sacks taken", l.sacked));
    }
    if l.goals[1] > l.goals[0] {
        v.push(many(l.goals[1] - l.goals[0], "missed kick", "missed kicks"));
    }
    if v.is_empty() && l.att > 8 {
        v.push(format!("{} of {}", l.cmp, l.att));
    }
    if v.is_empty() && l.car > 4 {
        v.push(format!("{} yards on {} carries", l.rush, l.car));
    }
    if v.is_empty() { "an afternoon nobody saw them in".into() } else { v[..v.len().min(2)].join(" and ") }
}

type Out = Option<(String, String)>;
type Desk = fn(&Ctx, &mut Rng) -> Out;

fn one(rng: &mut Rng, l: &[&str]) -> String {
    l[(rng.next_u64() % l.len() as u64) as usize].to_string()
}

// ---- Before ----
fn ledger(c: &Ctx, _: &mut Rng) -> Out {
    let (f, d) = (nick(c.fav), nick(c.dog));
    Some((
        format!("{f} {} , {d} {}: HOW THE ROSTERS GRADE", grade(c.strong[0]), grade(c.strong[1])).replace(" ,", ","),
        format!("Our grades have the {f} at {} and the {d} at {}, a difference of {:.1} points. Man for man the {f} win {} of the matchups we chart. It is a ceiling grade. It has no read on consistency whatsoever, and we would rather say so here than in the correction.", grade(c.strong[0]), grade(c.strong[1]), c.gap, if c.gap > 3.0 { "most" } else { "a little more than half" }),
    ))
}
fn margin(c: &Ctx, _: &mut Rng) -> Out {
    let (f, d) = (nick(c.fav), nick(c.dog));
    let pts = ((c.odds - 0.5) * 34.0).round() as i32;
    Some((
        if pts < 2 { format!("{f} AND {d}: WE HAVE NO FAVORITE") } else { format!("{f} BY {pts}") },
        format!("The model gives the {f} {} percent. Out of ten of these games the {d} take {}, and they only have to play one.", pct(c.odds), (10.0 * (1.0 - c.odds)).round() as u32),
    ))
}
fn scouts(c: &Ctx, _: &mut Rng) -> Out {
    let p = c.stars(c.fav).into_iter().chain(c.stars(c.dog)).max_by(|a, b| a.seen_overall(BLUR).total_cmp(&b.seen_overall(BLUR)))?;
    let w = p.pos.weights();
    let mut k: Vec<usize> = w.iter().map(|x| x.0).collect();
    k.sort_by(|a, b| p.seen(*b, BLUR).total_cmp(&p.seen(*a, BLUR)));
    let (a, z) = (k[0], *k.last()?);
    Some((
        format!("THE ONE TO WATCH: {}", full(p)),
        format!("{} is the best {} on this field, {} by build and by habit. {} is {}. {} is {}, and somebody will try to make that the story. How often you get the good version is the question no tape answers.", full(p), p.pos.name().to_lowercase(), a_an(p.kind()), said(a), word(p.seen(a, BLUR)), said(z), word(p.seen(z, BLUR))),
    ))
}
/// "an improviser"
pub fn a_an(w: &str) -> String {
    format!("{} {}", if w.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" }, w.to_lowercase())
}
/// A trait's name in a sentence.
fn said(k: usize) -> String {
    let n = NAMES[k].to_lowercase();
    n[..1].to_uppercase() + &n[1..]
}
fn chalk(c: &Ctx, _: &mut Rng) -> Out {
    let (a, b) = (c.best(c.fav, Pos::Runner), c.best(c.dog, Pos::Runner));
    let (x, y) = (a.seen_overall(BLUR), b.seen_overall(BLUR));
    if x.max(y) < 76.0 {
        return None;
    }
    let (r, foe) = if x >= y { (a, c.dog) } else { (b, c.fav) };
    let front = c.group(foe, &FRONT, &[STRENGTH, TACKLING]);
    Some((
        format!("{} AGAINST THE {} FRONT", r.short(), nick(foe)),
        format!("Everything the ground game does starts with {}, {}. The {} front grades {} against the run. If the first four carries go for three, look for the counter. If they go for six, there won't be a counter, because nobody will need one.", full(r), a_an(r.kind()), nick(foe), word(front)),
    ))
}
fn second(c: &Ctx, _: &mut Rng) -> Out {
    let (a, b) = ([c.fav, c.dog].map(|k| 0.5 * (c.group(k, &LINE, &[BLOCKING]) + c.group(k, &FRONT, &[RUSH])))).into();
    if (a - b).abs() < 2.0 {
        return None;
    }
    let (up, down) = if a > b { (c.fav, c.dog) } else { (c.dog, c.fav) };
    Some((
        format!("THE {} OWN THE LINE", nick(up)),
        format!("Nobody tunes in for it, so here it is in one sentence: the {} are {:.0} points better where the chassis meet, and the {} will feel that on every third down. Watch the hands of {}, not the ball.", nick(up), (a - b).abs(), nick(down), full(c.best(up, Pos::Tackle))),
    ))
}
fn coverage(c: &Ctx, _: &mut Rng) -> Out {
    let w = c.best(c.fav, Pos::Receiver);
    let x = c.best(c.dog, Pos::Receiver);
    let (w, foe) = if w.seen_overall(BLUR) >= x.seen_overall(BLUR) { (w, c.dog) } else { (x, c.fav) };
    let cb = c.men(foe).into_iter().filter(|p| p.pos == Pos::Corner).max_by(|a, b| a.seen(COVERAGE, BLUR).total_cmp(&b.seen(COVERAGE, BLUR)))?;
    Some((
        format!("WHO TAKES {}?", w.short()),
        format!("Probably {}, whose coverage reads {}. {} runs {} routes and has {} speed. That is a long afternoon for one person. If the {} send help over the top, somebody else is alone, and that is the whole game in one decision.", full(cb), word(cb.seen(COVERAGE, BLUR)), w.short(), word(w.seen(ROUTES, BLUR)), word(w.seen(SPEED, BLUR)), nick(foe)),
    ))
}
fn pocket(c: &Ctx, _: &mut Rng) -> Out {
    let (a, b) = (c.best(c.fav, Pos::Passer), c.best(c.dog, Pos::Passer));
    let line = |p: &Person| if p.season.att > 20 { format!("{:.0} in {} games", rating(&p.season), p.season.games) } else { "too few throws to rate".into() };
    Some((
        format!("{} AND {}: TWO WAYS TO THROW IT", a.short(), b.short()),
        format!("{} is {}, passer rating {}. {} is {}, {}. Under pressure we have them at {} and {}. The one whose feet stay quiet wins the hour.", full(a), a_an(a.kind()), line(a), full(b), a_an(b.kind()), line(b), word(a.seen(TUP, BLUR)), word(b.seen(TUP, BLUR))),
    ))
}
fn turnover(c: &Ctx, _: &mut Rng) -> Out {
    let p = c.men(c.fav).into_iter().chain(c.men(c.dog)).max_by_key(|p| p.season.fum + p.season.picked).filter(|p| p.season.fum + p.season.picked >= 3)?;
    let n = p.season.fum + p.season.picked;
    Some((format!("{} HAS GIVEN IT AWAY {n} TIMES", p.short()), format!("That is {n} balls in {} games that {} no longer had when the whistle came. The other side has seen the same film we have.", p.season.games.max(1), full(p))))
}
fn beat(c: &Ctx, _: &mut Rng) -> Out {
    let (f, d) = (nick(c.fav), nick(c.dog));
    let n: u32 = c.series.iter().sum();
    if n == 0 {
        return Some((format!("{f} AND {d} MEET FOR THE FIRST TIME"), "There is no history here. Whatever happens is the history.".into()));
    }
    let (score, year, week) = c.last?;
    let [a, b, t] = c.series;
    Some((
        format!("MEETING NUMBER {}", n + 1),
        format!("The {f} are {a}-{b}{} against the {d}. Last time, in week {week} of season {year}, it ended {}-{}{}.", if t > 0 { format!("-{t}") } else { String::new() }, score[0].max(score[1]), score[0].min(score[1]), if score[0] == score[1] { ", and neither side has forgiven it" } else if (score[0] > score[1]) == (a > b) { ", like it usually does" } else { ", which was not how it usually goes" }),
    ))
}
fn long(c: &Ctx, _: &mut Rng) -> Out {
    let (a, b) = (c.l.record(c.fav), c.l.record(c.dog));
    if c.g.week < 4 {
        return None;
    }
    let left = c.l.rules.weeks().saturating_sub(c.g.week);
    let stakes = match c.g.stage {
        Stage::Final => "There is nothing after this one. That is the whole view.".into(),
        Stage::Opening => "Sixteen kinds of nerves, and by Tuesday half of them are at home.".into(),
        Stage::Quarter => "A year of plans can end in an afternoon. For one of them they will.".into(),
        Stage::Semi => "One of them has a week left and the other one doesn't.".into(),
        _ => format!("{left} week{} left after this. A club at {} can still talk about January. A club at {} should be talking about the draft, quietly.", s(left as i32), if a.rate() > b.rate() { a.text() } else { b.text() }, if a.rate() > b.rate() { b.text() } else { a.text() }),
    };
    Some((format!("WHAT IT MEANS FOR THE {}", nick(if b.rate() < a.rate() { c.dog } else { c.fav })), stakes))
}
fn weekly(c: &Ctx, rng: &mut Rng) -> Out {
    let p = c.stars(c.dog)[0];
    Some((one(rng, &["FOOTBALL, STILL WON BY FOOTBALL PLAYERS", "RUN IT, STOP IT, GO HOME", "THE OLD QUESTIONS"]), format!("Can the {} run it? Can they stop the run? Does {} show up when it is third and long? You may keep your models. Those three have answered every game since the first one.", nick(c.dog), full(p))))
}
fn loud(c: &Ctx, rng: &mut Rng) -> Out {
    let p = c.stars(c.fav)[0];
    Some((one(rng, &["I'VE SEEN ENOUGH", "SOMEBODY HAS TO SAY IT", "CALLERS, HOLD ON"]) + &format!(", {}", nick(c.fav)), format!("Everybody has the {} in this one. EVERYBODY. You know what that tells me? It tells me the {} by two scores. {} hasn't beaten anybody who hit back! Write it down! I won't remember I said it, but write it down!", nick(c.fav), nick(c.dog), p.short())))
}
fn burn(c: &Ctx, rng: &mut Rng) -> Out {
    let m = c.men(c.dog);
    let p = m.iter().filter(|p| p.season.games > 1).min_by(|a, b| a.season.worth().total_cmp(&b.season.worth())).copied().unwrap_or(m[0]);
    Some((format!("WHY IS {} STILL STARTING?", p.short()), format!("{} Your favorite club looked at {} this week and said yes, again. We looked too. We'd like a word with whoever is in charge of looking.", one(rng, &["We don't do nice here.", "Nobody asked, so we'll tell you.", "Pull up a chair."]), full(p))))
}
fn lap(c: &Ctx, _: &mut Rng) -> Out {
    let p = c.stars(c.dog)[0];
    Some((format!("GOOD THINGS ABOUT THE {}", nick(c.dog)), format!("{} percent isn't zero percent! {} looked loose all week, the kit is lovely, and we have a feeling. We always have a feeling. Sometimes it's right, and those are the best Mondays there are.", pct(1.0 - c.odds), full(p))))
}
fn ride(c: &Ctx, _: &mut Rng) -> Out {
    let h = c.g.home;
    Some((format!("NOBODY WALKS INTO OUR HOUSE, {}", nick(c.g.away)), format!("They say {} percent. They said that last time too, whichever time that was. {} knows. We know. Wear your colors, and if you sit during a third down we will see you.", pct(if h == c.fav { c.odds } else { 1.0 - c.odds }), full(c.stars(h)[0]))))
}
fn spiral(c: &Ctx, rng: &mut Rng) -> Out {
    let p = c.best(c.dog, Pos::Passer);
    Some((one(rng, &["i had the dream again", "a normal amount of thoughts about sunday", "ok so hear me out"]), format!("in the dream {} throws it to me and i'm open and i drop it. anyway the {} are going to be fine. they're {} percent to be fine. i made soup.", p.short(), nick(c.dog), pct(1.0 - c.odds))))
}

// ---- After ----
fn ledger2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let end = "Our blind spot remains the same: we grade ceilings, and a ceiling tells you nothing about which afternoon you're getting.";
    let (w, l) = (nick(d.winner), nick(d.loser));
    Some(if d.tie {
        (format!("PROJECTION SHRUGS: {}", d.score), format!("We had the {} better by {:.1} points and the field had them level. {end}", nick(c.fav), c.gap))
    } else if d.upset {
        (format!("MODEL MISSED: {w} {}", d.score), format!("We graded the {l} {:.1} points ahead. They lost by {}. {} turnover{} explain some of it and the rest is ours. {end}", c.gap, d.by, c.total(d.loser).away, s(c.total(d.loser).away as i32)))
    } else {
        (format!("PROJECTION HOLDS: {w} {}", d.score), format!("The better roster won by {}. The {w} gained {} yards to {}. Being right is not the same as knowing why. {end}", d.by, c.total(d.winner).yards, c.total(d.loser).yards))
    })
}
fn margin2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let said = ((c.odds - 0.5) * 34.0).round() as i32;
    let was = if d.winner == c.fav { d.by } else { -d.by };
    Some((
        format!("OFF BY {}", (said - was).abs()),
        format!("We said {} by {said}. It was {}. {}", nick(c.fav), if d.tie { "a draw".into() } else { format!("{} by {}", nick(d.winner), d.by) }, if d.upset { format!("A {} percent chance is a chance, and today was it.", pct(1.0 - c.odds)) } else if (said - was).abs() < 5 { "We will be quiet about it and frame it later.".into() } else { "Same winner, different game.".into() }),
    ))
}
fn numbers(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let [a, b] = [c.total(c.g.home), c.total(c.g.away)];
    Some((
        format!("{} {}, {} {}", nick(c.g.home), c.g.played.as_ref()?.score[0], nick(c.g.away), c.g.played.as_ref()?.score[1]),
        format!("Yards {} to {}. Passing {} to {}, rushing {} to {}. First downs {} to {}. Third down {} of {} and {} of {}. Turnovers {} to {}. {} finished with {}.", a.yards, b.yards, a.pass, b.pass, a.rush, b.rush, a.firsts, b.firsts, a.thirds[0], a.thirds[1], b.thirds[0], b.thirds[1], a.away, b.away, full(d.star), did(&d.sl)),
    ))
}
fn scouts2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let seen = d.star.seen_overall(BLUR);
    Some((
        format!("WHAT {} SHOWED", d.star.short()),
        format!("{}. We had {} as {} going in{}", { let t = did(&d.sl); t[..1].to_uppercase() + &t[1..] }, full(d.star), word(seen), if seen < 76.0 { ". One afternoon doesn't change a file, but it gets the file read again." } else { ", and this is what that looks like on a day when it all turns up at once." }),
    ))
}
fn chalk2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let (p, l) = [c.most(c.fav, |l| l.rush), c.most(c.dog, |l| l.rush)].into_iter().flatten().max_by_key(|x| x.1.rush)?;
    if l.car < 6 {
        return None;
    }
    let per = l.rush as f32 / l.car as f32;
    Some((
        if per > 5.0 { format!("{} FOUND ROOM ALL DAY", p.short()) } else if per > 3.0 { format!("{} CARRIES FOR {}", l.car, p.short()) } else { "NOTHING ON THE GROUND".into() },
        format!("{} went {} times for {} yards, {per:.1} each, the longest for {}. {}", full(p), l.car, l.rush, l.long[0], if p.club == Some(d.winner) { "It is easier to call a game when the first two downs work." } else { "It wasn't the running that lost it." }),
    ))
}
fn second2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let (a, b) = (c.total(d.winner).sacked, c.total(d.loser).sacked);
    if a.max(b) < 3 {
        return None;
    }
    let bad = if a > b { d.winner } else { d.loser };
    let best = c.most(if bad == d.winner { d.loser } else { d.winner }, |l| l.sacks as i32)?;
    Some((format!("{} SACKS, AND THE LINE KNOWS EVERY ONE", a.max(b)), format!("The {} let their passer be put down {} times. {} had {} of those. Hands late, feet late, everything after that is a formality.", nick(bad), a.max(b), full(best.0), best.1.sacks)))
}
fn coverage2(c: &Ctx, _: &mut Rng) -> Out {
    let (p, l) = [c.most(c.fav, |l| l.recv), c.most(c.dog, |l| l.recv)].into_iter().flatten().max_by_key(|x| x.1.recv)?;
    if l.recv < 60 {
        return Some(("THE SECONDARIES WON".into(), "Nobody on either side got to sixty yards through the air. Somewhere a cornerback is being taken out to dinner.".into()));
    }
    let foe = c.g.foe(p.club.filter(|k| c.g.has(*k)).unwrap_or(c.fav));
    Some((format!("NOBODY HAD {}", p.short()), format!("{} catches on {} throws, {} yards, one of them for {}. The {} tried two people on it. Both of them were behind.", l.rec, l.tgt, l.recv, l.long[1], nick(foe))))
}
fn pocket2(c: &Ctx, _: &mut Rng) -> Out {
    let (a, b) = (c.most(c.fav, |l| l.att as i32)?, c.most(c.dog, |l| l.att as i32)?);
    let (hi, lo) = if rating(&a.1) >= rating(&b.1) { (a, b) } else { (b, a) };
    Some((
        format!("{} {:.0}, {} {:.0}", hi.0.short(), rating(&hi.1), lo.0.short(), rating(&lo.1)),
        format!("{} was {}. {} was {}, with {}. The gap between them was mostly the clock in their heads.", full(hi.0), did(&hi.1), full(lo.0), did(&lo.1), wrong(&lo.1)),
    ))
}
fn turnover2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let (a, b) = (c.total(d.winner).away, c.total(d.loser).away);
    if a + b == 0 {
        return Some(("NOBODY GAVE IT AWAY".into(), "Not one ball changed hands without permission. We have checked twice. We have nothing to do.".into()));
    }
    if a == b {
        return None;
    }
    Some((if a + b == 1 { format!("THE ONLY TURNOVER WAS THE {}'", nick(if a > b { d.winner } else { d.loser })) } else { format!("{} TURNOVERS, {} OF THEM {}", a + b, a.max(b), nick(if a > b { d.winner } else { d.loser })) }, if a < b { format!("The {} had the ball {} more time{} than they were owed. They won by {}. You can do that sum yourself.", nick(d.winner), b - a, s((b - a) as i32), d.by) } else { format!("The {} gave it away {} times and won anyway. Do not teach this to children.", nick(d.winner), a) }))
}
fn beat2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let (r, x) = (c.l.record(d.winner), c.l.record(d.loser));
    if d.tie {
        return Some(("ALL OF THAT FOR NOTHING".into(), format!("The {} and the {} are exactly where they were, plus the bruises.", nick(d.winner), nick(d.loser))));
    }
    if r.streak >= 3 {
        return Some((format!("{} IN A ROW FOR THE {}", r.streak, nick(d.winner)), format!("They are {} and nobody in the building wants to talk about it, which is how you know everybody is.", r.text())));
    }
    if x.streak <= -3 {
        return Some((format!("THAT IS {} STRAIGHT FOR THE {}", -x.streak, nick(d.loser)), format!("At {} the room is quiet in the way rooms get. The coordinators were the last ones out.", x.text())));
    }
    Some((format!("THE {} HAVE THE LAST WORD, FOR NOW", nick(d.winner)), format!("That makes them {}. The {} are {}. They will see one another again, and both sides said so on the way out.", r.text(), nick(d.loser), x.text())))
}
fn long2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    match c.g.stage {
        Stage::Final => return Some((format!("THE {} ARE CHAMPIONS", nick(d.winner)), format!("{}. Everything written about them this year can be thrown out now, this included. They have the only sentence that counts.", d.score))),
        Stage::Quarter | Stage::Opening => return Some((format!("THE {} GO THROUGH", nick(d.winner)), format!("{}. The {} had a week to get ready and it took one afternoon to find out.", d.score, nick(d.loser)))),
        Stage::Semi => return Some((format!("ONE MORE FOR THE {}", nick(d.winner)), format!("The {} go home at {}. It was a good year until about the third quarter.", nick(d.loser), d.score))),
        _ => {}
    }
    if d.tie {
        return None;
    }
    let half = c.led(d.loser, 3);
    if half > 0 {
        return Some((format!("THE {} HAD IT", nick(d.loser)), format!("Up {half} after three quarters. Seasons aren't lost in one afternoon, but you can often point to the afternoon.", )));
    }
    Some((format!("WHAT IS LEFT FOR THE {}", nick(d.loser)), match c.l.fate(d.loser) {
        Some(true) => "They are in whatever happens. That is a comfort for about a day.".into(),
        Some(false) => "They are out of it. From here on the games are for people whose contracts are up.".into(),
        None => "Still alive. The table is kinder to them than the film will be.".into(),
    }))
}
fn weekly2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let (w, x) = (c.total(d.winner), c.total(d.loser));
    if let Some(k) = d.snaps.iter().rev().find(|k| k.at_the_end() && k.end == End::Good && k.lead() > 0) {
        let who = c.l.p(k.ball);
        return Some((format!("A FOOT DECIDES IT FOR THE {}", nick(d.winner)), format!("{} from {} yards with {:.0} seconds left. All those big people run into each other for an hour, and then somebody walks out and kicks it.", full(who), k.far, k.left)));
    }
    if x.goals[1] >= x.goals[0] + 2 {
        return Some((format!("THE {} LEFT IT ON THE TEE", nick(d.loser)), format!("{} of {} at the posts. You can't lose by {} and say it was the weather.", x.goals[0], x.goals[1], d.by)));
    }
    Some((format!("{} WANTED IT MORE", nick(d.winner)), if w.rush > x.rush { format!("They ran for {} and the other side ran for {}. There is your game. There was never any other game.", w.rush, x.rush) } else { format!("They were outrun, {} to {}, and won all the same. This newspaper doesn't approve, but it can count.", x.rush, w.rush) }))
}
fn loud2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    Some(if d.upset {
        (format!("I TOLD YOU ABOUT THE {}", nick(d.winner)), format!("WHO said it? WHO? Two scores, I said! It was {}, and I don't want to hear about the details! {} should be paid by the ounce!", d.by, d.star.short()))
    } else {
        (format!("FINE. THE {}. FINE.", nick(d.winner)), format!("So I had the other side. So what! The {} were handed that game by {}, and if you call in to say otherwise I will put you on hold until spring!", nick(d.winner), d.goat.short()))
    })
}
fn burn2(c: &Ctx, rng: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    Some((format!("{} , EVERYONE", full(d.goat)).replace(" ,", ","), format!("{}. That was the line. {}", { let t = wrong(&d.gl); t[..1].to_uppercase() + &t[1..] }, one(rng, &["There are vending machines with better hands.", "We have seen parked cars get open faster.", "The bus home was right there. Some people never take a hint.", "Somebody's agent is updating a highlight reel by leaving this out."]))))
}
fn lap2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    Some((format!("WELL DONE, {}!", d.star.short()), format!("{}! What a day for {}. And honestly? The {} should be proud too. They wore matching socks and everything.", { let t = did(&d.sl); t[..1].to_uppercase() + &t[1..] }, d.star.first, nick(d.loser))))
}
fn ride2(c: &Ctx, _: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    let h = c.g.home;
    let flags = d.snaps.iter().filter(|x| x.end == End::Flag).count();
    Some(if d.tie {
        ("WE DIDN'T LOSE".into(), "Read it again. We did not lose.".into())
    } else if d.winner == h {
        (format!("OUR HOUSE. {}.", d.score), format!("Say it to our faces next time, {}. Oh wait. You just did, and look what happened.", nick(d.loser)))
    } else {
        ("WE DON'T WANT TO TALK ABOUT IT".into(), if flags > 5 { format!("{flags} flags. FLAGS. We aren't saying anything. We are only counting.") } else { format!("{} had a good day. Everybody has a good day. Nobody has two in here. See you next time.", d.star.short()) })
    })
}
fn spiral2(c: &Ctx, rng: &mut Rng) -> Out {
    let d = c.done.as_ref()?;
    Some((one(rng, &["things i yelled at a screen today", "it's 2 am and i'm watching it again", "a letter i won't send"]), format!("dear {}. {}. i'm not angry. i went for a walk. there was a dog and even the dog looked at me like it had seen the score. {}. anyway same time next week.", d.goat.short(), wrong(&d.gl), d.score)))
}

/// The outlets: name, beat, tone, and what each writes before and after.
const DESKS: [(&str, &str, Tone, Option<Desk>, Option<Desk>); 17] = [
    ("THE LEDGER", "ANALYTICS", Tone::Analytical, Some(ledger), Some(ledger2)),
    ("THE MARGIN", "FORECASTING", Tone::Analytical, Some(margin), Some(margin2)),
    ("NUMBERS DESK", "BOX SCORE", Tone::Analytical, None, Some(numbers)),
    ("THE SCOUTING WIRE", "EVALUATION", Tone::Analytical, Some(scouts), Some(scouts2)),
    ("THE CHALKBOARD", "GROUND GAME", Tone::Analytical, Some(chalk), Some(chalk2)),
    ("SECOND LEVEL", "LINE PLAY", Tone::Analytical, Some(second), Some(second2)),
    ("COVERAGE REPORT", "SECONDARY PLAY", Tone::Analytical, Some(coverage), Some(coverage2)),
    ("THE POCKET", "QUARTERBACK PLAY", Tone::Analytical, Some(pocket), Some(pocket2)),
    ("TURNOVER DESK", "POSSESSION", Tone::Analytical, Some(turnover), Some(turnover2)),
    ("THE BEAT", "SERIES HISTORY", Tone::Analytical, Some(beat), Some(beat2)),
    ("FOURTH & LONG", "THE LONG VIEW", Tone::Analytical, Some(long), Some(long2)),
    ("GRIDIRON WEEKLY", "TRADITIONAL READ", Tone::Analytical, Some(weekly), Some(weekly2)),
    ("LOUD & WRONG", "AFTERNOON RADIO", Tone::Scornful, Some(loud), Some(loud2)),
    ("BURN NOTICE", "ALL CRITICISM", Tone::Scornful, Some(burn), Some(burn2)),
    ("THE VICTORY LAP", "RELENTLESSLY POSITIVE", Tone::Scornful, Some(lap), Some(lap2)),
    ("RIDE OR DIE", "HOMER", Tone::Scornful, Some(ride), Some(ride2)),
    ("THE SPIRAL", "FAN BLOG", Tone::Scornful, Some(spiral), Some(spiral2)),
];

pub fn outlets() -> impl Iterator<Item = (&'static str, &'static str, Tone)> {
    DESKS.iter().map(|d| (d.0, d.1, d.2))
}

/// Those who post first and think later.
const LOUD: [&str; 6] = ["@gridironghoul", "@punt_enjoyer", "@BigUglyTruther", "@filmroomfraud", "@sundayscaries", "@notafootballguy"];

fn viral(c: &Ctx, who: usize) -> Option<String> {
    let (f, g) = (nick(c.fav), nick(c.dog));
    let qb = c.best(c.fav, Pos::Passer);
    Some(match (&c.done, who) {
        (None, 0) => format!("can smell a {g} win from here. it smells like coolant"),
        (None, 1) => format!("{f} vs {g}. over/under on punts is six. i have ironed my jersey"),
        (None, 2) => format!("it will be won by the {} line and nobody will say so on tv", if c.group(c.fav, &LINE, &[STRENGTH]) >= c.group(c.dog, &LINE, &[STRENGTH]) { &f } else { &g }),
        (None, 3) => format!("watched 9 hours of {} tape (i watched a trailer) and i'm worried about the eyes", qb.short()),
        (None, 4) => format!("{} percent. {} percent they said. i'm not going to sleep", pct(c.odds), pct(c.odds)),
        (None, _) => format!("which ones are the {f}? asking so i can nod at the right time"),
        (Some(d), 0) => format!("{} {}. feeding time", nick(d.winner), d.score),
        (Some(d), 1) => match c.total(c.fav).punts + c.total(c.dog).punts {
            0 => format!("{} plays. not one punt. i drove four hours", d.snaps.len()),
            n => format!("{n} punt{}. {}", s(n as i32), if n > 6 { "best game of the year and it isn't close" } else { "could have been more. could always be more" }),
        },
        (Some(d), 2) => {
            let (a, b) = (c.total(d.winner).sacked, c.total(d.loser).sacked);
            if a + b == 0 { return None }
            format!("{} sacks today. count the hands on the ground not the hands in the air. i keep telling you", a + b)
        }
        (Some(d), 3) => format!("breaking down {}'s day frame by frame (thread) (there is no thread)", d.goat.short()),
        (Some(d), 4) => if d.by <= 3 { format!("lost a year of my life in the last {} plays", d.snaps.iter().filter(|s| s.quarter == 4).count()) } else { format!("it was {} and i still thought we could come back. it's monday soon", d.score) },
        (Some(d), _) => format!("so {} is good right? someone at work said {} and i want to say something back", d.star.short(), did(&d.sl)),
    })
}

/// Everything there is about a game: what was written before it, or after.
pub fn about(l: &League, g: &Game, after: bool) -> Vec<Story> {
    // (Before the first draft there is nobody to write about.)
    if after && g.played.is_none() || g.clubs().iter().any(|c| l.club(*c).sheet.is_empty()) {
        return Vec::new();
    }
    let mut c = Ctx::new(l, g);
    if !after {
        c.done = None;
    }
    let mut out = Vec::new();
    for (k, (outlet, beat, tone, pre, post)) in DESKS.iter().enumerate() {
        let mut rng = Rng::stream(l.seed ^ ((g.id as u64) << 8) ^ ((k as u64) << 1) ^ after as u64, "press");
        // (The loud ones don't get round to every game.)
        if *tone == Tone::Scornful && rng.f32() < 0.35 {
            continue;
        }
        if let Some((head, body)) = if after { post } else { pre }.and_then(|f| f(&c, &mut rng)) {
            out.push(Story { outlet, beat, tone: *tone, head: if *outlet == "THE SPIRAL" { head } else { head.to_uppercase() }, body, game: g.id, after });
        }
    }
    for (k, h) in LOUD.iter().enumerate() {
        let mut rng = Rng::stream(l.seed ^ ((g.id as u64) << 8) ^ ((k as u64) << 1) ^ after as u64, "viral");
        if rng.f32() < 0.45
            && let Some(t) = viral(&c, k) {
                out.push(Story { outlet: h, beat: "ONLINE", tone: Tone::Viral, head: String::new(), body: t, game: g.id, after });
            }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_of_papers() {
        let mut l = League::found(8);
        let mut heard = std::collections::BTreeSet::new();
        for _ in 0..12 {
            for g in l.games.iter().filter(|g| g.week == l.week) {
                for s in about(&l, g, false) {
                    assert!(s.body.is_ascii() && !s.body.contains("  ") && !s.body.contains(".."), "{s:?}");
                    heard.insert((s.outlet, false));
                }
            }
            l.advance_week();
            for g in l.games.iter().filter(|g| g.week + 1 == l.week) {
                let all = about(&l, g, true);
                assert!(all.len() >= 8 && all == about(&l, g, true));
                for s in all {
                    assert!(s.body.is_ascii() && !s.body.contains("  ") && !s.body.contains(".."), "{s:?}");
                    heard.insert((s.outlet, true));
                }
            }
        }
        assert_eq!(heard.len(), 17 * 2 - 1 + 6 * 2, "{heard:?}");
        if std::env::var("SHOW").is_ok() {
            let g = &l.games[l.games.len() - 1];
            for s in about(&l, g, false).iter().chain(&about(&l, g, true)) {
                println!("[{} / {}] {}\n  {}", s.outlet, s.beat, s.head, s.body);
            }
        }
    }
}
