//! Playbooks: which there are, what is in them, and plays of one's own. A play is drawn on a field seen from above: press
//! somebody and pull, and that is the way they run. Under the field stands whose ball it is, from the snap on; beside it
//! what the one who is chosen does. TRY IT plays it out, with everybody in it, and shows it from above.

use crate::chalk::{self, Art};
use crate::kit::{self, BONE, DIM, Face, INK, LINE, LIT, Out, PANEL, RED, ROW, see};
use crate::pads::Hands;
use crate::pen::Pen;
use crate::trying::Trace;
use margins::books::{self, Kept, List};
use margins::design::{self, CORNERS, Design, Does, MOST_STEPS, NAMED, NAMES, SHORT, Spot, Step};
use margins::eleven::Kind;
use margins::play::WIDE;
use margins::seven::YARD;
use russet_render::UiShape;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};

/// What somebody is, in whole words.
const WHOLE: [&str; 11] = ["QUARTERBACK", "WIDEOUT, LEFT", "WIDEOUT, RIGHT", "SLOT", "RUNNING BACK", "TIGHT END", "LEFT TACKLE", "LEFT GUARD", "CENTER", "RIGHT GUARD", "RIGHT TACKLE"];
/// How much of the field there is to draw on: behind the line, and beyond it (m).
const BACK: f32 = 9.6;
const AHEAD: f32 = 20.4;
/// Letters a name can have.
const LONG: usize = 26;

/// One thing about whose ball it is for a while.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Who,
    Runs,
    Throws,
    Fakes,
    /// How it gets to the next one, and how soon.
    Tosses,
    Late,
    Gone,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Do {
    Back,
    /// Which book is looked at, and whether what isn't in it is shown, to put it in.
    Book(usize),
    More(bool),
    New,
    Name,
    Delete,
    Quick,
    Club,
    /// A play: to open it, or to put it into the book or take it out.
    Play(u32),
    Put(u32),
    Draw,
    // ---- On the board.
    Title,
    From(usize),
    Flip,
    Undo,
    Tool(Tool),
    Man(usize),
    Runs(bool),
    Route(usize),
    First,
    Still,
    Line,
    /// Who snaps it.
    Snaps,
    Step(usize, Part),
    Gives,
    Try,
    Save,
    Scrap,
}

/// What a pull with the mouse draws.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Tool {
    #[default]
    Ways,
    Place,
    Motion,
}

/// Whom the next press on the field is to choose, and what for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ask {
    Snaps,
    Has(usize),
    Fakes(usize),
    Gives,
}

/// What the mouse holds.
enum Hold {
    /// Somebody: what it has drawn so far.
    Man(usize, Vec<[f32; 2]>),
    Corner(usize, usize),
}

/// What comes of something.
pub enum Event {
    Nothing,
    Leave,
    /// The club it was opened for plays out of this one from now on.
    Club(String),
    /// Somebody is to play this out.
    Try(Design),
}

#[derive(Default)]
pub struct Studio {
    pub kept: Kept,
    draws: bool,
    /// The book that is looked at, by name; how far its plays are moved up (rows).
    book: String,
    more: bool,
    from: i32,
    rows: i32,
    /// For which club it was opened (what it is called, and its book).
    pub club: Option<(String, String)>,
    d: Design,
    before: Vec<Design>,
    /// What the play is called where it is kept (none: it is a new one).
    was: Option<String>,
    on: usize,
    tool: Tool,
    ask: Option<Ask>,
    hold: Option<Hold>,
    typing: Option<(Do, String)>,
    sure: Option<Do>,
    said: (f32, String),
    /// A play that is being tried, and how long it has been shown.
    coming: Option<Receiver<Option<Trace>>>,
    trace: Option<(Trace, f32)>,
    tries: u64,
    places: Vec<([f32; 4], Do)>,
    hot: Option<Do>,
    was_in: Hands,
    since: f32,
    clock: f32,
    /// The field on the screen: where the ball lies, how large a metre is, and the whole of it.
    field: ([f32; 2], f32, [f32; 4]),
    arts: HashMap<u32, Art>,
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn fine(q: [f32; 2]) -> [f32; 2] {
    let edge = WIDE - 1.3;
    [(q[0].clamp(-BACK + 0.6, 24.0) * 10.0).round() / 10.0, (q[1].clamp(-edge, edge) * 10.0).round() / 10.0]
}

/// What was drawn by hand, with no more corners than somebody can run: the ones that matter most.
fn corners(way: &[[f32; 2]]) -> Vec<[f32; 2]> {
    fn keep(way: &[[f32; 2]], much: f32, out: &mut Vec<[f32; 2]>) {
        let [a, .., b] = way else { return };
        let d = [b[0] - a[0], b[1] - a[1]];
        let long = d[0].hypot(d[1]);
        let off = |q: &[f32; 2]| if long < 0.3 { apart(*q, *a) } else { ((q[0] - a[0]) * d[1] - (q[1] - a[1]) * d[0]).abs() / long };
        let Some((k, far)) = way.iter().enumerate().skip(1).take(way.len() - 2).map(|(k, q)| (k, off(q))).max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        if far > much {
            keep(&way[..=k], much, out);
            out.push(way[k]);
            keep(&way[k..], much, out);
        }
    }
    let mut much = 0.55;
    loop {
        let mut out = Vec::new();
        keep(way, much, &mut out);
        out.extend(way.last());
        if out.len() <= CORNERS || much > 30.0 {
            out.truncate(CORNERS);
            return out.into_iter().map(fine).collect();
        }
        much *= 1.3;
    }
}

/// What happens in it, in words.
pub fn words(d: &Design) -> String {
    let n = |k: u8| SHORT[k as usize % 11];
    let mut out = format!("{} SNAPS IT TO {}.", n(d.snap[0]), n(d.snap[1]));
    for (i, s) in d.steps.iter().enumerate() {
        let mut does: Vec<String> = Vec::new();
        if s.runs {
            does.push("RUNS WITH IT".into());
        }
        if s.throws {
            does.push(match d.first.filter(|f| d.men.get(*f as usize).is_some() && d.catches(*f as usize)) {
                Some(f) => format!("THROWS, FIRST LOOK {}", n(f)),
                None => "THROWS".into(),
            });
        }
        if let Some(x) = d.steps.get(i + 1) {
            does.push(format!("{} {}", if s.tosses { "TOSSES TO" } else { "HANDS OFF TO" }, n(x.who)));
        }
        let fakes = s.fakes.map_or(String::new(), |f| format!(" FAKES TO {}, THEN", n(f)));
        out += &format!(" {}{fakes} {}.", n(s.who), if does.is_empty() { "HAS NO ACTION YET".into() } else { does.join(" OR ") });
    }
    out
}

impl Studio {
    /// It comes up. `club`: for whom, and what they play out of now.
    pub fn opens(&mut self, club: Option<(String, String)>) {
        self.kept = books::load();
        books::takes(&self.kept);
        let first = club.as_ref().map(|c| c.1.clone()).or_else(|| self.kept.quick.clone()).filter(|n| books::find(n).is_some()).unwrap_or_else(|| books::book(0).name.into());
        *self = Studio { kept: std::mem::take(&mut self.kept), club, book: first, was_in: self.was_in, since: 0.0, said: (99.0, String::new()), ..Default::default() };
    }

    /// Whether what is pressed are letters now.
    pub fn types(&self) -> bool {
        self.typing.is_some()
    }

    fn say(&mut self, t: impl Into<String>) {
        self.said = (0.0, t.into());
    }

    /// Writes down what there is, and has the game know it.
    fn keeps(&mut self) {
        books::takes(&self.kept);
        self.arts.clear();
        if let Err(e) = books::save(&self.kept) {
            self.say(format!("IT COULDN'T BE SAVED: {e}"));
        }
    }
    fn own(&mut self) -> Option<&mut List> {
        let name = self.book.clone();
        self.kept.books.iter_mut().find(|b| b.name == name)
    }
    fn is_own(&self) -> bool {
        self.kept.books.iter().any(|b| b.name == self.book)
    }
    /// The books on the left: the special ones first, then all there are.
    fn list(&self) -> Vec<String> {
        books::list().into_iter().map(|k| books::book(k).name.to_string()).collect()
    }
    /// Every play there is, each once.
    fn all(&self) -> Vec<u32> {
        let own = self.kept.plays.iter().filter_map(|d| books::named(&d.name)).filter(|k| *k >= books::given());
        own.chain(0..books::given()).collect()
    }
    /// The plays that are shown.
    fn shown(&self) -> Vec<u32> {
        let has = books::find(&self.book).map_or(Vec::new(), |k| books::book(k).plays.clone());
        if self.more { self.all().into_iter().filter(|k| !has.contains(k)).collect() } else { has }
    }
    fn free(&self, name: &str) -> String {
        let taken = |n: &str| books::find(n).is_some() || books::named(n).is_some();
        if !taken(name) {
            return name.into();
        }
        (2..).map(|k| format!("{name} {k}")).find(|n| !taken(n)).unwrap_or_default()
    }

    /// Before something about the play changes.
    fn change(&mut self) {
        if self.before.last() != Some(&self.d) {
            self.before.push(self.d.clone());
        }
        if self.before.len() > 80 {
            self.before.remove(0);
        }
        self.trace = None;
    }
    fn open(&mut self, d: Design, was: Option<String>) {
        self.on = d.steps.last().map_or(0, |s| s.who as usize);
        (self.d, self.was, self.draws, self.since) = (d, was, true, 0.0);
        self.before.clear();
        (self.ask, self.hold, self.trace, self.coming, self.sure, self.tool) = (None, None, None, None, None, Tool::Ways);
    }

    /// Does it.
    pub fn act(&mut self, x: Do) -> Event {
        // (Whatever was being written is that now, unless it is what was pressed.)
        if let Some((d, t)) = self.typing.take_if(|t| t.0 != x) {
            self.called(d, t);
        }
        if self.sure != Some(x) {
            self.sure = None;
        }
        match x {
            Do::Back if self.ask.is_some() || self.trace.is_some() => (self.ask, self.trace) = (None, None),
            Do::Back if self.draws => {
                // (Nothing is thrown away by one press.)
                let same = self.before.is_empty() || self.was.as_ref().is_some_and(|w| self.kept.plays.iter().any(|d| d.name == *w && *d == self.d));
                if same || self.sure == Some(Do::Back) {
                    (self.draws, self.since, self.sure) = (false, 0.0, None);
                } else {
                    self.sure = Some(Do::Back);
                    self.say("NOT SAVED. PRESS AGAIN TO LEAVE WITHOUT SAVING.");
                }
            }
            Do::Back => return Event::Leave,
            Do::Book(k) => {
                if let Some(n) = self.list().get(k) {
                    (self.book, self.more, self.from) = (n.clone(), false, 0);
                }
            }
            Do::More(m) => (self.more, self.from) = (m, 0),
            Do::New => {
                // (A copy of the one that is looked at: it is easier to take out than to begin with nothing.)
                let plays: Vec<String> = self.plays_of(&self.book);
                let name = self.free("MY PLAYBOOK");
                self.kept.books.push(List { name: name.clone(), about: format!("COPY OF {}", self.book), plays });
                (self.book, self.more, self.from) = (name, false, 0);
                self.keeps();
                self.say("COPY CREATED. YOU CAN ADD, REMOVE AND RENAME.");
            }
            Do::Name | Do::Title => match self.typing.take() {
                Some((d, t)) => self.called(d, t),
                None => self.typing = Some((x, if x == Do::Name { self.book.clone() } else { self.d.name.clone() })),
            },
            Do::Delete => {
                if self.sure != Some(x) {
                    self.sure = Some(x);
                } else {
                    let name = std::mem::replace(&mut self.book, books::book(0).name.into());
                    self.kept.books.retain(|b| b.name != name);
                    if self.kept.quick.as_ref() == Some(&name) {
                        self.kept.quick = None;
                    }
                    books::drops(&name);
                    self.keeps();
                    (self.sure, self.more, self.from) = (None, false, 0);
                }
            }
            Do::Quick => {
                self.kept.quick = if self.kept.quick.as_ref() == Some(&self.book) { None } else { Some(self.book.clone()) };
                self.keeps();
            }
            Do::Club => {
                if let Some(c) = &mut self.club {
                    c.1 = self.book.clone();
                }
                return Event::Club(self.book.clone());
            }
            Do::Play(k) => {
                let c = books::play(k);
                let own = self.kept.plays.iter().find(|d| d.name == c.name).cloned();
                match own {
                    Some(d) => self.open(d.clone(), Some(d.name)),
                    None => {
                        // (One that comes with the game stays what it is: this is another one that begins the same.)
                        let d = Design { name: self.free(&format!("MY {}", c.name)).chars().take(LONG).collect(), ..Design::of(c, k) };
                        self.open(d, None);
                    }
                }
            }
            Do::Put(k) => {
                let name = books::play(k).name.to_string();
                let mut said = None;
                if let Some(b) = self.own() {
                    if let Some(i) = b.plays.iter().position(|n| *n == name) {
                        if b.plays.len() > 1 { drop(b.plays.remove(i)) } else { said = Some("A PLAYBOOK NEEDS AT LEAST ONE PLAY") }
                    } else if b.plays.len() < books::MOST {
                        b.plays.push(name);
                    } else {
                        said = Some("THIS PLAYBOOK IS FULL");
                    }
                }
                said.into_iter().for_each(|s| self.say(s));
                self.keeps();
            }
            Do::Draw => {
                let men = design::formation(NAMES[0]).unwrap_or_default().into_iter().map(|at| Spot { at, ..Default::default() }).collect();
                let d = Design { name: self.free("MY PLAY"), from: NAMES[0].into(), men, snap: [8, 0], steps: vec![Step { who: 0, throws: true, ..Default::default() }], ..Default::default() };
                self.open(d, None);
                self.on = 1;
                self.say("DRAG FROM A PLAYER TO DRAW THEIR ROUTE");
            }
            Do::From(k) => {
                let Some(at) = NAMES.get(k).and_then(|n| design::formation(n)) else { return Event::Nothing };
                self.change();
                self.d.from = NAMES[k].into();
                for (m, at) in self.d.men.iter_mut().zip(at) {
                    // (Their way goes with them.)
                    let by = at[1] - m.at[1];
                    m.way.iter_mut().for_each(|q| *q = fine([q[0], q[1] + by]));
                    (m.at, m.moves) = (at, None);
                }
                self.named();
            }
            Do::Flip => {
                self.change();
                for m in &mut self.d.men {
                    m.at[1] = -m.at[1];
                    m.way.iter_mut().chain(&mut m.moves).for_each(|q| q[1] = -q[1]);
                }
                // (Left and right of the same kind change places, so that everybody is still called what they are.)
                for (a, b) in [(1usize, 2usize), (6, 10), (7, 9)] {
                    self.d.men.swap(a, b);
                    let to = |k: &mut u8| if *k == a as u8 { *k = b as u8 } else if *k == b as u8 { *k = a as u8 };
                    self.d.snap.iter_mut().chain(&mut self.d.first).for_each(to);
                    self.d.steps.iter_mut().for_each(|s| { to(&mut s.who); s.fakes.iter_mut().for_each(to) });
                }
            }
            Do::Undo => {
                if let Some(d) = self.before.pop() {
                    (self.d, self.trace) = (d, None);
                }
            }
            Do::Tool(t) => (self.tool, self.ask) = (t, None),
            Do::Man(k) => self.picks(k),
            Do::Runs(r) => {
                self.change();
                let m = &mut self.d.men[self.on];
                m.does = if r { Does::Runs } else { Does::Blocks };
                if r && m.way.is_empty() {
                    m.way = design::laid("HITCH", 0.0, m.moves.unwrap_or(m.at), 0.0).unwrap_or_default();
                }
                if !r {
                    m.way.clear();
                }
                self.named();
            }
            Do::Route(k) => {
                self.change();
                let has = self.has(self.on);
                let m = &mut self.d.men[self.on];
                if let Some(w) = design::laid(NAMED[k % NAMED.len()].0, 0.0, m.moves.unwrap_or(m.at), 0.0) {
                    m.way = w.into_iter().map(fine).collect();
                    if !has {
                        m.does = Does::Runs;
                    }
                }
            }
            Do::First => {
                self.change();
                self.d.first = if self.d.first == Some(self.on as u8) { None } else { Some(self.on as u8) };
            }
            Do::Still => {
                self.change();
                self.d.men[self.on].moves = None;
            }
            Do::Line => {
                self.change();
                self.d.line = (self.d.line + 1) % 5;
            }
            Do::Snaps => self.asks_for(Ask::Snaps),
            Do::Gives => {
                if self.d.steps.len() < MOST_STEPS {
                    self.asks_for(Ask::Gives);
                }
            }
            Do::Step(i, part) => {
                if i >= self.d.steps.len() {
                    return Event::Nothing;
                }
                match part {
                    Part::Who => self.asks_for(Ask::Has(i)),
                    Part::Fakes if self.d.steps[i].fakes.is_none() => self.asks_for(Ask::Fakes(i)),
                    _ => {
                        self.change();
                        let s = &mut self.d.steps[i];
                        match part {
                            Part::Runs => s.runs = !s.runs,
                            Part::Throws => s.throws = !s.throws,
                            Part::Fakes => s.fakes = None,
                            Part::Tosses => s.tosses = !s.tosses,
                            Part::Late => s.after = [0.0, 0.4, 0.8, 1.2][([0.0, 0.4, 0.8, 1.2].iter().filter(|x| **x <= s.after + 0.05).count()) % 4],
                            Part::Gone => {
                                self.d.steps.truncate(i.max(1));
                                // (Whoever has it last has to do something with it.)
                                if let Some(l) = self.d.steps.last_mut().filter(|l| !l.runs && !l.throws) {
                                    if l.who == 0 { l.throws = true } else { l.runs = true }
                                }
                            }
                            Part::Who => {}
                        }
                        self.named();
                    }
                }
            }
            Do::Try => {
                if let Some(w) = self.d.wrong() {
                    self.say(w);
                } else if self.coming.is_none() {
                    (self.trace, self.ask) = (None, None);
                    self.tries += 1;
                    return Event::Try(self.d.clone());
                }
            }
            Do::Save => self.saves(),
            Do::Scrap => {
                if self.sure != Some(x) {
                    self.sure = Some(x);
                } else if let Some(w) = self.was.take() {
                    self.kept.plays.retain(|d| d.name != w);
                    for b in &mut self.kept.books {
                        b.plays.retain(|n| *n != w);
                    }
                    let empty: Vec<String> = self.kept.books.iter().filter(|b| b.plays.is_empty()).map(|b| b.name.clone()).collect();
                    empty.iter().for_each(|n| books::drops(n));
                    self.kept.books.retain(|b| !b.plays.is_empty());
                    if books::find(&self.book).is_none() {
                        self.book = books::book(0).name.into();
                    }
                    self.keeps();
                    (self.draws, self.sure) = (false, None);
                }
            }
        }
        Event::Nothing
    }

    fn plays_of(&self, book: &str) -> Vec<String> {
        books::find(book).map_or(Vec::new(), |k| books::book(k).plays.iter().map(|p| books::play(*p).name.to_string()).collect())
    }

    /// Something has been given a name.
    fn called(&mut self, d: Do, t: String) {
        let t = t.trim().to_string();
        if t.is_empty() {
            return;
        }
        if d == Do::Title {
            if t != self.d.name {
                self.change();
                self.d.name = t;
            }
            return;
        }
        if t == self.book || d != Do::Name {
            return;
        }
        if books::find(&t).is_some() {
            return self.say("THAT NAME IS ALREADY USED");
        }
        let old = self.book.clone();
        if let Some(b) = self.own() {
            b.name = t.clone();
            if self.kept.quick.as_ref() == Some(&old) {
                self.kept.quick = Some(t.clone());
            }
            self.book = t;
            books::drops(&old);
            self.keeps();
        }
    }

    /// Into the book with it, and if there is none of one's own yet, into a new one.
    fn saves(&mut self) {
        if let Some(w) = self.d.wrong() {
            return self.say(w);
        }
        let name = self.d.name.clone();
        let taken = self.was.as_ref() != Some(&name) && (self.kept.plays.iter().any(|d| d.name == name) || books::named(&name).is_some_and(|k| k < books::given()));
        if taken {
            return self.say("THAT NAME IS ALREADY USED. CHOOSE ANOTHER ONE.");
        }
        if self.kept.plays.len() >= books::MOST && self.was.is_none() {
            return self.say("THERE IS NO ROOM FOR MORE PLAYS");
        }
        match self.was.as_ref().and_then(|w| self.kept.plays.iter_mut().find(|d| d.name == *w)) {
            Some(d) => *d = self.d.clone(),
            None => self.kept.plays.push(self.d.clone()),
        }
        // (Its new name everywhere it is in.)
        if let Some(w) = self.was.replace(name.clone()).filter(|w| *w != name) {
            self.kept.books.iter_mut().flat_map(|b| &mut b.plays).filter(|n| **n == w).for_each(|n| *n = name.clone());
        }
        let mut new = false;
        if !self.is_own() {
            let plays = self.plays_of(&self.book);
            let book = self.kept.books.first().map_or_else(|| { new = true; self.free("MY PLAYBOOK") }, |b| b.name.clone());
            if new {
                self.kept.books.push(List { name: book.clone(), about: format!("COPY OF {} WITH YOUR PLAYS", self.book), plays });
                self.kept.quick = Some(book.clone());
            }
            self.book = book;
        }
        if let Some(b) = self.own() && !b.plays.contains(&name) && b.plays.len() < books::MOST {
            // (One's own come first.)
            b.plays.insert(0, name);
        }
        self.keeps();
        self.before.clear();
        let book = self.book.clone();
        self.say(if new { format!("SAVED IN A NEW PLAYBOOK, {book}. QUICK PLAY NOW USES IT.") } else { format!("SAVED IN {book}") });
    }

    /// The formation is called what it is, or nobody's.
    fn named(&mut self) {
        let same = |n: &str| design::formation(n).is_some_and(|f| f.iter().zip(&self.d.men).all(|(a, m)| apart(*a, m.at) < 0.15));
        self.d.from = if same(&self.d.from) { self.d.from.clone() } else { NAMES.into_iter().find(|n| same(n)).unwrap_or("CUSTOM").into() };
        if self.d.first.is_some_and(|f| !self.d.catches(f as usize)) {
            self.d.first = None;
        }
    }
    /// Whether the ball is theirs for a while in it.
    fn has(&self, k: usize) -> bool {
        self.d.steps.iter().any(|s| s.who as usize == k)
    }
    fn asks_for(&mut self, a: Ask) {
        self.ask = if self.ask == Some(a) { None } else { Some(a) };
        self.trace = None;
    }

    /// Somebody is pressed: for what was asked, or to see what they do.
    fn picks(&mut self, k: usize) {
        let who = k as u8;
        match self.ask.take() {
            None => self.on = k.min(10),
            Some(a) => {
                self.change();
                let d = &mut self.d;
                match a {
                    Ask::Snaps => {
                        // (Whoever snaps it stands at the ball: the two change places.)
                        let old = d.snap[0] as usize;
                        if who != d.snap[1] && old != k {
                            let at = d.men[old].at;
                            d.men[old].at = d.men[k].at;
                            d.men[k].at = at;
                            d.snap[0] = who;
                        }
                    }
                    Ask::Has(i) => {
                        if i == 0 && who != d.snap[0] {
                            d.snap[1] = who;
                            d.steps[0].who = who;
                        } else if i > 0 && d.steps.get(i - 1).is_some_and(|s| s.who != who) && d.steps.get(i + 1).is_none_or(|s| s.who != who) {
                            d.steps[i].who = who;
                        } else {
                            self.say("A PLAYER CAN'T HAND THE BALL TO THEMSELVES");
                        }
                    }
                    Ask::Fakes(i) => {
                        if d.steps[i].who != who {
                            d.steps[i].fakes = Some(who);
                        }
                    }
                    Ask::Gives => {
                        if d.steps.last().is_some_and(|s| s.who != who) {
                            // (First of all he only gives it away. That he may also keep it or throw it is for whoever draws it.)
                            if let Some(s) = d.steps.last_mut() {
                                (s.runs, s.throws) = (false, false);
                            }
                            let throws = who == 0;
                            d.steps.push(Step { who, runs: !throws, throws, ..Default::default() });
                        }
                    }
                }
                self.on = k;
                self.named();
            }
        }
    }

    // ---- The mouse.

    fn place(&self, m: [f32; 2]) -> [f32; 2] {
        let (c, s, _) = self.field;
        [(c[1] - m[1]) / s, (m[0] - c[0]) / s]
    }
    /// Who is there.
    fn near(&self, q: [f32; 2]) -> Option<usize> {
        let far = |k: usize| { let m = &self.d.men[k]; apart(m.at, q).min(m.moves.map_or(99.0, |x| apart(x, q))) };
        (0..self.d.men.len()).min_by(|a, b| far(*a).total_cmp(&far(*b))).filter(|k| far(*k) < 0.95)
    }
    /// A press on the field is that; anything else isn't its.
    pub fn grabs(&mut self, m: Option<[f32; 2]>) -> bool {
        let Some(m) = m.filter(|_| self.draws) else { return false };
        let [x, y, w, h] = self.field.2;
        if !((x..x + w).contains(&m[0]) && (y..y + h).contains(&m[1])) || self.places.iter().any(|(r, d)| !matches!(d, Do::Man(_)) && inside(*r, m)) {
            return false;
        }
        if let Some((d, t)) = self.typing.take() {
            self.called(d, t);
        }
        if self.trace.take().is_some() {
            return true;
        }
        let q = self.place(m);
        let man = self.near(q);
        if self.ask.is_some() {
            match man {
                Some(k) => self.picks(k),
                None => self.ask = None,
            }
            return true;
        }
        let far = man.map_or(99.0, |k| apart(self.d.men[k].at, q));
        if let Some(c) = self.d.men[self.on].way.iter().position(|c| apart(*c, q) < 0.75 && apart(*c, q) < far) {
            self.change();
            self.hold = Some(Hold::Corner(self.on, c));
        } else if let Some(k) = man {
            self.on = k;
            self.change();
            self.hold = Some(Hold::Man(k, vec![q]));
        }
        true
    }
    /// It has moved: with somebody in its hand, that is drawn.
    fn moves(&mut self, m: Option<[f32; 2]>) {
        let Some(q) = m.map(|m| fine(self.place(m))) else { return };
        match &mut self.hold {
            Some(Hold::Corner(k, c)) => self.d.men[*k].way[*c] = q,
            Some(Hold::Man(k, way)) => {
                if way.last().is_none_or(|l| apart(*l, q) > 0.2) {
                    way.push(q);
                }
                // (Only once it has gone somewhere: a press alone doesn't move anybody.)
                if self.tool == Tool::Place && apart(way[0], q) > 0.25 {
                    self.d.men[*k].at = [q[0].min(-0.5), q[1]];
                }
            }
            None => {}
        }
    }
    /// Somebody is pressed and pulled along there, by so much each time (m from where he stands across, from the line up
    /// the field), for pictures and tests.
    pub fn draws(&mut self, k: usize, way: &[[f32; 2]]) {
        let (c, s, _) = self.field;
        let at = self.d.men[k].at;
        let px = |q: [f32; 2]| Some([c[0] + q[1] * s, c[1] - q[0] * s]);
        assert!(self.grabs(px(at)));
        let mut was = at;
        for q in way {
            let to = [q[0], at[1] + q[1]];
            (1..=12).for_each(|i| { let u = i as f32 / 12.0; self.step(px([was[0] + (to[0] - was[0]) * u, was[1] + (to[1] - was[1]) * u]), 0.01) });
            was = to;
        }
        self.lets_go();
    }
    pub fn lets_go(&mut self) {
        let Some(h) = self.hold.take() else { return };
        if let Hold::Man(k, way) = h {
            let far = way.iter().map(|q| apart(*q, way[0])).fold(0.0, f32::max);
            let m = &mut self.d.men[k];
            match self.tool {
                _ if far < 0.9 && self.tool != Tool::Place => {}
                Tool::Ways => {
                    m.way = corners(&way);
                    // (It is the way of what they do: whoever blocks goes there to block, until one says that they catch.)
                }
                Tool::Motion => {
                    m.moves = way.last().map(|q| [q[0].min(-0.9), q[1]]);
                    let (to, from) = (m.moves.unwrap_or(m.at), m.at);
                    m.way.iter_mut().for_each(|q| *q = fine([q[0], q[1] + to[1] - from[1]]));
                }
                Tool::Place => {}
            }
        }
        if self.before.last() == Some(&self.d) {
            self.before.pop();
        }
        self.named();
    }
    /// The other button: where somebody goes is taken off them. (What they do stays, for the next line that is drawn.)
    pub fn right(&mut self, m: Option<[f32; 2]>) {
        let Some(k) = m.filter(|_| self.draws && self.hold.is_none()).and_then(|m| self.near(self.place(m))) else { return };
        self.change();
        self.on = k;
        let m = &mut self.d.men[k];
        (m.way, m.moves) = (Vec::new(), None);
        self.named();
    }
    pub fn rolls(&mut self, by: i32) {
        self.from = (self.from + by.signum()).clamp(0, self.rows.max(0));
    }
    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Do> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| inside(*r, m)).map(|x| x.1)
    }

    /// Letters.
    pub fn typed(&mut self, t: &str) {
        let Some((d, s)) = &mut self.typing else { return };
        for c in t.chars() {
            match c {
                '\r' | '\n' => {
                    let (d, s) = (*d, std::mem::take(s));
                    self.typing = None;
                    return self.called(d, s);
                }
                '\u{1b}' => {
                    self.typing = None;
                    return;
                }
                '\u{8}' => drop(s.pop()),
                c if s.len() < LONG && (c.is_ascii_alphanumeric() || " -'&!?.".contains(c)) => s.push(c.to_ascii_uppercase()),
                _ => {}
            }
        }
    }

    /// What is new in the hands: from one thing to the next, and what is chosen.
    pub fn asks(&mut self, h: Hands) -> Vec<Do> {
        use margins::{A, AGAIN, B, LB, RB, SNAP, X, Y};
        let was = std::mem::replace(&mut self.was_in, h);
        let fresh = h.buttons & !was.buttons;
        let way = |h: &Hands| {
            let (x, y) = (h.left[0] + h.right[0], h.left[1] + h.right[1]);
            if x.abs().max(y.abs()) < 0.5 { [0.0; 2] } else if x.abs() > y.abs() { [x.signum(), 0.0] } else { [0.0, -y.signum()] }
        };
        let now = way(&h);
        let mut out = Vec::new();
        if now != [0.0; 2] && now != way(&was) {
            let mid = |r: [f32; 4]| [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5];
            let from = self.hot.and_then(|d| self.places.iter().find(|p| p.1 == d)).map(|p| mid(p.0));
            self.hot = match from {
                None => self.places.first().map(|p| p.1),
                Some(f) => self.places.iter().filter_map(|(r, d)| {
                    let c = mid(*r);
                    let to = [c[0] - f[0], c[1] - f[1]];
                    let (on, off) = (to[0] * now[0] + to[1] * now[1], (to[0] * now[1] - to[1] * now[0]).abs());
                    (on > 2.0).then_some((on + 2.5 * off, *d))
                }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1).or_else(|| { if now[1] != 0.0 && !self.draws { self.rolls(now[1] as i32) } self.hot }),
            };
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.extend(self.hot);
        }
        if self.draws {
            out.extend((fresh & Y != 0).then_some(Do::Try));
            out.extend((fresh & X != 0).then_some(Do::Undo));
        } else {
            self.rolls_by((fresh & RB != 0) as i32 - (fresh & LB != 0) as i32);
        }
        if fresh & B != 0 {
            out.push(Do::Back);
        }
        out
    }
    fn rolls_by(&mut self, by: i32) {
        if by != 0 {
            self.rolls(by);
        }
    }

    /// Somebody tries a play: here comes what it looked like.
    pub fn waits(&mut self, r: Receiver<Option<Trace>>) {
        self.coming = Some(r);
    }
    pub fn tries(&self) -> u64 {
        self.tries
    }

    pub fn step(&mut self, mouse: Option<[f32; 2]>, dt: f32) {
        (self.since, self.clock, self.said.0) = (self.since + dt, self.clock + dt, self.said.0 + dt);
        if let Some(d) = self.under(mouse) {
            self.hot = Some(d);
        }
        self.moves(mouse);
        if let Some(r) = &self.coming {
            match r.try_recv() {
                Ok(t) => {
                    self.coming = None;
                    match t {
                        Some(t) if self.draws => self.trace = Some((t, 0.0)),
                        Some(_) => {}
                        None => self.say("THE TEST COULDN'T START"),
                    }
                }
                Err(TryRecvError::Disconnected) => self.coming = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if let Some((t, at)) = &mut self.trace {
            *at += dt;
            // (Over, and after a while from the start again.)
            if *at > t.long() + 3.0 {
                *at = 0.0;
            }
        }
    }

    // ---- The picture.

    pub fn draw(&mut self, size: (f32, f32)) -> Out {
        let mut out = Vec::new();
        let k = (size.1 / 1080.0).min(size.0 / 1900.0).max(0.1);
        let mut places = Vec::new();
        let mut p = Pen { out: &mut out, k, w: size.0 / k, h: size.1 / k, places: &mut places, on: self.hot, since: self.since };
        p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
        for (x, y) in [(22.0, 22.0), (p.w - 22.0, 22.0), (22.0, p.h - 22.0), (p.w - 22.0, p.h - 22.0)] {
            p.plus(x, y);
        }
        if self.draws { self.board(&mut p) } else { self.shelf(&mut p) }
        if self.said.0 < 6.0 && !self.said.1.is_empty() {
            let w = p.wide(Face::Bold, 14.0, &self.said.1) + 52.0;
            let (x, y) = ((p.w - w) * 0.5, p.h - 62.0);
            p.rect(x, y, w, 40.0, BONE, 1.0);
            p.t(Face::Bold, 14.0, &self.said.1, x + 26.0, y + 20.0, INK);
        }
        self.places = places;
        out
    }

    fn button(&self, p: &mut Pen<Do>, d: Do, word: &str, [x, y, w, h]: [f32; 4], on: bool) {
        let sure = self.sure == Some(d);
        let lit = p.place(d, x, y, w, h);
        p.rect(x, y, w, h, if sure { RED } else if on { BONE } else if lit { LIT } else { ROW }, 1.0);
        if on && lit {
            p.frame(x - 2.0, y - 2.0, w + 4.0, h + 4.0, 2.0, LIT);
        }
        let word = if sure { "CONFIRM?" } else { word };
        let long = p.wide(Face::Bold, 13.0, word).min(w - 12.0);
        p.fit(Face::Bold, 13.0, word, x + (w - long) * 0.5, y + h * 0.5, w - 12.0, if on || lit || sure { INK } else { BONE });
    }

    /// A name that can be written: as it is, or as far as it has got.
    fn title(&self, p: &mut Pen<Do>, d: Do, name: &str, x: f32, y: f32, room: f32, high: f32) -> f32 {
        let own = self.typing.as_ref().filter(|t| t.0 == d);
        let t = own.map_or(name, |t| &t.1);
        let l = p.fit(Face::Big, high, t, x, y, room, LIT);
        if own.is_some() {
            if (self.clock * 2.0).fract() < 0.6 {
                p.rect(x + l.min(room) + 5.0, y - high * 0.42, 3.0, high * 0.84, LIT, 1.0);
            }
            p.rect(x, y + high * 0.56, room, 2.0, LIT, 1.0);
        }
        l
    }

    /// The books, and what is in the one that is chosen.
    fn shelf(&mut self, p: &mut Pen<Do>) {
        let (edge, top) = (44.0, 40.0);
        self.button(p, Do::Back, "BACK", [edge, top, 110.0, 40.0], false);
        p.t(Face::Big, 46.0, "PLAYBOOKS", edge + 138.0, top + 20.0, LIT);
        self.button(p, Do::Draw, "DRAW A PLAY", [p.w - edge - 260.0, top, 260.0, 52.0], true);
        // On the left all there are.
        let (lx, lw, mut y) = (edge, 380.0, 132.0);
        let all = self.list();
        let high = ((p.h - y - 120.0) / (all.len() + 1) as f32).min(64.0);
        for (i, name) in all.iter().enumerate() {
            let own = *name == self.book;
            let lit = p.place(Do::Book(i), lx, y, lw, high - 5.0);
            p.rect(lx, y, lw, high - 5.0, if own { BONE } else if lit { ROW } else { PANEL }, 1.0);
            let m = y + (high - 5.0) * 0.5;
            let b = books::find(name).map(books::book);
            p.fit(Face::Bold, 16.0, name, lx + 18.0, m, lw - 150.0, if own { INK } else { BONE });
            let mut x = lx + lw - 16.0;
            p.right(Face::Mono, 12.0, &format!("{}", b.map_or(0, |b| b.plays.len())), x, m, if own { INK } else { DIM });
            x -= 42.0;
            let clubs = self.club.as_ref().is_some_and(|c| c.1 == *name);
            let tag = if clubs { "YOUR TEAM" } else if self.club.is_none() && self.kept.quick.as_ref() == Some(name) { "QUICK PLAY" } else if b.is_some_and(|b| b.own) { "YOURS" } else { "" };
            p.right(Face::Mono, 11.0, tag, x, m, if own { INK } else if clubs { LIT } else { DIM });
            y += high;
        }
        self.button(p, Do::New, "MAKE A COPY OF THIS ONE", [lx, y + 4.0, lw, (high - 5.0).min(46.0)], false);
        // On the right what is in it.
        let x = lx + lw + 36.0;
        let w = p.w - edge - x;
        let own = self.is_own();
        let about = books::find(&self.book).map(books::book).map_or("", |b| b.about).to_uppercase();
        let name = self.book.clone();
        self.title(p, Do::Name, &name, x, 156.0, 620.0, 44.0);
        p.fit(Face::Mono, 13.0, &about, x, 198.0, w, DIM);
        let mut bx = x + w;
        let mut put = |s: &Studio, p: &mut Pen<Do>, d: Do, word: &str, bw: f32, on: bool| { bx -= bw; s.button(p, d, word, [bx, 138.0, bw - 8.0, 38.0], on) };
        match &self.club {
            Some(c) => put(self, p, Do::Club, &if c.1 == self.book { format!("{} USE THIS PLAYBOOK", c.0) } else { format!("USE IT FOR THE {}", c.0) }, 330.0, c.1 == self.book),
            None => put(self, p, Do::Quick, if self.kept.quick.as_ref() == Some(&self.book) { "USED IN QUICK PLAY" } else { "USE IT IN QUICK PLAY" }, 270.0, self.kept.quick.as_ref() == Some(&self.book)),
        }
        if own {
            put(self, p, Do::Delete, "DELETE", 110.0, false);
            put(self, p, Do::Name, "RENAME", 110.0, false);
        }
        let shown = self.shown();
        let y = 224.0;
        if own {
            p.tabs(&[("PLAYS IN THIS PLAYBOOK", Do::More(false)), ("ADD PLAYS", Do::More(true))], self.more as usize, x, y, 38.0, 13.0);
        } else {
            p.t(Face::Mono, 12.0, "CLICK A PLAY TO EDIT A COPY OF IT. COPY THE PLAYBOOK TO CHANGE ITS PLAYS.", x, y + 19.0, DIM);
        }
        p.right(Face::Mono, 12.0, &format!("{} PLAYS", shown.len()), x + w, y + 19.0, DIM);
        let y = y + 50.0;
        let n = ((w + 12.0) / 250.0).floor().max(1.0) as usize;
        let cw = (w + 12.0) / n as f32 - 12.0;
        let ch = 206.0;
        let fits = ((p.h - 84.0 - y + 12.0) / (ch + 12.0)).floor().max(1.0) as usize;
        self.rows = shown.len().div_ceil(n) as i32 - fits as i32;
        self.from = self.from.clamp(0, self.rows.max(0));
        for (i, k) in shown.iter().copied().skip(self.from as usize * n).take(fits * n).enumerate() {
            let (cx, cy) = (x + (i % n) as f32 * (cw + 12.0), y + (i / n) as f32 * (ch + 12.0));
            let c = books::play(k);
            let art = self.arts.entry(k).or_insert_with(|| {
                let q = margins::play::Play { eleven: 1, call: k, down: 1, line: -10.0 * YARD, first: 0.0, ..Default::default() };
                chalk::called(&q)
            });
            let lit = p.place(Do::Play(k), cx, cy, cw, ch);
            p.rect(cx, cy, cw, ch, PANEL, 1.0);
            let from = p.out.len();
            let (pk, foot) = (p.k, 50.0);
            let s = cw / 37.0;
            chalk::ways(p.out, art, [cx * pk, cy * pk, cw * pk, (ch - foot) * pk], [(cx + cw * 0.5) * pk, (cy + (ch - foot) * 0.68) * pk], s * pk, pk * 0.86);
            kit::clip(p.out, from, [cx * pk, cy * pk, (cx + cw) * pk, (cy + ch - foot) * pk]);
            p.rect(cx, cy + ch - foot, cw, foot, if lit { LIT } else { ROW }, 1.0);
            let ink = if lit { INK } else { BONE };
            p.fit(Face::Bold, 15.0, c.name, cx + 12.0, cy + ch - foot + 17.0, cw - 24.0, ink);
            p.fit(Face::Mono, 11.0, c.formation(), cx + 12.0, cy + ch - foot + 36.0, cw - 110.0, if lit { INK } else { DIM });
            p.right(Face::Mono, 11.0, kind(c.kind), cx + cw - 12.0, cy + ch - foot + 36.0, if lit { INK } else { DIM });
            if own {
                let d = Do::Put(k);
                let on = p.place(d, cx + cw - 84.0, cy + 8.0, 76.0, 26.0);
                p.rect(cx + cw - 84.0, cy + 8.0, 76.0, 26.0, if on { LIT } else { LINE }, 1.0);
                p.center(Face::Bold, 11.0, if self.more { "PUT IN" } else { "REMOVE" }, cx + cw - 46.0, cy + 21.0, if on { INK } else { BONE });
            }
        }
        if self.rows > 0 {
            let (bx, by, bh) = (p.w - 24.0, y, fits as f32 * (ch + 12.0) - 12.0);
            let all = (self.rows + fits as i32) as f32;
            p.rect(bx, by, 4.0, bh, ROW, 1.0);
            p.rect(bx, by + bh * self.from as f32 / all, 4.0, bh * fits as f32 / all, LIT, 1.0);
        }
    }

    /// A play on the board.
    fn board(&mut self, p: &mut Pen<Do>) {
        let (edge, top) = (44.0, 40.0);
        self.button(p, Do::Back, "BACK", [edge, top, 110.0, 40.0], false);
        let name = self.d.name.clone();
        let l = self.title(p, Do::Title, &name, edge + 138.0, top + 20.0, 700.0, 46.0);
        self.button(p, Do::Title, if self.typing.is_some() { "DONE" } else { "RENAME" }, [edge + 138.0 + if self.typing.is_some() { 720.0 } else { l + 24.0 }, top + 4.0, 100.0, 32.0], false);
        let x = p.w - edge;
        self.button(p, Do::Save, "SAVE", [x - 170.0, top, 170.0, 46.0], true);
        self.button(p, Do::Try, if self.coming.is_some() { ["RUNNING THE PLAY", "RUNNING THE PLAY .", "RUNNING THE PLAY . .", "RUNNING THE PLAY . . ."][(self.clock * 3.0) as usize % 4] } else { "TRY IT" }, [x - 360.0, top, 180.0, 46.0], false);
        self.button(p, Do::Undo, "UNDO", [x - 470.0, top, 100.0, 46.0], false);
        if self.was.is_some() {
            self.button(p, Do::Scrap, "DELETE", [x - 580.0, top, 100.0, 46.0], false);
        }
        let y = 116.0;
        let (lw, rw) = (270.0, 340.0);
        self.formations(p, edge, y, lw);
        self.man(p, p.w - edge - rw, y, rw);
        let (cx, cw) = (edge + lw + 28.0, p.w - 2.0 * edge - lw - rw - 56.0);
        self.grass(p, cx, y, cw, 674.0);
        self.ball(p, cx, y + 690.0, cw);
        // What it comes to, and what is still wrong with it.
        let foot = p.h - 84.0;
        let (say, c) = match (self.ask, self.d.wrong()) {
            (Some(a), _) => (match a {
                Ask::Snaps => "CLICK THE PLAYER WHO SNAPS THE BALL.",
                Ask::Has(0) => "CLICK THE PLAYER WHO GETS THE SNAP.",
                Ask::Has(_) | Ask::Gives => "CLICK THE PLAYER WHO GETS THE BALL.",
                Ask::Fakes(_) => "CLICK THE PLAYER THEY FAKE THE HANDOFF TO.",
            }.to_string(), LIT),
            (_, Some(w)) => (format!("CAN'T SAVE YET: {w}."), RED),
            _ => (words(&self.d), BONE),
        };
        p.para(Face::Mono, 14.0, &say, cx, foot + 4.0, cw, 2, c);
    }

    fn formations(&mut self, p: &mut Pen<Do>, x: f32, y: f32, w: f32) {
        p.head("FORMATION", x, y + 8.0, w);
        let mut at = y + 30.0;
        for (i, n) in NAMES.into_iter().enumerate() {
            let own = self.d.from == n;
            let lit = p.place(Do::From(i), x, at, w, 29.0);
            p.rect(x, at, w, 29.0, if own { BONE } else if lit { ROW } else { PANEL }, 1.0);
            p.t(Face::Bold, 13.0, n, x + 14.0, at + 14.5, if own { INK } else { BONE });
            at += 32.0;
        }
        if self.d.from == "CUSTOM" {
            p.t(Face::Mono, 12.0, "CURRENT: CUSTOM FORMATION", x, at + 14.0, LIT);
        }
        at += 34.0;
        self.button(p, Do::Flip, "FLIP THE PLAY", [x, at, w, 36.0], false);
        let line = ["AUTOMATIC", "STRAIGHT AHEAD", "OUTSIDE", "POWER", "COUNTER"][self.d.line as usize % 5];
        self.button(p, Do::Line, &format!("LINE BLOCKING: {line}"), [x, at + 42.0, w, 36.0], false);
    }

    /// Whoever is chosen, and what they do.
    fn man(&mut self, p: &mut Pen<Do>, x: f32, y: f32, w: f32) {
        let k = self.on.min(10);
        let (has, m) = (self.has(k), self.d.men[k].clone());
        p.head("PLAYER", x, y + 8.0, w);
        p.rect(x, y + 30.0, 64.0, 64.0, BONE, 1.0);
        p.center(Face::Big, 30.0, SHORT[k], x + 32.0, y + 62.0, INK);
        p.fit(Face::Bold, 19.0, WHOLE[k], x + 80.0, y + 50.0, w - 80.0, LIT);
        let catches = self.d.catches(k);
        let what = if has { "HAS THE BALL IN THIS PLAY" } else if self.d.snap[0] as usize == k && !catches { "SNAPS IT, THEN BLOCKS" } else if catches { "RUNS A ROUTE, CAN CATCH" } else if m.does == Does::Runs && m.way.is_empty() { "NO ROUTE YET: DRAW ONE" } else if m.way.is_empty() { "BLOCKS" } else { "RUNS THE ROUTE, THEN BLOCKS" };
        p.fit(Face::Mono, 12.0, what, x + 80.0, y + 76.0, w - 80.0, DIM);
        let mut at = y + 110.0;
        let half = (w - 8.0) * 0.5;
        self.button(p, Do::Runs(false), "BLOCKS", [x, at, half, 40.0], m.does == Does::Blocks && !has);
        self.button(p, Do::Runs(true), "RUNS A ROUTE", [x + half + 8.0, at, half, 40.0], m.does == Does::Runs);
        at += 48.0;
        self.button(p, Do::First, if self.d.first == Some(k as u8) { "FIRST READ" } else { "SET AS FIRST READ" }, [x, at, w, 40.0], self.d.first == Some(k as u8));
        at += 62.0;
        p.head("ROUTES", x, at + 4.0, w);
        at += 24.0;
        let third = (w - 12.0) / 3.0;
        for (i, (n, _)) in NAMED.into_iter().enumerate() {
            let (cx, cy) = (x + (i % 3) as f32 * (third + 6.0), at + (i / 3) as f32 * 40.0);
            let own = design::laid(n, 0.0, m.moves.unwrap_or(m.at), 0.0).is_some_and(|r| r.len() == m.way.len() && r.iter().zip(&m.way).all(|(a, b)| apart(fine(*a), *b) < 0.06));
            self.button(p, Do::Route(i), n, [cx, cy, third, 34.0], own);
        }
        at += 7.0 * 40.0 + 20.0;
        p.head("BEFORE THE SNAP", x, at, w);
        at += 20.0;
        if m.moves.is_some() {
            self.button(p, Do::Still, "NO MOTION", [x, at, w, 36.0], false);
        } else {
            p.para(Face::Mono, 12.0, "CHOOSE MOTION ABOVE THE FIELD, THEN DRAG THE PLAYER TO WHERE THEY MOVE BEFORE THE SNAP.", x, at + 10.0, w, 3, DIM);
        }
        at += 92.0;
        let say = if m.does == Does::Blocks && !has { "THIS PLAYER BLOCKS. THE LINE YOU DRAW IS THEIR PATH TO THE BLOCK. CHOOSE RUNS A ROUTE TO MAKE THEM A RECEIVER." } else { "DRAG A CORNER OF A ROUTE TO MOVE IT. RIGHT CLICK A PLAYER TO DELETE THEIR ROUTE." };
        p.para(Face::Mono, 12.0, say, x, at, w, 3, DIM);
    }

    /// The field, from above.
    fn grass(&mut self, p: &mut Pen<Do>, x: f32, y: f32, w: f32, h: f32) {
        let s = (w / (2.0 * WIDE + 1.6)).min((h - 4.0) / (BACK + AHEAD));
        let fw = (2.0 * WIDE + 1.6) * s;
        let c = [x + w * 0.5, y + AHEAD * s];
        let fx = c[0] - fw * 0.5;
        p.rect(x, y, w, h, PANEL, 1.0);
        let pk = p.k;
        self.field = (c.map(|v| v * pk), s * pk, [x, y, w, h].map(|v| v * pk));
        let to = |q: [f32; 2]| [c[0] + q[1] * s, c[1] - q[0] * s];
        // (Every five yards a line, and short ones for each.)
        for n in -2..=4i32 {
            let ly = c[1] - n as f32 * 5.0 * YARD * s;
            if ly > y + 2.0 && ly < y + h - 2.0 {
                p.rect(fx, ly, fw, if n == 0 { 3.0 } else { 1.4 }, if n == 0 { BONE } else { LINE }, if n == 0 { 0.9 } else { 0.7 });
                if n != 0 {
                    p.t(Face::Mono, 11.0, &format!("{}{}", if n > 0 { "+" } else { "-" }, 5 * n.abs()), fx + 8.0, ly - 10.0, DIM);
                }
            }
        }
        for n in -10..=22 {
            let ly = c[1] - n as f32 * YARD * s;
            if ly > y && ly < y + h {
                for z in [-WIDE, -2.8, 2.8, WIDE] {
                    p.rect(c[0] + z * s - 4.0, ly, 8.0, 1.2, LINE, 0.8);
                }
            }
        }
        if let Some((t, at)) = self.trace.take() {
            self.played(p, &t, at, &to, [x, y, w, h], s);
            self.trace = Some((t, at));
            self.button(p, Do::Back, "BACK TO DRAWING", [x + w - 190.0, y + 12.0, 178.0, 34.0], false);
            self.button(p, Do::Try, "RUN AGAIN", [x + w - 320.0, y + 12.0, 122.0, 34.0], false);
            return;
        }
        let from = p.out.len();
        let runs = !self.d.steps.iter().any(|s| s.throws);
        let last = self.d.steps.last().map(|s| s.who as usize);
        let drawn = match &self.hold { Some(Hold::Man(k, w)) if self.tool != Tool::Place && w.len() > 2 => Some((*k, w.clone())), _ => None };
        // From whom it goes to whom.
        let stands = |m: &Spot| m.moves.unwrap_or(m.at);
        for q in self.d.steps.windows(2) {
            let (a, b) = (to(stands(&self.d.men[q[0].who as usize])), to(stands(&self.d.men[q[1].who as usize])));
            chalk::dots(p.out, a.map(|v| v * pk), b.map(|v| v * pk), 3.0 * pk, 5.0 * pk, see(BONE, 0.8));
        }
        for (k, m) in self.d.men.iter().enumerate() {
            let own = k == self.on;
            let red = if runs { last == Some(k) } else { self.d.first == Some(k as u8) };
            let c = if red { RED } else if own { LIT } else { PALER };
            let start = stands(m);
            if let Some(x) = m.moves {
                chalk::dots(p.out, to(m.at).map(|v| v * pk), to(x).map(|v| v * pk), 2.6 * pk, 7.0 * pk, see(DIM, 1.0));
            }
            let way: Vec<[f32; 2]> = match &drawn {
                Some((j, w)) if *j == k && self.tool == Tool::Ways => w.clone(),
                _ => std::iter::once(start).chain(m.way.iter().copied()).collect(),
            };
            if way.len() > 1 {
                // (Whoever goes somewhere to block: a bar at the end, not an arrow.)
                let blocks = m.does == Does::Blocks && !self.has(k);
                let pts: Vec<[f32; 2]> = way.iter().map(|q| to(*q)).collect();
                arrow(p, &pts, if own { 4.6 } else { 3.2 }, c, blocks);
                if own && drawn.is_none() {
                    for q in &pts[1..] {
                        p.rect(q[0] - 5.0, q[1] - 5.0, 10.0, 10.0, INK, 1.0);
                        p.frame(q[0] - 5.0, q[1] - 5.0, 10.0, 10.0, 2.0, LIT);
                    }
                }
            }
        }
        if let Some((_, w)) = drawn.as_ref().filter(|_| self.tool == Tool::Motion) {
            for q in w.windows(2) {
                p.line(to(q[0]), to(q[1]), 2.6, LIT, 0.8);
            }
        }
        for (k, m) in self.d.men.iter().enumerate() {
            let own = k == self.on;
            let has = self.d.snap[1] as usize == k;
            let r = 0.50 * s;
            for (q, pale) in m.moves.map(|q| (q, false)).into_iter().chain([(m.at, m.moves.is_some())]) {
                let a = to(q);
                let over = p.place(Do::Man(k), a[0] - r * 1.15, a[1] - r * 1.15, 2.3 * r, 2.3 * r);
                let waits = self.ask.is_some() && (self.clock * 2.6).fract() < 0.55;
                if own || over || waits {
                    disc(p, a, r + 4.0, if waits { LIT } else { BONE }, 1.0);
                    disc(p, a, r + 2.0, INK, 1.0);
                }
                disc(p, a, r, if pale { ROW } else if has { LIT } else if k > 5 { [120, 120, 127] } else { BONE }, 1.0);
                p.center(Face::Bold, 11.0, SHORT[k], a[0], a[1], if pale { DIM } else { INK });
            }
        }
        kit::clip(p.out, from, [x * pk, y * pk, (x + w) * pk, (y + h) * pk]);
        // What a pull does.
        let tools = [("DRAW ROUTES", Tool::Ways), ("MOVE PLAYERS", Tool::Place), ("MOTION", Tool::Motion)];
        let mut at = x + 12.0;
        for (word, t) in tools {
            self.button(p, Do::Tool(t), word, [at, y + 12.0, 150.0, 34.0], self.tool == t);
            at += 156.0;
        }
    }

    /// How it went, when it was tried.
    fn played(&self, p: &mut Pen<Do>, t: &Trace, at: f32, to: &dyn Fn([f32; 2]) -> [f32; 2], b: [f32; 4], s: f32) {
        let from = p.out.len();
        let pk = p.k;
        let Some(f) = t.at(at) else { return };
        // (Where the ball has been.)
        for q in t.ball(at).windows(2) {
            p.line(to(q[0]), to(q[1]), 2.0, RED, 0.55);
        }
        let r = 0.50 * s;
        for m in &f.men {
            let c = to(m.at);
            if m.theirs {
                for e in [-1.0f32, 1.0] {
                    p.line([c[0] - r * 0.7, c[1] - e * r * 0.7], [c[0] + r * 0.7, c[1] + e * r * 0.7], 3.0, if m.has { RED } else { DIM }, 1.0);
                }
            } else {
                disc(p, c, r, if m.has { RED } else if m.who > 5 { [120, 120, 127] } else { BONE }, 1.0);
                p.center(Face::Bold, 11.0, SHORT[m.who.min(10)], c[0], c[1], INK);
            }
        }
        let c = to(f.ball);
        disc(p, c, 5.5, INK, 1.0);
        disc(p, c, 4.0, RED, 1.0);
        kit::clip(p.out, from, [b[0] * pk, b[1] * pk, (b[0] + b[2]) * pk, (b[1] + b[3]) * pk]);
        let over = at >= t.long();
        let say = if over { t.end.clone() } else { format!("{:.1} S", (at - t.snap).max(0.0)) };
        let w = p.wide(Face::Big, 34.0, &say) + 40.0;
        p.rect(b[0] + 12.0, b[1] + 12.0, w, 56.0, if over { LIT } else { INK }, 1.0);
        p.t(Face::Big, 34.0, &say, b[0] + 32.0, b[1] + 40.0, if over { INK } else { BONE });
    }

    /// Whose ball it is, from the snap on.
    fn ball(&mut self, p: &mut Pen<Do>, x: f32, y: f32, w: f32) {
        p.head("THE BALL", x, y + 8.0, w);
        let (top, h) = (y + 26.0, 132.0);
        let n = self.d.steps.len();
        let (snap, more) = (130.0, 124.0);
        let gap = 8.0;
        let one = ((w - snap - gap - if n < MOST_STEPS { more + gap } else { 0.0 } + gap) / n as f32 - gap).min(300.0);
        // Who snaps it.
        let ask = |a: Ask| self.ask == Some(a);
        p.rect(x, top, snap, h, PANEL, 1.0);
        self.button(p, Do::Snaps, SHORT[self.d.snap[0] as usize % 11], [x + 8.0, top + 8.0, snap - 16.0, 40.0], ask(Ask::Snaps));
        p.center(Face::Mono, 11.0, "SNAPS IT TO", x + snap * 0.5, top + 66.0, DIM);
        kit::chevron(p.out, (x + snap * 0.5) * p.k, (top + 98.0) * p.k, 20.0 * p.k, 1.0, see(BONE, 1.0));
        let mut at = x + snap + gap;
        for (i, s) in self.d.steps.clone().into_iter().enumerate() {
            let next = self.d.steps.get(i + 1);
            p.rect(at, top, one, h, PANEL, 1.0);
            let iw = one - 16.0;
            let name = SHORT[s.who as usize % 11];
            let gone = i > 0;
            self.button(p, Do::Step(i, Part::Who), name, [at + 8.0, top + 8.0, if gone { iw - 36.0 } else { iw }, 32.0], ask(Ask::Has(i)));
            if gone {
                self.button(p, Do::Step(i, Part::Gone), "X", [at + one - 40.0, top + 8.0, 32.0, 32.0], false);
            }
            let half = (iw - 6.0) * 0.5;
            let (r1, r2) = (top + 46.0, top + 88.0);
            let (run, throw) = if next.is_some() { ("CAN RUN", "CAN THROW") } else { ("RUNS", "THROWS") };
            self.button(p, Do::Step(i, Part::Runs), run, [at + 8.0, r1, half, 36.0], s.runs);
            self.button(p, Do::Step(i, Part::Throws), throw, [at + 14.0 + half, r1, half, 36.0], s.throws);
            match next {
                Some(_) => {
                    self.button(p, Do::Step(i, Part::Tosses), if s.tosses { "TOSSES TO" } else { "HANDS OFF TO" }, [at + 8.0, r2, half + 20.0, 36.0], false);
                    self.button(p, Do::Step(i, Part::Late), &if s.after < 0.05 { "RIGHT AWAY".into() } else { format!("{:.1} S", s.after) }, [at + 34.0 + half, r2, half - 20.0, 36.0], false);
                }
                None => self.button(p, Do::Step(i, Part::Fakes), &s.fakes.map_or("FAKE A HANDOFF FIRST".into(), |f| format!("FAKES TO {}", SHORT[f as usize % 11])), [at + 8.0, r2, iw, 36.0], s.fakes.is_some() || ask(Ask::Fakes(i))),
            }
            at += one + gap;
        }
        if n < MOST_STEPS {
            self.button(p, Do::Gives, "HAND IT OFF", [at, top, more, h], ask(Ask::Gives));
        }
    }
}

const PALER: kit::C = [176, 176, 184];

fn inside(r: [f32; 4], m: [f32; 2]) -> bool {
    (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])
}
fn disc(p: &mut Pen<Do>, c: [f32; 2], r: f32, rgb: kit::C, a: f32) {
    let k = p.k;
    p.out.push(UiShape::panel((c[0] - r) * k, (c[1] - r) * k, 2.0 * r * k, 2.0 * r * k, r * k, see(rgb, a)));
}
/// A way with an arrow at its end, or a bar.
fn arrow(p: &mut Pen<Do>, pts: &[[f32; 2]], thick: f32, c: kit::C, bar: bool) {
    for q in pts.windows(2) {
        p.line(q[0], q[1], thick, c, 1.0);
    }
    let [.., a, b] = pts else { return };
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(0.01);
    let d = [d[0] / l, d[1] / l];
    for e in [-1.0f32, 1.0] {
        let (on, off) = if bar { (0.0, 9.0) } else { (9.5, 7.5) };
        p.line(*b, [b[0] - d[0] * on + e * d[1] * off, b[1] - d[1] * on - e * d[0] * off], thick, c, 1.0);
    }
}
pub fn kind(k: Kind) -> &'static str {
    match k { Kind::Run => "RUN", Kind::Read => "OPTION", Kind::Rpo => "RPO", Kind::Pass => "PASS", Kind::Fake => "PLAY ACTION" }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The play somebody asked for, drawn from nothing with the mouse: the runner stands behind the center and gets the
    /// snap, runs it himself or tosses it to the passer, who throws it. It is kept, and then it is there to be called.
    #[test]
    fn a_play_drawn_by_hand_is_there_to_be_played() {
        let file = std::env::temp_dir().join(format!("margins-studio-{}.json", std::process::id()));
        *books::PLACE.write().unwrap() = Some(file.clone());
        let mut s = Studio::default();
        s.opens(None);
        s.draw((1920.0, 1080.0));
        s.act(Do::Draw);
        s.draw((1920.0, 1080.0));
        assert!(s.d.wrong().is_some(), "nobody runs a route yet");
        let under = NAMES.iter().position(|n| *n == "RB UNDER CENTER").unwrap();
        for d in [Do::From(under), Do::Step(0, Part::Who), Do::Man(4), Do::Gives, Do::Man(0), Do::Step(0, Part::Runs), Do::Step(0, Part::Tosses)] {
            s.act(d);
        }
        for k in [1, 2] {
            s.act(Do::Man(k));
            s.act(Do::Runs(true));
        }
        s.draws(1, &[[11.0, 0.0], [18.0, 6.0]]);
        s.draws(2, &[[9.0, 0.0], [7.5, -1.5]]);
        s.draws(4, &[[-3.4, 3.4], [2.5, 5.0]]);
        // (Somebody in the middle goes there to block, and is none to throw to until one says so.)
        s.draws(7, &[[-2.0, 2.0], [1.5, 4.0]]);
        assert!(s.d.men[7].way.len() >= 2 && !s.d.catches(7) && s.d.catches(1) && s.d.catches(2) && !s.d.catches(0));
        s.act(Do::Runs(true));
        assert!(s.d.catches(7));
        s.act(Do::Undo);
        assert!(!s.d.catches(7));
        // The same for everybody: whoever is set to block goes there to block, whoever runs a route gets a new one.
        for k in [3, 5] {
            s.act(Do::Man(k));
            s.act(Do::Runs(false));
            s.draws(k, &[[2.0, 0.0], [4.0, 5.0]]);
            assert!(!s.d.men[k].way.is_empty() && s.d.men[k].does == Does::Blocks && !s.d.catches(k), "{k}");
            s.act(Do::Runs(true));
            assert!(s.d.catches(k));
            s.draws(k, &[[6.0, 0.0], [9.0, 3.0]]);
            assert!(s.d.catches(k), "{k}");
            (0..3).for_each(|_| drop(s.act(Do::Undo)));
        }
        for (k, q) in [(1, [18.0, 6.0]), (2, [7.5, -1.5])] {
            let m = &s.d.men[k];
            let end = m.way[m.way.len() - 1];
            assert!(m.way.len() <= CORNERS && apart(end, [q[0], m.at[1] + q[1]]) < 0.3, "{k}: {:?}", m.way);
        }
        s.act(Do::Man(2));
        s.act(Do::First);
        assert_eq!((s.d.wrong(), s.d.kind(), s.d.from.as_str()), (None, Kind::Rpo, "RB UNDER CENTER"));
        assert_eq!(words(&s.d), "C SNAPS IT TO RB. RB RUNS WITH IT OR TOSSES TO QB. QB THROWS, FIRST LOOK Z.");
        s.act(Do::Title);
        s.typed("\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}odd one\r");
        s.act(Do::Save);
        let k = books::named("ODD ONE").expect("it is there");
        assert!(books::book(books::find(&s.book).unwrap()).plays.contains(&k) && books::play(k).design == Some(&s.d));
        assert_eq!(s.kept.quick.as_ref(), Some(&s.book));
        // All the same after it has been read again; flipped twice it is what it was; and whatever it is called later.
        assert_eq!(books::load(), s.kept);
        let was = s.d.clone();
        s.act(Do::Flip);
        assert!(s.d != was && s.d.wrong().is_none());
        s.act(Do::Flip);
        assert_eq!(s.d, was);
        s.act(Do::Title);
        s.typed(" two\r");
        s.act(Do::Save);
        assert!(s.kept.plays.len() == 1 && s.kept.books[0].plays.contains(&"ODD ONE TWO".to_string()) && !s.kept.books[0].plays.contains(&"ODD ONE".to_string()));
        // Away with it, and with the book.
        let book = s.book.clone();
        (0..2).for_each(|_| drop(s.act(Do::Scrap)));
        assert!(s.kept.plays.is_empty() && !s.draws && books::find(&book).is_some());
        (0..2).for_each(|_| drop(s.act(Do::Delete)));
        assert!(books::find(&book).is_none() && !s.list().contains(&book) && s.kept.quick.is_none());
        // Everything to press lies inside, large or small, and each thing once.
        for size in [(2560.0, 1080.0), (1920.0, 1080.0), (1280.0, 960.0), (640.0, 360.0)] {
            for draws in [false, true] {
                s.draws = draws;
                s.draw(size);
                assert!(s.places.len() > 20);
                for (r, d) in &s.places {
                    assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= size.0 + 1.0 && r[1] + r[3] <= size.1 + 1.0, "{d:?} at {size:?}: {r:?}");
                }
            }
        }
        let _ = std::fs::remove_file(file);
        *books::PLACE.write().unwrap() = None;
    }

    /// Every play that comes with the game can be opened, and is as good a play as before.
    #[test]
    fn every_play_can_be_drawn_over() {
        let mut s = Studio::default();
        s.draw((1920.0, 1080.0));
        for k in 0..books::given() {
            s.act(Do::Play(k));
            assert!(s.d.wrong().is_none(), "{}: {:?}", books::play(k).name, s.d.wrong());
            s.draw((1920.0, 1080.0));
            s.act(Do::Flip);
            assert!(s.d.wrong().is_none(), "{} flipped: {:?}", books::play(k).name, s.d.wrong());
        }
    }
}
