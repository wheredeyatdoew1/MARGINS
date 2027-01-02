//! Franchise mode: a league that runs by itself, its pages, and what somebody who runs one of its clubs can do. Every page
//! is drawn from the league as it is; whatever can be chosen on it is a [`Do`].

mod about;
mod again;
pub(crate) mod bay;
mod before;
pub mod grounds;
mod bracket;
pub mod channels;
mod coach;
mod home;
pub(crate) mod live;
mod maker;
mod mixer;
pub(crate) mod pages;
mod person;
mod room;
mod setup;
pub mod trades;
mod shown;
mod wardrobe;
mod who;

use crate::kit::{self, LIT, Out, Watch, see};
use crate::pads::Hands;
use crate::pen::Pen;
use margins::league::fixture::{Dressed, Fixture};
use margins::league::founding::Step;
use margins::league::people::{Deal, Uid};
use margins::league::press::{self, Story, Tone};
use margins::league::record::Snap;
use margins::league::sim;
use margins::league::talk::{self, Session};
use margins::league::closet;
use margins::league::{CAMP, DRAFT, FINAL, FREE, League, Pick, Row};
use russet_render::UiShape;
use std::collections::HashMap;

use bay::Bay;
pub use maker::{Hand, Make};
pub use pages::tells;
use wardrobe::Wardrobe;

/// The pages one goes to from the list on the left, the first one being the franchise's own; the last one is beside it.
pub const TABS: [&str; 14] = ["HOME", "SETTINGS", "SCHEDULE", "STANDINGS", "LEAGUE", "HISTORY", "ROSTERS", "FRANCHISES", "STAFF", "DRAFT CLASS", "FREE AGENCY", "TRADES", "MEDIA", "PLAYOFFS"];
pub const HOME: Page = Page::Tab(0);
pub const SCHEDULE: Page = Page::Tab(2);
pub const HISTORY: Page = Page::Tab(5);
pub const FRANCHISES: Page = Page::Tab(7);
pub const CLASS: Page = Page::Tab(9);
pub const AGENCY: Page = Page::Tab(10);
pub const TRADES: Page = Page::Tab(11);
pub const MEDIA: Page = Page::Tab(12);
pub const PICTURE: Page = Page::Tab(13);
/// Which of the media's tabs has the channels.
pub const CHANNELS: u8 = 1;
/// How many leagues can be kept.
pub const SLOTS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    /// Which league.
    Start,
    Tab(u8),
    Game(u32),
    /// Before a game somebody is about to watch.
    Before(u32),
    Team(u8),
    Person(Uid),
    /// Somebody of a club's staff: which club, and which of them.
    Coach(u8, u8),
    /// A play of a game, as it may have looked.
    Again(u32, u16),
    /// What a club wears.
    Kit(u8),
    /// Its stadium, and what can be changed about it.
    Stadium(u8),
    /// Who a club is, what it has done, and what can be changed about it.
    About(u8),
    /// Where somebody draws its logo.
    Maker(u8),
    /// One of the channels; its show about a week.
    Channel(u8),
    Show(u8, u8),
    /// A new league, before it begins.
    Found,
    /// The jobs are handed out.
    Hirings,
    /// The night of the draft.
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Do {
    Open(Page),
    /// What a club plays out of.
    Books(u8),
    /// Within a page: which of its tabs, and of the second row of them.
    Sub(u8),
    Side(u8),
    Back,
    // ---- The clock ----
    Day,
    Week,
    /// The same from the first page, where it is asked once more: a day, a week.
    Ask(bool),
    /// Straight to the next game of the club that is run (or the next day there is any).
    ToGame,
    Run,
    /// A league with a clock of its own stands still, or goes on.
    Hold,
    Pace(u8),
    Watch(u32),
    Play(u32),
    Sim(u32),
    /// Before a game: which uniform a side wears (home or away), and what is settled about the game.
    Wear(u8, u8),
    Rule(u8, u8),
    // ---- Lists ----
    WeekOf(u32),
    /// This game is the one looked at on the first page.
    Look(u32),
    /// The rest of a quick game isn't watched.
    Skip,
    /// A game after the season, and all that are left of its round: asked about first; then every one of them, or none.
    Tie(u32),
    Round,
    Rounds,
    NotYet,
    Story(u16),
    /// A play of a game is played again to be seen; the same once more.
    Again(u32, u16),
    Once,
    Old(u16),
    // ---- Running a club ----
    Take(u8),
    Leave,
    Captain(Uid),
    Block(Uid),
    Release(Uid),
    Sign(Uid),
    Longer(Uid, u8),
    Shop(Uid),
    Deal(u8),
    Offer(u8, bool),
    Place(u8),
    Chart,
    /// The practice squad: up for the next game or back, on to the roster, and into it.
    Call(Uid),
    Promote(Uid),
    Trains(Uid),
    Fire(u8),
    /// Which coordinator puts which trait first; and somebody their coordinator has to work with, or no longer.
    Focus(u8, i8),
    Project(Uid),
    /// The traits that don't matter much where somebody plays, shown or folded away.
    Rest,
    // ---- The draft ----
    Mine,
    All,
    Choose(Uid),
    // ---- Which league ----
    New(u8),
    Load(u8),
    Erase(u8),
    /// What it is called.
    Named(u8),
    // ---- A new one, and the rules of this one ----
    Shaped(u8),
    Build(bool),
    Dial(u8, i8),
    Begin,
    ToHirings,
    HandOut,
    Speed(u8),
    /// Somebody can do that better, or worse (while a league is being set up).
    Trait(u8, i8),
    /// The draft, as it happens; the next shot of it, and the next pick.
    See,
    Cut,
    After,
    /// The small window of it: back to the room, and closed.
    Room,
    Shut,
    // ---- The garage ----
    Shape,
    Who(bool),
    Part(u8, i8),
    Slot(u8),
    Tint(u8),
    /// A part of the unit in the studio.
    Limb(u8),
    // ---- The palette ----
    /// The wheel opens or closes; a hue on it, how light it is; what is mixed goes into the palette; one of its colours is gone.
    Wheel,
    Hue(u8),
    Light(u8),
    Add,
    Afresh,
    Drop(u8),
    /// Nothing at all: what lies over the page keeps what is below it from being pressed.
    Idle,
    Reset,
    Next(i8),
    // ---- What a club shows ----
    /// A logo: the first one, a crest, or one of the pictures.
    Logo(u16),
    /// Another shield, or how it is divided.
    Shield(u8, i8),
    Import,
    /// A picture as shapes: 0 it is that, 1 it stays a picture, 2 and 3 fewer or more colours, 4 show it.
    Vector(u8),
    Folder,
    Restore,
    /// About a stadium.
    Lay(grounds::Lay),
    /// In the logo maker.
    Make(maker::Make),
    /// In the trade center.
    Barter(trades::Barter),
    /// About a channel.
    Chan(channels::Chan),
}

/// What the window has to do about it.
pub enum Event {
    Nothing,
    /// A game is to be played: which, and whether the person plays for a club or only watches.
    Match { game: u32, plays: Option<u32>, from: Option<(sim::From, Vec<Snap>)> },
    Quit,
    /// The playbooks, for this club.
    Books(u8),
}

/// An exchange somebody could make: with whom, what they give, and a pick on top.
#[derive(Clone, PartialEq, Debug)]
pub struct Swap {
    with: u8,
    gives: Vec<Uid>,
    gets: Vec<Uid>,
    picks: Vec<Pick>,
}

/// What is worked out from the league once and stays until something has changed.
#[derive(Default)]
struct Known {
    stamp: u64,
    table: Vec<Row>,
    ranks: Vec<(u8, f32)>,
    /// Who would play on, by table, and who is sure to or sure not to.
    seeds: Vec<Vec<u8>>,
    fates: Vec<Option<bool>>,
    news: Vec<Story>,
    loud: Vec<Story>,
    said: Vec<Session>,
}

pub struct Office {
    pub l: Option<League>,
    slot: usize,
    at: Page,
    before: Vec<Page>,
    sub: HashMap<Page, u8>,
    side: HashMap<Page, u8>,
    pub places: Vec<([f32; 4], Do)>,
    pub on: Option<Do>,
    /// Which way the choice was to go when there was nothing there yet (a list has moved on instead).
    seeks: Option<([f32; 2], [f32; 4])>,
    scroll: HashMap<(Page, u8), usize>,
    /// How far the list on this page goes on.
    more: usize,
    known: Known,
    changed: u64,
    watch: Watch,
    clock: f32,
    since: f32,
    /// The league runs by itself: how many days a second, and what is left of this one.
    pub runs: bool,
    pace: u8,
    left: f32,
    /// Asked once already.
    sure: Option<Do>,
    /// The game looked at on the first page, and the one that goes by quickly.
    look: Option<u32>,
    /// What is asked about on top of the page.
    asking: Option<bracket::Asks>,
    quick: Option<home::Quick>,
    /// Until when a press on the same thing counts as the second one (s).
    until: f32,
    /// Who is to be exchanged, and what there is for them.
    pub swaps: Vec<Swap>,
    shopped: Uid,
    trades: trades::Trades,
    /// What the shows are about that were looked at, and how often somebody at a desk was changed.
    heads: (u64, HashMap<(u8, u32), Vec<String>>),
    faced: u32,
    /// Whose place on the chart is to be given to somebody else.
    placing: Option<u8>,
    week: u32,
    story: Option<u16>,
    old: usize,
    said: (f32, String),
    was: Hands,
    held: f32,
    slots: Vec<Option<setup::Slot>>,
    /// A name that is being written, and whose.
    typing: Option<(u8, String)>,
    pub plan: setup::Plan,
    hire: setup::Hire,
    night: crate::draft::Draft,
    /// All traits of somebody are shown, not only those that count.
    rest: bool,
    /// The draft that goes on whatever page this is.
    air: room::Air,
    /// For which of the league's changes somebody has been sent for.
    sent: u64,
    /// The window's width for its height.
    wide: f32,
    saving: Option<std::thread::JoinHandle<()>>,
    /// The garage.
    bay: Bay,
    /// Somebody of a staff at their desk.
    desk: crate::desk::Desk,
    wardrobe: Wardrobe,
    /// The stadium that is changed just now.
    pub yard: crate::yard::Yard,
    /// What goes on in a league with a clock.
    pub going: live::Going,
    /// How far to the right the page that is drawn just now will lie (pixels).
    aside: f32,
    mixer: mixer::Mixer,
    maker: maker::Maker,
    /// A play that is to be seen once more, and where the field it is played on is kept.
    recap: crate::recap::Recap,
    /// The show of a channel that somebody watches.
    pub news: crate::newsroom::Newsroom,
    pub scenes: std::path::PathBuf,
    shelf: crate::shelf::Shelf,
    /// Pixels in one of a page's own units.
    scale: f32,
    rivals: before::Rivals,
    pub mouse: Option<[f32; 2]>,
    /// Portraits on this page: where (pixels), and whose.
    pub faces: Vec<([f32; 4], Dressed, usize)>,
    moods: HashMap<String, crate::pilot::Mood>,
    /// What there is to tell about the club that is looked at, the pictures it could show, and somebody choosing a file.
    told: about::Known,
    pictures: Vec<String>,
    /// A picture that could become shapes: which, how many colours, and what they are kept as.
    vector: Option<(String, u8, String)>,
    asks: Option<std::sync::mpsc::Receiver<Option<std::path::PathBuf>>>,
}

const PACES: [(&str, f32); 4] = [("SLOW", 0.8), ("STEADY", 2.5), ("FAST", 8.0), ("FASTEST", 40.0)];

impl Office {
    pub fn new() -> Office {
        Office {
            l: None, slot: 0, at: Page::Start, before: Vec::new(), sub: HashMap::new(), side: HashMap::new(), places: Vec::new(), on: None, seeks: None, scroll: HashMap::new(), more: 0, known: Known::default(), changed: 1, watch: Watch::default(), clock: 0.0, since: 0.0,
            runs: false, pace: 1, left: 0.0, sure: None, look: None, asking: None, quick: None, until: 0.0, swaps: Vec::new(), shopped: 0, trades: Default::default(), placing: None, week: 1, story: None, old: 0, said: (9.0, String::new()), was: Hands::default(), held: 0.0, slots: Vec::new(), typing: None, plan: setup::Plan::new(0), hire: setup::Hire::default(), night: Default::default(), air: Default::default(), rest: false, sent: 0, wide: 16.0 / 9.0, saving: None, bay: Bay::default(), desk: Default::default(), wardrobe: Wardrobe::default(), going: Default::default(), aside: 0.0, mixer: Default::default(), maker: Default::default(), recap: Default::default(), news: Default::default(), scenes: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"), shelf: Default::default(), scale: 1.0, rivals: Default::default(), yard: Default::default(), mouse: None, faces: Vec::new(), told: Default::default(), pictures: Vec::new(), vector: None, asks: None, moods: HashMap::new(), heads: Default::default(), faced: 0,
        }
    }

    /// Where it begins: with the leagues there are, or where it was left.
    pub fn opens(&mut self) {
        if self.l.is_none() {
            self.slots = (0..SLOTS).map(setup::Slot::of).collect();
            self.at = Page::Start;
        }
        self.since = 0.0;
    }

    fn touched(&mut self) {
        self.changed += 1;
    }

    /// Keeps the league, beside everything else.
    pub fn save(&mut self) {
        let Some(l) = self.l.clone().filter(|_| self.slot < SLOTS) else { return };
        let slot = self.slot;
        let before = self.saving.take();
        self.saving = Some(std::thread::spawn(move || {
            // (One after the other.)
            before.map(|b| b.join());
            if let Err(e) = l.save(slot) {
                eprintln!("[margins] the league can't be kept: {e}");
            }
        }));
    }
    /// Waits until it is.
    pub fn done(&mut self) {
        if let Some(s) = self.saving.take() {
            let _ = s.join();
        }
    }

    fn go(&mut self, to: Page) {
        if to == self.at {
            return;
        }
        // (The tabs lie side by side: nothing is behind them.)
        if let Page::Tab(_) = to {
            self.before.clear();
        } else {
            self.before.push(self.at);
        }
        self.show(to);
    }
    fn show(&mut self, to: Page) {
        // (Whoever leaves the hall takes it along.)
        self.air.shut &= !matches!(self.at, CLASS | Page::Night);
        (self.at, self.since, self.on, self.sure, self.story, self.placing, self.typing) = (to, 0.0, None, None, None, None, None);
        self.mixer.shuts();
        self.untraced();
        self.hire = setup::Hire { speed: self.hire.speed, ..Default::default() };
        if !matches!(to, Page::Person(_)) {
            self.bay.leaves();
        }
        if !matches!(to, Page::Coach(..)) {
            self.desk.forgets();
        } else {
            (self.old, self.bay.shapes) = (0, false);
        }
        if !matches!(to, Page::Kit(_)) {
            self.wardrobe.leaves();
        }
        if !matches!(to, Page::Stadium(_)) {
            self.yard.leaves();
        } else {
            self.wardrobe.slot = 0;
            self.pictures = margins::brand::pictures();
        }
        if !matches!(to, Page::Before(_)) {
            self.rivals.leaves();
        }
        if let Page::Person(u) = to {
            self.old = usize::MAX;
            self.bay.shapes = false;
            if self.shopped != u {
                self.swaps.clear();
            }
        }
        if let Page::About(_) = to {
            self.pictures = margins::brand::pictures();
        }
        if let Page::Maker(c) = to {
            self.makes(c);
        }
        if to == SCHEDULE {
            self.week = self.l.as_ref().map_or(1, |l| l.week.min(FINAL));
        }
    }
    /// One page back. False: there is none.
    fn back(&mut self) -> bool {
        if self.mixer.over() {
            self.mixer.shuts();
            return true;
        }
        if matches!(self.at, Page::Kit(_)) && self.wardrobe.backs() {
            self.on = None;
            return true;
        }
        if self.bay.shapes {
            self.bay.shapes = false;
            self.on = None;
            return true;
        }
        if self.at == Page::Night {
            self.show(CLASS);
            return true;
        }
        // (From its lists and rules back to the two teams.)
        if matches!(self.at, Page::Before(_)) && self.sub() != 0 {
            self.sub.insert(Page::Before(0), 0);
            self.on = None;
            return true;
        }
        // (Once a game is over, there is no page before it any longer.)
        let over = |p: &Page| matches!(p, Page::Before(id) if self.l.as_ref().and_then(|l| l.game(*id)).is_none_or(|g| g.played.is_some()));
        while self.before.last().is_some_and(over) {
            self.before.pop();
        }
        if let Some(p) = self.before.pop() {
            self.show(p);
            return true;
        }
        if self.at == Page::Found {
            self.show(Page::Start);
            return true;
        }
        if self.at != HOME && self.at != Page::Start {
            self.show(HOME);
            return true;
        }
        if self.at == HOME && self.l.is_some() {
            // Out of this league, to all of them.
            self.runs = false;
            self.save();
            self.done();
            self.l = None;
            self.air = Default::default();
            self.night.forgets();
            margins::brand::nobody();
            self.opens();
            self.show(Page::Start);
            return true;
        }
        false
    }

    pub fn say(&mut self, t: impl Into<String>) {
        self.said = (0.0, t.into());
    }

    fn sub(&self) -> u8 {
        self.sub.get(&self.kind()).copied().unwrap_or(0)
    }
    fn side(&self) -> u8 {
        self.side.get(&self.kind()).copied().unwrap_or(0)
    }
    /// (Every person's page keeps the tab that was last looked at on any of them.)
    fn kind(&self) -> Page {
        match self.at {
            Page::Person(_) => Page::Person(0),
            // (What is changed about them has tabs of its own.)
            Page::Coach(..) => Page::Coach(0, self.bay.shapes as u8),
            Page::Team(_) => Page::Team(0),
            Page::Game(_) => Page::Game(0),
            Page::Kit(_) => Page::Kit(0),
            Page::Before(_) => Page::Before(0),
            Page::Stadium(_) => Page::Stadium(0),
            Page::About(_) => Page::About(0),
            Page::Maker(_) => Page::Maker(0),
            Page::Channel(_) => Page::Channel(0),
            p => p,
        }
    }
    fn from(&mut self, n: usize, shown: usize) -> usize {
        self.more = n.saturating_sub(shown);
        let key = (self.at, self.sub());
        let s = self.scroll.entry(key).or_insert(0);
        *s = (*s).min(self.more);
        *s
    }

    // ---- The hands ----
    pub fn under(&mut self, m: Option<[f32; 2]>) -> Option<Do> {
        let there = self.beneath(m);
        // (The unit in the studio isn't made of boxes: what is under the mouse is found on it.)
        if matches!(self.at, Page::Kit(_)) {
            return if matches!(there, None | Some(Do::Limb(_))) { self.wardrobe.under(m) } else { self.wardrobe.under(None); there };
        }
        there
    }
    fn beneath(&self, m: Option<[f32; 2]>) -> Option<Do> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// The nearest thing that way.
    fn toward(&self, way: [f32; 2], from: [f32; 4]) -> Option<Do> {
        let mid = |r: &[f32; 4]| [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5];
        let m = mid(&from);
        let across = way[0].abs() > way[1].abs();
        self.places.iter().filter(|(r, _)| *r != from).filter_map(|(r, d)| {
            let q = mid(r);
            // (From edge to edge that way, and how far they are out of line.)
            let (ahead, off) = if across {
                let a = if way[0] > 0.0 { r[0] - (from[0] + from[2]) } else { from[0] - (r[0] + r[2]) };
                (a, (r[1] - (from[1] + from[3])).max(from[1] - (r[1] + r[3])).max(0.0) * 3.0 + (q[1] - m[1]).abs() * 0.3)
            } else {
                let a = if way[1] > 0.0 { r[1] - (from[1] + from[3]) } else { from[1] - (r[1] + r[3]) };
                (a, (r[0] - (from[0] + from[2])).max(from[0] - (r[0] + r[2])).max(0.0) * 2.0 + (q[0] - m[0]).abs() * 0.15)
            };
            (ahead > -4.0).then_some((ahead.max(0.0) + off, *d))
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    /// A list goes on by `by` rows.
    pub fn rolls(&mut self, by: i32) -> bool {
        if self.swells(by) || self.leafs(by) {
            return true;
        }
        if matches!(self.at, Page::Stadium(_)) && self.beneath(self.mouse).is_none() {
            self.yard.nears(by);
            return true;
        }
        let key = (self.at, self.sub());
        let more = self.more as i32;
        let s = self.scroll.entry(key).or_insert(0);
        let was = *s;
        *s = (*s as i32 + by).clamp(0, more) as usize;
        *s != was
    }

    /// Shift, control and alt, for whoever draws.
    pub fn held_keys(&mut self) -> &mut [bool; 3] {
        &mut self.maker.keys
    }

    /// What is new in the hands.
    pub fn asks(&mut self, h: Hands, dt: f32) -> Vec<Do> {
        use margins::{A, AGAIN, B, JUKE_LEFT, JUKE_RIGHT, LB, RB, SNAP, X, Y};
        let was = std::mem::replace(&mut self.was, h);
        let fresh = h.buttons & !was.buttons;
        let mut out = Vec::new();
        let way = |h: &Hands| {
            let (x, y) = (h.left[0] + h.right[0], h.left[1] + h.right[1]);
            if x.abs().max(y.abs()) < 0.5 { [0.0; 2] } else if x.abs() > y.abs() { [x.signum(), 0.0] } else { [0.0, -y.signum()] }
        };
        let (now, then) = (way(&h), way(&was));
        self.held = if now == then && now != [0.0; 2] { self.held + dt } else { 0.0 };
        let again = self.held > 0.36 && (self.held / 0.075) as u32 != ((self.held - dt) / 0.075) as u32;
        if now != [0.0; 2] && (now != then || again) {
            let from = self.on.and_then(|d| self.places.iter().find(|p| p.1 == d)).map(|p| p.0);
            match from {
                None => self.on = self.first(),
                Some(from) => match self.toward(now, from) {
                    Some(d) => self.on = Some(d),
                    None if now[1] != 0.0 && self.rolls(now[1] as i32) => self.seeks = Some((now, from)),
                    None => {}
                },
            }
            self.mouse = None;
        }
        // (Q and E, or the shoulders, for the tabs.)
        let by = ((fresh & (JUKE_RIGHT | RB) != 0) as i32) - ((fresh & (JUKE_LEFT | LB) != 0) as i32);
        if by != 0 {
            out.extend(self.turns(by));
        }
        let _ = Y;
        if fresh & X != 0 {
            self.right(None);
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            // (Nothing is done that nobody has seen chosen.)
            match self.on {
                Some(d) => out.push(d),
                None if matches!(self.at, Page::Night | Page::Show(..)) => out.push(Do::Cut),
                None => (self.on, self.mouse) = (self.first(), None),
            }
        }
        if fresh & B != 0 {
            out.push(Do::Back);
        }
        out
    }

    /// Where one begins on a page: with a game if there is one to see, else below its tabs; never with what can't be
    /// taken back.
    fn first(&self) -> Option<Do> {
        let find = |f: &dyn Fn(&Do) -> bool| self.places.iter().map(|p| p.1).find(|d| f(d));
        find(&|d| matches!(d, Do::Play(_))).or_else(|| find(&|d| matches!(d, Do::Watch(_)))).or_else(|| find(&|d| !matches!(d, Do::Open(Page::Tab(_) | Page::Game(_)) | Do::Sub(_) | Do::Side(_) | Do::Back | Do::Take(_) | Do::Leave | Do::Ask(_) | Do::Release(_) | Do::Erase(_)))).or(self.places.first().map(|p| p.1))
    }

    /// The next tab: of the page if it is one with tabs of its own, else along the top.
    fn turns(&self, by: i32) -> Option<Do> {
        let n = |d: fn(u8) -> Do| (0..20).filter(|i| self.places.iter().any(|p| p.1 == d(*i))).count() as i32;
        match self.at {
            Page::Tab(t) => Some(Do::Open(Page::Tab((t as i32 + by).rem_euclid(TABS.len() as i32) as u8))),
            Page::Start => None,
            // (From one of its uniforms to the next.)
            Page::Kit(_) if self.wardrobe.about == wardrobe::About::Both => Some(Do::Side(100 + (by > 0) as u8)),
            _ => {
                let all = n(Do::Sub);
                (all > 1).then(|| Do::Sub((self.sub() as i32 + by).rem_euclid(all) as u8))
            }
        }
    }

    // ---- Doing it ----
    fn asked(&mut self, d: Do) -> bool {
        if self.sure == Some(d) {
            self.sure = None;
            return true;
        }
        self.sure = Some(d);
        false
    }

    pub fn act(&mut self, d: Do) -> Event {
        if self.sure.is_some_and(|s| s != d) {
            self.sure = None;
        }
        // (Whoever writes something and goes on to something else has finished it.)
        if let Some((k, t)) = self.typing.take_if(|t| d != Do::Named(t.0) && t.0 >= about::WRITES) {
            self.named(k, t.trim().to_string());
        }
        // (Whatever isn't about the palette closes what lies over the page.)
        if !matches!(d, Do::Wheel | Do::Hue(_) | Do::Light(_) | Do::Add | Do::Afresh | Do::Drop(_) | Do::Tint(_) | Do::Slot(_) | Do::Idle | Do::Named(mixer::HEX) | Do::Back) {
            self.mixer.shuts();
        }
        let asked = self.asking.take();
        // (A game on another day: whoever goes there leaves all that is before it behind, and says so first.)
        if let Do::Play(id) | Do::Watch(id) | Do::Sim(id) = d
            && asked.is_none() && !matches!(self.at, Page::Before(_))
            && self.l.as_ref().is_some_and(|l| !l.is_live() && l.game(id).is_some_and(|g| g.played.is_none() && (g.week, g.day) > (l.week, l.day)))
        {
            self.asking = Some(bracket::Asks::Game(id));
            return Event::Nothing;
        }
        match d {
            // (What was made there would be gone.)
            Do::Back | Do::Open(_) if self.unkept() && !self.mixer.over() && !self.asked(d) => {
                self.say("NOT SAVED. CLICK AGAIN TO LEAVE WITHOUT SAVING.");
                return Event::Nothing;
            }
            Do::Open(p) => {
                self.go(p);
                return Event::Nothing;
            }
            Do::Sub(k) => {
                let kind = self.kind();
                self.sub.insert(kind, k);
                self.bay.group = 0;
                (self.since, self.story, self.sure) = (0.0, None, None);
                if matches!(self.at, Page::Stadium(_)) {
                    self.wardrobe.slot = 0;
                }
            }
            Do::Side(k) => {
                if let Page::Kit(c) = self.at {
                    return self.wears(c, d);
                }
                let kind = self.kind();
                self.side.insert(kind, k);
            }
            Do::Idle => return Event::Nothing,
            Do::Lay(_) => return self.lays(d),
            Do::Make(m) => {
                self.making(m);
                return Event::Nothing;
            }
            Do::Wheel | Do::Hue(_) | Do::Light(_) | Do::Add | Do::Afresh | Do::Drop(_) | Do::Tint(_) => {
                self.mixed(d);
                return Event::Nothing;
            }
            Do::Wear(..) | Do::Rule(..) => {
                self.settles(d);
                return Event::Nothing;
            }
            Do::Cut => {
                match self.at { Page::Hirings => self.desk.cut(), Page::Show(..) => self.news.cut(), _ => self.night.cut() }
                return Event::Nothing;
            }
            // (The next one signs.)
            Do::After if self.at == Page::Hirings => {
                self.desk.over = true;
                return Event::Nothing;
            }
            Do::Room => {
                self.go(CLASS);
                return Event::Nothing;
            }
            Do::Shut => self.air.shut = true,
            Do::Skip => self.quick = self.quick.take().map(|q| q.ends()),
            Do::Look(id) => self.look = Some(id),
            Do::Tie(id) if self.l.as_ref().is_some_and(|l| l.is_live()) => self.go(Page::Game(id)),
            Do::Tie(id) => self.asking = Some(bracket::Asks::Game(id)),
            Do::Round if self.l.as_ref().is_some_and(|l| l.is_live()) => self.say("THIS LEAGUE RUNS ON A LIVE CLOCK"),
            Do::Round => self.asking = Some(bracket::Asks::Round),
            Do::Back | Do::NotYet if asked.is_some() => {}
            Do::Ask(week) => {
                if self.asked(d) {
                    return self.league(if week { Do::Week } else { Do::Day });
                }
                self.until = self.clock + 1.4;
            }
            Do::Back if self.quick.is_some() => self.quick = self.quick.take().map(|q| q.ends()),
            Do::Back => {
                if !self.back() {
                    self.runs = false;
                    self.save();
                    return Event::Quit;
                }
            }
            Do::Run => {
                self.runs = !self.runs;
                if !self.runs {
                    self.save();
                }
                return Event::Nothing;
            }
            Do::Pace(k) => self.pace = k,
            Do::Rest => self.rest = !self.rest,
            Do::WeekOf(w) => self.week = w,
            Do::Books(c) => return Event::Books(c),
            Do::Again(g, k) => self.again(g, k),
            Do::Once => self.recap.begins(),
            Do::Story(k) => self.story = if self.story == Some(k) { None } else { Some(k) },
            Do::Old(k) => self.old = k as usize,
            Do::New(k) => {
                self.plan = setup::Plan::new(k as usize);
                self.go(Page::Found);
                return Event::Nothing;
            }
            Do::Named(k) => {
                let now = if k == mixer::HEX { crate::palette::hex(self.mixer.color()) } else if k == maker::WORD { self.word_of_it() } else if k == grounds::WORDS { self.words_there() } else if k == maker::NAME { self.name_of_it() } else if channels::long(k).is_some() { self.aired(k) } else if k >= who::WHO { self.who_was(k) } else if k >= about::WRITES { self.written(k) } else if self.at == Page::Found { self.plan.name.clone() } else { self.slots.get(k as usize).and_then(|s| s.as_ref()).map_or(String::new(), |s| s.name.clone()) };
                match self.typing.take() {
                    // (Pressed once more: that is what it is called.)
                    Some((_, t)) => self.named(k, t.trim().to_string()),
                    None => self.typing = Some((k, now)),
                }
            }
            Do::Logo(_) | Do::Shield(..) | Do::Vector(_) | Do::Import | Do::Folder | Do::Restore => return self.brands(d),
            Do::Shaped(k) => (self.plan.shape, self.plan.rules) = (Some(k), margins::league::Rules { live: self.plan.rules.live, ..margins::league::shape::shaped(k as usize) }),
            Do::Build(b) => self.plan.build = b,
            Do::Dial(k, by) if self.at == Page::Found => {
                let r = &mut self.plan.rules;
                (margins::league::shape::DIALS[k as usize % margins::league::shape::SET].turn)(r, by as i32);
                *r = r.clone().sane();
                self.plan.shape = (0..margins::league::shape::SHAPES.len() as u8).find(|i| margins::league::Rules { live: self.plan.rules.live, ..margins::league::shape::shaped(*i as usize) } == self.plan.rules);
            }
            Do::Begin => {
                self.slot = self.plan.slot;
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
                let mut l = League::with(seed, self.plan.rules.clone(), self.plan.build);
                l.name = self.plan.name.clone();
                l.deals_clubs();
                self.l = Some(l);
                self.starts();
                self.save();
                return Event::Nothing;
            }
            Do::Speed(k) => self.hire.speed = k,
            Do::Chan(c) => return self.tunes(c),
            Do::Load(k) => {
                self.slot = k as usize;
                self.l = League::load(k as usize);
                if self.l.is_some() {
                    self.starts();
                }
                return Event::Nothing;
            }
            Do::Erase(k) => {
                if self.asked(d) {
                    League::erase(k as usize);
                    self.opens();
                }
            }
            Do::Shape | Do::Who(_) | Do::Part(..) | Do::Slot(_) | Do::Limb(_) | Do::Reset | Do::Next(_) => {
                return match self.at {
                    Page::Kit(c) => self.wears(c, d),
                    Page::About(_) => self.brands(d),
                    Page::Stadium(_) => self.lays(d),
                    Page::Channel(_) => { if let Do::Slot(k) = d { self.wardrobe.slot = k.min(1) } Event::Nothing }
                    Page::Coach(..) => self.recast(d),
                    _ => self.shapes(d),
                };
            }
            _ => return self.league(d),
        }
        Event::Nothing
    }

    fn starts(&mut self) {
        self.scroll.clear();
        self.before.clear();
        self.air = Default::default();
        self.night.forgets();
        self.touched();
        self.show(HOME);
    }

    /// What changes the league.
    fn league(&mut self, d: Do) -> Event {
        let Some(mut l) = self.l.take() else { return Event::Nothing };
        let e = self.changes(&mut l, d);
        self.l = Some(l);
        self.touched();
        e
    }

    fn changes(&mut self, l: &mut League, d: Do) -> Event {
        let you = l.you;
        match d {
            // (Its days go by on their own.)
            Do::Day | Do::Week | Do::ToGame | Do::Rounds if l.is_live() => self.say("THIS LEAGUE RUNS ON A LIVE CLOCK"),
            Do::Sim(_) if l.is_live() => self.say("THIS LEAGUE RUNS ON A LIVE CLOCK"),
            Do::Hold => {
                l.live.paused = !l.live.paused;
                l.live.seen = margins::league::live::clock();
                self.say(if l.live.paused { "LEAGUE PAUSED" } else { "LEAGUE RESUMED" });
                self.save_of(l);
                return Event::Nothing;
            }
            Do::Watch(id) | Do::Play(id) if l.is_live() && l.on_air(id).is_some() => {
                self.runs = false;
                let plays = you.filter(|_| l.rule.hands != closet::NEVER).and_then(|c| l.game(id).filter(|g| g.has(c)).map(|g| g.side(c) as u32));
                let from = l.tunes_in(id);
                self.show(Page::Game(id));
                return Event::Match { game: id, plays, from };
            }
            Do::Watch(id) | Do::Play(id) if l.is_live() && self.at == Page::Before(id) => {
                if let Some(t) = l.begins_in(id) {
                    self.say(format!("KICKOFF IN {}", live::until(t)));
                }
                return Event::Nothing;
            }
            Do::Day => self.days(l, 1),
            Do::Rounds => self.rounds(l),
            Do::Week => {
                let n = 7 - l.day;
                self.days(l, n);
            }
            Do::ToGame => {
                for _ in 0..40 {
                    let there = l.today().iter().any(|id| you.is_none_or(|c| l.game(*id).is_some_and(|g| g.has(c))));
                    if there {
                        break;
                    }
                    self.days(l, 1);
                    // (No games any longer: it stops where there is something to decide.)
                    if l.week > FINAL && l.day == 0 {
                        break;
                    }
                }
            }
            // (The two teams first, and what they wear and by which rules; from there it kicks off.)
            Do::Watch(id) | Do::Play(id) if self.at != Page::Before(id) && l.game(id).is_some_and(|g| g.played.is_none()) => {
                // (Whoever watches their own club can still step in, unless they never want to.)
                l.rule.hands = match (d, l.rule.hands) { (Do::Play(_), _) => closet::PLAYS, (_, closet::PLAYS) => closet::ANYTIME, (_, h) => h };
                self.sub.insert(Page::Before(0), 0);
                self.go(Page::Before(id));
                return Event::Nothing;
            }
            Do::Watch(id) | Do::Play(id) => {
                let Some((week, day)) = l.game(id).filter(|g| g.played.is_none()).map(|g| (g.week, g.day)) else { return Event::Nothing };
                while (l.week, l.day) < (week, day) {
                    self.days(l, 1);
                }
                l.lines_up(id);
                self.runs = false;
                let plays = you.filter(|_| l.rule.hands != closet::NEVER).and_then(|c| l.game(id).filter(|g| g.has(c)).map(|g| g.side(c) as u32));
                // (Back from it leads past the page before it.)
                if self.at == Page::Before(id) { self.show(Page::Game(id)) } else { self.go(Page::Game(id)) }
                return Event::Match { game: id, plays, from: None };
            }
            Do::Sim(id) => {
                let Some((week, day)) = l.game(id).filter(|g| g.played.is_none()).map(|g| (g.week, g.day)) else { return Event::Nothing };
                while (l.week, l.day) < (week, day) {
                    self.days(l, 1);
                }
                l.simulate(id, None);
                self.runs = false;
                self.look = Some(id);
                self.quick = l.game(id).and_then(home::Quick::new);
                return Event::Nothing;
            }
            Do::Take(c) => {
                l.you = Some(c);
                self.say(format!("YOU NOW CONTROL THE {}", margins::stage::CLUBS[c as usize].name));
                self.save_of(l);
                return Event::Nothing;
            }
            Do::Leave => {
                if self.asked(d) {
                    l.you = None;
                    l.bids.clear();
                    l.offers.clear();
                    self.say("THE COMPUTER NOW RUNS EVERY TEAM");
                    self.save_of(l);
                }
            }
            Do::Captain(u) => {
                l.captain(u);
                self.say(format!("{} IS NOW A CAPTAIN", l.p(u).name()));
            }
            Do::Block(u) => {
                let b = !l.p(u).block;
                l.p_mut(u).block = b;
                self.say(if b { "ADDED TO THE TRADE BLOCK" } else { "REMOVED FROM THE TRADE BLOCK" });
            }
            Do::Release(u) => {
                if l.week <= FINAL && !l.trains(u) && l.p(u).club.is_some_and(|c| l.club(c).men.len() <= margins::league::DRESSED) {
                    self.say(format!("YOU NEED AT LEAST {} PLAYERS. SIGN SOMEBODY FIRST.", margins::league::DRESSED));
                } else if self.asked(d) {
                    l.release(u, "RELEASED BY THE TEAM.");
                    self.say("RELEASED");
                }
            }
            Do::Sign(u) => {
                let Some(c) = you else { return Event::Nothing };
                let pay = l.asks(u, c);
                if l.week == FREE {
                    // (It is an offer: they answer when the day is over.)
                    if let Some(k) = l.bids.iter().position(|b| b.0 == u) {
                        l.bids.remove(k);
                        self.say("OFFER WITHDRAWN");
                    } else {
                        l.bids.push((u, Deal { pay: (pay * 11.0).round() / 10.0, years: l.term(if l.p(u).age < 29 { 3 } else { 1 }) }));
                        self.say("OFFER SENT. THEY ANSWER AT THE END OF THE DAY.");
                    }
                } else if l.sign(u, c, Deal { pay, years: 1 }) {
                    l.set_sheet(c);
                    self.say("SIGNED");
                } else {
                    self.say(if l.space(c) < pay { "NOT ENOUGH SALARY CAP SPACE" } else { "THE ROSTER IS FULL" });
                }
            }
            Do::Longer(u, years) => {
                let Some(c) = you else { return Event::Nothing };
                let pay = l.asks(u, c);
                if pay - l.p(u).deal.pay > l.space(c) + 0.05 {
                    self.say("NOT ENOUGH SALARY CAP SPACE");
                } else {
                    l.p_mut(u).deal = Deal { pay, years: years as u32 };
                    let (y, w) = (l.year, l.week);
                    l.p_mut(u).note(y, w, format!("NEW DEAL: {years} YEARS, {pay:.1}M A YEAR"));
                    self.say(format!("{years} MORE YEARS AT {pay:.1}M"));
                }
            }
            Do::Shop(u) => {
                self.swaps = if you.is_none() { Vec::new() } else { shops(l, u) };
                self.shopped = u;
                if self.swaps.is_empty() {
                    self.say(if l.week > l.rules.deadline && l.week <= FINAL { "TRADES ARE CLOSED UNTIL THE SEASON IS OVER" } else { "NO TEAM HAS A TRADE TO OFFER" });
                }
            }
            Do::Deal(k) => {
                let (Some(c), Some(s)) = (you, self.swaps.get(k as usize).cloned()) else { return Event::Nothing };
                l.trade(c, s.with, &s.gives, &s.gets, &[], &s.picks);
                self.swaps.clear();
                self.say("TRADE COMPLETED");
                return Event::Nothing;
            }
            Do::Barter(b) => return self.barters(l, b),
            Do::Offer(k, yes) => {
                let (Some(c), true) = (you, (k as usize) < l.offers.len()) else { return Event::Nothing };
                let o = l.offers.remove(k as usize);
                let there = o.wants.iter().all(|u| l.p(*u).club == Some(c)) && o.gives.iter().all(|u| l.p(*u).club == Some(o.from)) && o.picks.iter().all(|p| l.picks_of(o.from).contains(p)) && l.trades_on();
                if yes && there {
                    l.trade(c, o.from, &o.wants, &o.gives, &[], &o.picks);
                    self.say("TRADE COMPLETED");
                } else {
                    self.say(if yes { "THIS TRADE IS NO LONGER POSSIBLE" } else { "TRADE REJECTED" });
                }
            }
            Do::Place(k) => {
                let Some(c) = you else { return Event::Nothing };
                match self.placing.take() {
                    Some(a) if a != k => {
                        // (Beyond the sheet come those who aren't dressed.)
                        let men = chart(l, c);
                        let (a, b) = (a.min(k), a.max(k));
                        if let Some(u) = men.get(b as usize) {
                            l.swap(c, a as usize, *u);
                        }
                    }
                    Some(_) => {}
                    None => self.placing = Some(k),
                }
            }
            Do::Chart => {
                if let Some(c) = you {
                    l.clubs[c as usize].own = false;
                    l.set_sheet(c);
                    self.say("THE COACHES NOW SET THE DEPTH CHART");
                }
            }
            Do::Call(u) => {
                if l.p(u).club.is_some_and(|c| l.club(c).called.contains(&u)) {
                    l.sends_back(u);
                    self.say("SENT BACK TO THE PRACTICE SQUAD");
                } else if l.call(u) {
                    self.say(format!("{} IS CALLED UP FOR THE NEXT GAME", l.p(u).name()));
                } else {
                    self.say(format!("YOU CAN ONLY CALL UP {} PLAYERS PER GAME", margins::league::CALLS));
                }
            }
            Do::Promote(u) => {
                let done = l.promotes(u);
                self.say(if done { format!("{} WAS ADDED TO THE ROSTER", l.p(u).name()) } else { "NO ROSTER SPOT OR NOT ENOUGH SALARY CAP SPACE".into() });
            }
            Do::Trains(u) => {
                let done = you.is_some_and(|c| (l.p(u).club != Some(c) || l.club(c).men.len() > margins::league::DRESSED) && l.practices(u, c));
                self.say(if done { format!("{} JOINED THE PRACTICE SQUAD", l.p(u).name()) } else if you.is_some_and(|c| l.club(c).practice.len() < l.rules.practice as usize) { "NOT ENOUGH CAP SPACE OR TOO FEW PLAYERS LEFT".into() } else { format!("THE PRACTICE SQUAD IS FULL: {}", l.rules.practice) });
            }
            Do::Fire(k) => {
                if self.asked(d) && let Some(c) = you {
                    let mut rng = l.dice("fires", k as u64);
                    l.fires(c, k as usize, "THE TEAM WANTED A CHANGE", &mut rng);
                }
            }
            Do::Focus(k, t) => {
                if let Some(c) = you && (2..5).contains(&k) {
                    let (gm, rest) = l.clubs[c as usize].staff.split_at_mut(1);
                    let coach = &mut rest[k as usize - 1];
                    // (Nobody likes to be told how to do their job; to be told to do less of it is no trouble.)
                    if coach.puts_first(t as u8) {
                        coach.overrule(&gm[0], 0.0);
                    }
                }
            }
            Do::Project(u) => {
                let pos = l.p(u).pos;
                if let Some(c) = you.filter(|c| l.p(u).club == Some(*c)) {
                    let (gm, rest) = l.clubs[c as usize].staff.split_at_mut(1);
                    let coach = &mut rest[1 + pos.unit()];
                    if let Some(i) = coach.projects.iter().position(|q| q.uid == u) {
                        coach.projects.remove(i);
                    } else {
                        coach.projects.insert(0, margins::league::staff::Project { uid: u, weeks: 0 });
                        coach.projects.truncate(coach.at_once.max(1) as usize);
                    }
                    coach.overrule(&gm[0], 0.3);
                }
            }
            Do::Dial(k, by) => {
                let d = &margins::league::shape::DIALS[k as usize % margins::league::shape::SET];
                if setup::can(d.when, Some(l)) {
                    (d.turn)(&mut l.rules, by as i32);
                    l.rules = l.rules.clone().sane();
                }
            }
            Do::See => {
                if !self.air.on && l.draft_goes_on() {
                    self.begins(l);
                }
                self.show(if self.air.on { Page::Night } else { CLASS });
                return Event::Nothing;
            }
            Do::After => {
                self.hurries(l);
                return Event::Nothing;
            }
            Do::ToHirings => {
                l.to_the_hirings();
                self.save_of(l);
                return Event::Nothing;
            }
            Do::HandOut => {
                self.hired();
                if l.step_is(Step::Hirings) {
                    l.founds();
                    self.save_of(l);
                }
                self.show(HOME);
                return Event::Nothing;
            }
            Do::Trait(k, by) => {
                if let (Page::Person(u), true) = (self.at, l.step_is(Step::Setup)) {
                    let t = &mut l.p_mut(u).top[k as usize % margins::traits::COUNT];
                    *t = (*t + 3.0 * by as f32).clamp(20.0, 99.0);
                }
            }
            Do::Mine => {
                self.hurries_to_yours(l);
                return Event::Nothing;
            }
            Do::All => {
                while l.draft_goes_on() {
                    l.draft_pick(None);
                }
                self.closes(l);
                if l.week != DRAFT && self.at != HOME {
                    self.show(HOME);
                }
                return Event::Nothing;
            }
            Do::Choose(u) => {
                if self.turn(l) {
                    // (The clock may have started just as somebody only wanted to look: so it takes two.)
                    if self.asked(d) {
                        self.air.on = true;
                        self.picks(l, Some(u));
                        if !matches!(self.at, CLASS | Page::Night) {
                            self.show(CLASS);
                        }
                        return Event::Nothing;
                    }
                    self.until = self.clock + 3.0;
                    return Event::Nothing;
                }
                self.go(Page::Person(u));
            }
            _ => {}
        }
        Event::Nothing
    }

    fn save_of(&mut self, l: &League) {
        self.l = Some(l.clone());
        self.save();
        self.l = None;
    }

    fn days(&mut self, l: &mut League, n: u32) {
        for _ in 0..n {
            let r = l.advance();
            if r.new_week {
                self.save_of(l);
            }
        }
    }

    /// Time goes by.
    pub fn step(&mut self, dt: f32) {
        self.yard.step(dt);
        self.clock += dt;
        self.since += dt;
        self.said.0 += dt;
        self.watch.step(dt);
        self.bay.step(dt);
        self.recapped(dt);
        self.shown_on(dt);
        self.ages_it(dt);
        if self.at != Page::Hirings {
            self.desk.step(dt);
        }
        self.wardrobe.step(dt);
        self.shelf.step(dt);
        self.mixing(dt);
        self.rivals.step(dt);
        if let Some(f) = self.asks.as_ref().and_then(|a| match a.try_recv() { Err(std::sync::mpsc::TryRecvError::Empty) => None, f => Some(f.ok().flatten()) }) {
            self.asks = None;
            if let Some(f) = f {
                self.imports(&f);
            }
        }
        if self.until > 0.0 && self.clock > self.until {
            (self.sure, self.until) = (None, 0.0);
        }
        if let Some(q) = &mut self.quick && q.step(dt) {
            // (It is over: how it went.)
            let id = q.game;
            self.quick = None;
            self.go(Page::Game(id));
        }
        if self.at == Page::Hirings {
            self.hires(dt);
        }
        self.airs(dt);
        // (No day goes by while the draft is on.)
        if self.runs && self.l.as_ref().is_some_and(|l| !l.is_live()) && !self.air.on {
            self.left += dt * PACES[self.pace as usize % 4].1;
            // (No more than a few in a picture.)
            let n = (self.left as u32).min(4);
            self.left = (self.left - n as f32).min(1.0);
            for _ in 0..n {
                let Some(l) = &self.l else { break };
                // (It stops for whoever runs a club when their game is on, or their pick.)
                if l.you.is_some_and(|c| l.today().iter().any(|id| l.game(*id).is_some_and(|g| g.has(c)))) || l.you.is_some() && l.week >= FREE && l.day == 0 {
                    self.runs = false;
                    self.say("YOU NEED TO MAKE A DECISION");
                    break;
                }
                self.league(Do::Day);
            }
        }
        if let Some(l) = self.l.take() {
            self.knows(&l);
            self.l = Some(l);
        }
    }

    /// Works out what the pages show, if the league isn't what it was.
    fn knows(&mut self, l: &League) {
        if self.known.stamp == self.changed {
            return;
        }
        margins::brand::wears(l);
        let k = &mut self.known;
        k.stamp = self.changed;
        k.table = l.table();
        k.seeds = l.seeds();
        k.fates = (0..l.clubs.len() as u8).map(|c| l.fate(c)).collect();
        if l.founding.is_some() {
            // (Nobody writes about clubs with nobody in them.)
            *k = Known { stamp: k.stamp, table: std::mem::take(&mut k.table), seeds: std::mem::take(&mut k.seeds), fates: std::mem::take(&mut k.fates), ranks: (0..l.clubs.len() as u8).map(|c| (c, 0.0)).collect(), ..Default::default() };
            return;
        }
        k.ranks = l.rankings();
        // The papers: of this week's games before they are played, of the last ones after.
        let fits = |g: &&margins::league::Game| g.week <= FINAL && (g.week == l.week || g.week == l.week_before() && g.played.is_some());
        let mut games: Vec<_> = l.games.iter().filter(fits).collect();
        games.sort_by_key(|g| std::cmp::Reverse((g.played.is_some(), g.week, g.day)));
        let each: Vec<Vec<Story>> = games.iter().map(|g| press::about(l, g, g.played.is_some())).collect();
        let (mut news, mut loud) = (Vec::new(), Vec::new());
        // (Taken in turns, so that no game has the page to itself.)
        for i in 0..each.iter().map(|e| e.len()).max().unwrap_or(0) {
            for (g, e) in each.iter().enumerate() {
                let n = e.len();
                if let Some(s) = e.get((i * 7 + g * 5) % n.max(1)).filter(|_| i < n) {
                    if s.tone == Tone::Viral { loud.push(s.clone()) } else { news.push(s.clone()) }
                }
            }
        }
        (k.news, k.loud) = (news, loud);
        k.said = games.iter().flat_map(|g| talk::heard(l, g)).collect();
    }

    /// The result of a game that was really played, or what there is of it if somebody left (`rest`: where it stood).
    pub fn over(&mut self, f: &Fixture, snaps: Vec<Snap>, worn: &[[[f32; margins::wear::ZONES]; margins::wear::MOST]; 2], rest: Option<sim::From>) {
        let Some(l) = &mut self.l else { return };
        match rest {
            _ if l.on_air(f.game).is_some() => l.tunes_out(f.game, snaps, worn, rest),
            Some(from) if !snaps.is_empty() => l.simulate(f.game, Some((from, snaps))),
            Some(_) => {}
            None => l.played(f.game, f.uids(), snaps, worn),
        }
        self.touched();
        self.save();
        self.show(Page::Game(f.game));
    }

    /// What takes one to another screen, and the word for the way there.
    pub fn leads(&self, d: Do) -> Option<&'static str> {
        match d {
            Do::Watch(id) | Do::Play(id) if self.l.as_ref().is_some_and(|l| l.is_live()) => if self.l.as_ref().is_some_and(|l| l.on_air(id).is_some()) { Some("JOINING LIVE GAME") } else if self.at != Page::Before(id) { Some("NEXT GAME") } else { None },
            Do::Watch(id) | Do::Play(id) if self.at != Page::Before(id) => Some("NEXT GAME"),
            Do::Watch(_) | Do::Play(_) => Some("KICK OFF"),
            Do::Load(_) => Some("FRANCHISE"),
            Do::Begin => Some(if self.plan.build { "SETUP" } else { "SEASON 1" }),
            Do::Open(Page::Hirings) => Some("THE HIRINGS"),
            Do::See => Some("THE DRAFT"),
            Do::Back if self.at == Page::Start => Some("MARGINS"),
            Do::Back if self.at == HOME && self.before.is_empty() => Some("FRANCHISE"),
            Do::Open(CLASS) => Some("THE DRAFT"),
            Do::Books(_) => Some("PLAYBOOKS"),
            _ => None,
        }
    }

    // ---- The picture ----
    pub fn draw(&mut self, size: (f32, f32), keys: bool) -> Out {
        let mut out = Vec::new();
        // (All of a page always fits, however narrow the window is.)
        let k = (size.1 / 1080.0).min(size.0 / 1900.0).max(0.1);
        self.wide = size.0 / size.1.max(1.0);
        if let Some(d) = self.under(self.mouse) {
            self.on = Some(d);
        }
        let mut places = Vec::new();
        self.scale = k;
        self.shelf.clears();
        self.faces.clear();
        self.air.box_ = None;
        self.more = 0;
        let l = self.l.take();
        let mut p = Pen { out: &mut out, k, w: size.0 / k, h: size.1 / k, places: &mut places, on: self.on, since: self.since };
        self.whole(&mut p, l.as_ref(), keys);
        // (What there is to choose from, all in one picture; and what lies over the page.)
        if self.bay.loads.is_some() || self.wardrobe.loads.is_some() || self.desk.loads.is_some() {
            self.shelf.clears();
        }
        if let Some(b) = self.shelf.all() {
            p.out.push(UiShape { picture: crate::shelf::SHELF_, ..UiShape::panel(b[0], b[1], b[2], b[3], 0.0, [255; 4]) });
        }
        self.mixes(&mut p);
        // (The pages of a club that has colours of its own for them, and all of them for whoever runs it. What is between two
        // clubs is neither's.)
        if let Some(two) = l.as_ref().filter(|_| !matches!(self.at, Page::Start | Page::Before(_))).and_then(|l| {
            let c = match self.at { Page::Team(c) | Page::About(c) | Page::Kit(c) | Page::Stadium(c) | Page::Coach(c, _) => Some(c), Page::Maker(c) if c < channels::MAKES => Some(c), Page::Person(u) => l.p(u).club, _ => l.you }?;
            l.club(c).brand.ui
        }) {
            kit::dyed(p.out, two);
        }
        self.l = l;
        self.places = places;
        // (What was chosen isn't there any longer.)
        if self.on.is_some_and(|d| !self.places.iter().any(|p| p.1 == d)) {
            self.on = None;
        }
        if let Some((way, from)) = self.seeks.take() {
            self.on = self.toward(way, [from[0], from[1] - way[1] * 8.0, from[2], from[3]]).or(self.on);
        }
        let stays = 2.0 - self.said.0;
        if stays > 0.0 && !self.said.1.is_empty() {
            let t = kit::Face::Bold.at(15.0 * k);
            let (w, h) = (kit::wide(t, &self.said.1) + 74.0 * k, 46.0 * k);
            let (x, y) = ((size.0 - w) * 0.5, size.1 - 122.0 * k);
            let from = out.len();
            kit::plate(&mut out, x, y, w, h, k, 1.0);
            kit::rect(&mut out, x, y, 6.0 * k, h, see(LIT, 1.0));
            kit::mid(&mut out, t, &self.said.1, x + 38.0 * k, y + h * 0.5, see(kit::BONE, 1.0));
            kit::comes(&mut out, from, [x, y, w, h], self.said.0, stays, k, LIT);
        }
        out
    }

    /// The mouse moves on: it may hold what is behind the page.
    pub fn drags(&mut self, m: Option<[f32; 2]>) {
        let Some(m) = m else { return };
        if self.pulled(m) || self.wheeled(m) || self.along(m) {
            return;
        }
        match self.at {
            Page::Person(_) => self.bay.dragged(m[0]),
            Page::Coach(..) => self.desk.dragged(m[0]),
            Page::Kit(_) => self.wardrobe.dragged(m[0]),
            Page::Stadium(_) => self.yard.dragged(m),
            _ => {}
        }
    }
    /// It takes hold of it there (None: lets go).
    pub fn holds(&mut self, m: Option<[f32; 2]>) {
        (self.bay.drags, self.wardrobe.drags, self.desk.drags, self.yard.drags) = (None, None, None, None);
        match (m, self.at) {
            (Some(m), Page::Person(_)) => self.bay.drags = Some(m[0]),
            (Some(m), Page::Coach(..)) => self.desk.drags = Some(m[0]),
            (Some(m), Page::Kit(_)) => self.wardrobe.drags = Some(m[0]),
            (Some(m), Page::Stadium(_)) => self.yard.drags = Some(m),
            _ => {}
        }
    }

    /// The play that lies behind the page on a field of its own, if that is what it is about.
    pub fn on_field(&mut self) -> Option<&mut crate::recap::Recap> {
        match self.at {
            Page::Again(..) => Some(&mut self.recap),
            Page::Show(..) => self.news.field(),
            _ => None,
        }
    }

    /// Has made what stands behind the page, and hands over what has come in (`all`: waits for it).
    pub fn stage(&mut self, r: &mut russet_render::Renderer, all: bool) {
        if let Some(b) = self.air.box_.filter(|_| self.air.on && self.at != Page::Night) {
            self.night.take(r, all, b[2] / b[3].max(1.0));
        }
        self.shelf.take(r, all);
        match self.at {
            Page::Person(_) => {
                if let Some((d, club)) = self.who() {
                    self.bay.shows(&d, club);
                }
                self.bay.take(r, all);
            }
            Page::Night => self.night.take(r, all, self.wide),
            Page::Hirings => self.desk.take(r, all, self.wide),
            Page::Again(..) => self.recap.take(r, all),
            Page::Show(..) => self.news.take(r, all, self.wide),
            Page::Coach(..) => {
                self.seats();
                self.desk.take(r, all, self.wide);
            }
            Page::Kit(c) => {
                if let Some(l) = &self.l {
                    self.wardrobe.shows(l, c);
                }
                self.wardrobe.take(r, all);
            }
            Page::Stadium(c) => {
                let k = self.sub() as usize;
                if let Some(l) = &self.l {
                    self.yard.shows(c, l.ground(c), &self.scenes);
                }
                self.yard.looks(k);
                self.yard.take(r, all);
            }
            Page::Before(id) => {
                if let Some(l) = &self.l {
                    self.rivals.shows(l, id);
                }
                self.rivals.take(r, all);
            }
            _ => {}
        }
    }

    /// The living portraits of the page that was drawn just now, for the renderer; those that aren't there yet are left out.
    pub fn portraits(&mut self, out: &mut Out, crew: &mut crate::pilot::Crew, size: (f32, f32), dt: f32) -> Vec<russet_render::Inset> {
        if self.moods.len() > 60 {
            self.moods.clear();
        }
        let mut insets = Vec::new();
        let there: Vec<u32> = self.faces.iter().map(|(at, d, slot)| {
            let id = crew.guest(d);
            let m = self.moods.entry(id.clone()).or_default();
            m.feel(crew, &id, *slot, dt);
            m.picture(crew, &id, [at[2], at[3]]).map_or(0, |i| {
                insets.push(i);
                insets.len() as u32
            })
        }).collect();
        out.retain_mut(|s| {
            let was = s.picture as usize;
            if was == wardrobe::PAIR_ as usize {
                s.picture = 0;
                if let Some(at) = self.wardrobe.box_ {
                    insets.push(self.wardrobe.picture([at[2], at[3]]));
                    s.picture = insets.len() as u32;
                }
                return s.picture != 0;
            }
            if was == crate::shelf::SHELF_ as usize {
                s.picture = 0;
                if let Some(i) = self.shelf.picture() {
                    insets.push(i);
                    s.picture = insets.len() as u32;
                }
                return s.picture != 0;
            }
            if let Some(k) = (before::BOTH_ as usize).checked_sub(was).filter(|k| *k < 2) {
                s.picture = 0;
                if let Some(i) = self.rivals.made[k].take() {
                    insets.push(i);
                    s.picture = insets.len() as u32;
                }
                return s.picture != 0;
            }
            if was == room::LIVE_ as usize {
                s.picture = 0;
                if let Some(i) = self.air.box_.and_then(|b| self.night.picture((b[2], b[3]))) {
                    insets.push(i);
                    s.picture = insets.len() as u32;
                }
                return s.picture != 0;
            }
            s.picture = there.get(was.wrapping_sub(1)).copied().unwrap_or(0);
            was == 0 || s.picture != 0
        });
        // What stands behind the page.
        let behind = match self.at {
            Page::Person(_) if self.bay.card() < 1.0 => self.bay.picture(size),
            Page::Night => self.night.picture(size),
            Page::Coach(..) if self.desk.card() < 1.0 => self.desk.picture(size),
            Page::Hirings => self.desk.picture(size),
            Page::Show(..) => self.news.picture(size),
            _ => None,
        };
        if let Some(i) = behind {
            crate::stand::behind(out, &mut insets, i);
        }
        insets
    }

    /// Whether this page has a live picture behind it.
    /// Whether nothing of the uniform's page is still on its way.
    pub fn loaded(&self) -> bool {
        self.wardrobe.loads.is_none()
    }
    fn staged(&self) -> bool {
        matches!(self.at, Page::Person(_) | Page::Kit(_) | Page::Stadium(_) | Page::Night | Page::Coach(..) | Page::Again(..) | Page::Show(..)) || self.at == Page::Hirings && self.desk.started()
    }
}

/// Everybody of a club in the order of the chart: whoever is dressed, those who aren't, and the practice squad.
pub(crate) fn chart(l: &League, c: u8) -> Vec<Uid> {
    let club = l.club(c);
    club.sheet.iter().copied().chain(club.men.iter().copied().filter(|u| !club.sheet.contains(u))).chain(club.practice.iter().copied()).collect()
}

/// What the other clubs would do for somebody: for one's own, what they would give; for one of theirs, what they want.
fn shops(l: &League, u: Uid) -> Vec<Swap> {
    let (Some(you), Some(at)) = (l.you, l.p(u).club) else { return Vec::new() };
    if l.week > l.rules.deadline && l.week <= FINAL || l.week == CAMP {
        return Vec::new();
    }
    let room = |gives: Uid, gets: Uid| !l.rules.money || l.payroll(you) - l.p(gives).deal.pay + l.p(gets).deal.pay <= l.rules.cap;
    let mut out: Vec<(f32, Swap)> = Vec::new();
    if at == you {
        for d in (0..l.clubs.len() as u8).filter(|d| *d != you) {
            let best = l.men(d).filter(|t| l.agrees(d, &[t.uid], &[u], &[], &[]) && room(u, t.uid)).map(|t| (l.worth(you, t.uid), t.uid)).max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((worth, t)) = best else { continue };
            let mut s = Swap { with: d, gives: vec![u], gets: vec![t], picks: Vec::new() };
            let mut worth = worth;
            // (And a pick on top, if they would still do it.)
            for p in l.picks.iter().filter(|p| p.owner == d && (p.year > l.year || l.week < DRAFT)).copied().collect::<Vec<_>>() {
                if s.picks.is_empty() && l.agrees(d, &[t], &[u], &[p], &[]) {
                    s.picks.push(p);
                    worth += 3.0 / p.round as f32;
                }
            }
            out.push((worth, s));
        }
    } else {
        for o in l.men(you).filter(|o| l.agrees(at, &[u], &[o.uid], &[], &[]) && room(o.uid, u)) {
            out.push((-l.worth(you, o.uid), Swap { with: at, gives: vec![o.uid], gets: vec![u], picks: Vec::new() }));
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().map(|x| x.1).take(6).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use russet_core::components::Rng;

    /// Somebody who presses whatever there is, on every page, for a few seasons: nothing breaks, nobody is lost, and
    /// everything on a page is on the screen.
    #[test]
    fn whatever_is_pressed_the_league_goes_on() {
        margins::plug_in();
        std::thread::scope(|s| {
            for seed in 0..4u64 {
                s.spawn(move || presses(seed, false));
            }
        });
    }

    /// The same from the page where a league is thought up: any rules there can be, everybody in one room, the jobs, and
    /// a first draft of every squad.
    #[test]
    fn whatever_is_set_a_league_comes_of_it() {
        margins::plug_in();
        std::thread::scope(|s| {
            for seed in 4..8u64 {
                s.spawn(move || presses(seed, true));
            }
        });
    }

    /// The first page: a game is chosen and worked out while one looks on, a day goes by only when asked twice, and
    /// whoever goes somewhere is among the moves.
    #[test]
    fn a_day_goes_by_on_the_first_page() {
        margins::plug_in();
        let mut o = Office::new();
        o.slot = usize::MAX;
        o.l = Some(League::found(77));
        o.show(HOME);
        let when = |o: &Office| o.l.as_ref().map(|l| (l.week, l.day)).unwrap();
        // To a day with more than one game.
        while o.l.as_ref().unwrap().today().len() < 2 {
            let was = when(&o);
            let _ = o.act(Do::Ask(false));
            assert_eq!(when(&o), was, "asked once");
            let _ = o.act(Do::Ask(false));
            assert_ne!(when(&o), was, "asked twice");
        }
        // (Whoever says nothing for a while has changed their mind.)
        let was = when(&o);
        let _ = o.act(Do::Ask(false));
        (0..40).for_each(|_| o.step(0.05));
        let _ = o.act(Do::Ask(false));
        assert_eq!(when(&o), was);
        let id = o.l.as_ref().unwrap().today()[1];
        let _ = o.act(Do::Look(id));
        o.draw((1920.0, 1080.0), true);
        assert!(o.places.iter().any(|p| p.1 == Do::Sim(id)) && o.places.iter().any(|p| p.1 == Do::Watch(id)), "the one that was chosen is on top");
        // Whoever only watches sees the two of them first, and can go back, sim it from there or kick off.
        let on = |o: &Office| o.at == Page::Before(id);
        assert!(matches!(o.act(Do::Watch(id)), Event::Nothing) && on(&o), "{:?}", o.at);
        for size in [(1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (2560.0, 1080.0)] {
            o.draw(size, true);
            inside(&o, size);
        }
        assert!([Do::Watch(id), Do::Sim(id), Do::Back].iter().all(|d| o.places.iter().any(|p| p.1 == *d)), "a way on, by and back");
        let _ = o.act(Do::Back);
        assert_eq!(o.at, HOME);
        let _ = o.act(Do::Watch(id));
        // What they wear and by which rules: whatever is chosen is what is played.
        for k in 1..4 {
            let _ = o.act(Do::Sub(k));
            for size in [(1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (2560.0, 1080.0)] {
                o.draw(size, true);
                inside(&o, size);
            }
            assert!(on(&o) && o.places.iter().any(|p| p.1 == Do::Watch(id)));
            assert_eq!(o.places.iter().filter(|p| matches!(p.1, Do::Wear(..))).count(), if k == 1 { 8 } else { 0 });
            // (Nobody runs either of them: nothing about a team of theirs.)
            assert!(!o.places.iter().any(|p| matches!(p.1, Do::Rule(3..=5, _))) && (k != 2 || [Do::Rule(0, 8), Do::Rule(6, 3)].iter().all(|d| o.places.iter().any(|p| p.1 == *d))));
            let _ = o.act(Do::Back);
            assert!(on(&o) && o.sub() == 0, "back to the two of them first");
        }
        let _ = o.act(Do::Wear(1, 2));
        let _ = o.act(Do::Rule(0, 8));
        let l = o.l.as_ref().unwrap();
        let (g, f) = (l.game(id).unwrap(), Fixture::new(l, id).unwrap());
        assert_eq!((l.worn(g)[1], f.long, margins::forge::Paint { bones: None, ..f.who[1][0].paint }, margins::forge::Paint { bones: None, ..f.who[0][0].paint }), (2, 480.0, l.wears(g.away, 2).paint, l.wears(g.home, l.worn(g)[0]).paint));
        assert!(matches!(o.act(Do::Watch(id)), Event::Match { game, plays: None, .. } if game == id) && o.at == Page::Game(id), "{:?}", o.at);
        // Whoever runs one of them has a say in who plays it, and may still step in when they only watch.
        let home = o.l.as_ref().unwrap().game(id).unwrap().home;
        let _ = o.act(Do::Back);
        o.l.as_mut().unwrap().you = Some(home);
        let _ = o.act(Do::Watch(id));
        let _ = o.act(Do::Sub(2));
        o.draw((1920.0, 1080.0), true);
        assert!(o.l.as_ref().unwrap().rule.hands == closet::ANYTIME && o.places.iter().any(|p| p.1 == Do::Rule(5, closet::COACHES)));
        let _ = o.act(Do::Rule(3, closet::NEVER));
        assert!(matches!(o.act(Do::Watch(id)), Event::Match { plays: None, .. }));
        let _ = o.act(Do::Back);
        assert!(matches!(o.act(Do::Play(id)), Event::Nothing) && on(&o) && o.l.as_ref().unwrap().rule.hands == closet::PLAYS);
        assert!(matches!(o.act(Do::Watch(id)), Event::Match { plays: Some(0), .. }));
        o.l.as_mut().unwrap().you = None;
        let _ = o.act(Do::Back);
        assert_eq!(o.at, HOME, "and back from it past that page");
        let _ = o.act(Do::Watch(id));
        let _ = o.act(Do::Sim(id));
        let mut t = 0.0;
        while o.quick.is_some() && t < 20.0 {
            o.step(1.0 / 60.0);
            o.draw((1920.0, 1080.0), true);
            t += 1.0 / 60.0;
        }
        assert!((5.0..10.0).contains(&t) && o.at == Page::Game(id), "{t:.1} s, then {:?}", o.at);
        // Half a season on, somebody has moved, and where they went is where they are.
        (0..4).for_each(|_| drop(o.act(Do::Week)));
        let l = o.l.as_ref().unwrap();
        let mut seen = std::collections::HashSet::new();
        assert!(!l.moves.is_empty());
        for m in l.moves.iter().rev().filter(|m| seen.insert(m.uid)) {
            assert_eq!(l.p(m.uid).club, m.to, "{}", l.p(m.uid).name());
        }
    }

    fn inside(o: &Office, size: (f32, f32)) {
        for (r, d) in &o.places {
            assert!(r.iter().all(|v| v.is_finite()) && r[0] > -1.0 && r[1] > -1.0 && r[0] + r[2] < size.0 + 2.0 && r[1] + r[3] < size.1 + 2.0, "{d:?} at {r:?} on {:?} of {size:?}", o.at);
        }
    }

    /// In a league with a clock of its own: nothing waits for a button, a game that is on can be looked at play by play and
    /// gone into, and one that isn't says when it begins.
    #[test]
    fn a_live_league_shows_what_is_on() {
        use margins::league::{live, shape};
        let mut o = Office::new();
        let mut l = League::with(77, shape::Rules { live: 60, ..shape::shaped(0) }, false);
        let (mut now, long) = (live::clock() - 3_600_000, std::time::Duration::from_secs(1000));
        l.goes_on(now, long);
        while l.live.air.len() < 2 || l.live.air.iter().any(|a| a.done() < 30) {
            now += 4000;
            l.goes_on(now, long);
            assert!(now < live::clock() + 400_000_000, "never two at once");
        }
        l.live.paused = true;
        // (Whatever is large in one of them can be shown in another: it is found among what has been told.)
        for a in &l.live.air {
            for s in a.told().iter().filter(|s| s.weight() >= 2 && crate::recap::seen(s)) {
                let ask = crate::recap::Ask::about(&l, a.game, s).expect("nothing to play again");
                assert!((ask.want.quarter, ask.want.end, ask.want.ball, ask.want.yards) == (s.quarter, s.end, s.ball, s.yards) && !ask.says.is_empty());
            }
        }
        let (id, other) = (l.live.air[0].game, l.live.air[1].game);
        let next = l.games.iter().find(|g| g.week == l.week && g.played.is_none() && l.on_air(g.id).is_none()).map(|g| g.id);
        o.l = Some(l);
        o.slot = SLOTS;
        for at in [HOME, Page::Tab(1), Page::Tab(2), Page::Tab(3), Page::Game(id), Page::Night] {
            o.go(at);
            for size in [(1280.0, 720.0), (2560.0, 1080.0), (1024.0, 768.0)] {
                o.step(0.4);
                let out = o.draw(size, true);
                assert!(out.len() > 30, "{at:?}");
            }
        }
        o.act(Do::Day);
        assert!(o.quick.is_none());
        o.act(Do::Sim(id));
        assert!(o.l.as_ref().unwrap().on_air(id).is_some());
        assert_eq!(o.also(id).iter().map(|x| x.0).collect::<Vec<_>>(), o.l.as_ref().unwrap().live.air.iter().map(|a| a.game).filter(|g| *g != id).collect::<Vec<_>>());
        // (Not before it has begun.)
        if let Some(n) = next {
            o.act(Do::Watch(n));
            assert!(matches!(o.act(Do::Watch(n)), Event::Nothing));
        }
        let Some(Event::Match { game, plays: None, from: Some((f, snaps)) }) = o.switches(other) else { panic!("nobody gets in") };
        assert!(game == other && snaps.len() >= 30 && f.quarter >= 1);
        assert!(o.l.as_ref().unwrap().on_air(other).unwrap().held);
    }

    /// A trade is put together from both lists, they say what else they want, and then everybody and every pick is where
    /// it was said, once.
    #[test]
    fn a_trade_is_put_together() {
        use trades::{Barter, Thing};
        margins::plug_in();
        let mut o = Office::new();
        o.slot = SLOTS;
        let mut l = League::found(11);
        l.you = Some(2);
        let (own, star, pick) = (*l.club(2).men.last().unwrap(), l.club(5).sheet[1], l.picks_of(5)[2]);
        o.l = Some(l);
        let at = |o: &Office, u: Uid| o.l.as_ref().unwrap().p(u).club;
        for size in [(1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (2560.0, 1080.0)] {
            o.go(TRADES);
            for k in 0..5 {
                let _ = o.act(Do::Sub(k));
                o.step(0.4);
                o.draw(size, true);
                assert!(k == 1 || !o.places.is_empty());
            }
            let _ = o.act(Do::Sub(0));
        }
        let b = |o: &mut Office, b: Barter| { let _ = o.act(Do::Barter(b)); o.step(0.1); o.draw((1920.0, 1080.0), true); };
        b(&mut o, Barter::About(star));
        assert!(o.places.iter().any(|p| p.1 == Do::Barter(Barter::Out(1, Thing::Man(star)))));
        b(&mut o, Barter::Put(1, Thing::Pick(pick)));
        b(&mut o, Barter::Put(0, Thing::Man(own)));
        b(&mut o, Barter::Proposes);
        assert!(at(&o, own) == Some(2) && at(&o, star) == Some(5), "the last on the chart for a star and a pick: {}", o.said.1);
        b(&mut o, Barter::Evens);
        assert!(o.said.1.contains("ALSO WANT"), "{}", o.said.1);
        b(&mut o, Barter::Proposes);
        assert!(o.said.1.contains("ACCEPT"), "{}", o.said.1);
        let l = o.l.as_ref().unwrap();
        assert!(l.p(star).club == Some(2) && l.p(own).club == Some(5) && l.picks_of(2).iter().any(|p| (p.year, p.round, p.from) == (pick.year, pick.round, 5)));
        let n = |u: Uid| l.clubs.iter().filter(|c| c.men.contains(&u)).count();
        assert!(l.people.iter().filter(|p| p.club.is_some()).all(|p| n(p.uid) <= 1) && n(star) == 1 && n(own) == 1);
    }

    /// Every channel can be looked at and changed, its logo drawn, and its show watched; its scoreboard fits on any window.
    #[test]
    fn channels_are_ones_own() {
        use channels::{AIR, Chan, MAKES};
        margins::plug_in();
        let mut o = Office::new();
        o.slot = SLOTS;
        let mut l = League::found(11);
        (0..3).for_each(|_| drop(l.advance_week()));
        o.l = Some(l);
        let most = margins::league::channels::MOST;
        o.to_channels();
        let n = |o: &Office| o.l.as_ref().unwrap().channels.len();
        while n(&o) < most {
            o.to_channels();
            o.step(0.4);
            o.draw((1920.0, 1080.0), true);
            assert!(o.places.iter().any(|p| p.1 == Do::Chan(Chan::New)));
            let _ = o.act(Do::Chan(Chan::New));
            assert_eq!(o.at, Page::Channel(n(&o) as u8 - 1));
        }
        let _ = o.act(Do::Chan(Chan::New));
        assert_eq!(n(&o), most);
        for size in [(1920.0, 1080.0), (1280.0, 720.0), (1024.0, 768.0), (2560.0, 1080.0)] {
            o.to_channels();
            o.step(0.4);
            o.draw(size, true);
            assert_eq!(o.places.iter().filter(|p| matches!(p.1, Do::Open(Page::Channel(_)))).count(), most);
            for k in 0..most as u8 {
                o.go(Page::Channel(k));
                for sub in 0..5 {
                    let _ = o.act(Do::Sub(sub));
                    o.step(0.4);
                    o.draw(size, true);
                    assert!(!o.places.is_empty());
                }
                // (Every way its scoreboard can be.)
                let _ = o.act(Do::Sub(1));
                for i in 0..margins::league::channels::PARTS as u8 {
                    let _ = o.act(Do::Chan(Chan::Turn(i, 1)));
                    o.draw(size, true);
                    for place in 0..3 {
                        let c = &o.l.as_ref().unwrap().channels[k as usize];
                        let b = margins::league::channels::Board { place, on: 0x1ff, ..c.board };
                        let s = crate::scoreboard::Stand {
                            clubs: [4, 9], score: [38, 27], outs: [2, 2], most: 2, has: 1, records: ["12-5".into(), "3-14".into()], quarter: "QTR 4".into(), clock: "12:59".into(), late: true, snap: Some((31.0, false)), down: "4TH & GOAL".into(),
                            line: 0.4, first: Some(0.5), ball: Some(0.45), word: Some(("TIME OUT SMH".into(), crate::kit::BONE)), call: Some(("FOUR VERTICALS".into(), "SHOTGUN TRIPS".into())), since: Default::default(),
                        };
                        let z = crate::ui::scale(size);
                        let [x, y, w, h, extra] = crate::scoreboard::draw(&mut Vec::new(), &b, Some(c), &s, size, z);
                        assert!(x >= 0.0 && y >= 0.0 && x + w <= size.0 && y + h <= size.1 && extra > 0.0 && h < 0.34 * size.1, "{b:?} on {size:?}: {:?}", [x, y, w, h]);
                    }
                }
            }
        }
        let c = |o: &Office| o.l.as_ref().unwrap().channels[1].clone();
        o.go(Page::Channel(1));
        let was = c(&o);
        for (k, t) in [(0u8, "NINE LIVES"), (1, "9LV"), (2, "Meow."), (3, "CAT NAP"), (4, "Mo Katz"), (5, "Kit {Katz}")] {
            o.named(AIR + k, t.into());
        }
        let now = c(&o);
        assert!(now.name == "NINE LIVES" && now.short == "9LV" && now.motto == "Meow." && now.show == "CAT NAP" && now.anchors[0].name == "Mo Katz" && now.anchors[1].name == "Kit Katz");
        assert!(now.stamp() != was.stamp(), "its letters on the logo are still the old ones");
        for d in [Chan::On(5), Chan::Dial(2, 1), Chan::Loves(1), Chan::Face(0), Chan::Voice(1, 2), Chan::Often(-1), Chan::Studio(1)] {
            let before = c(&o);
            let _ = o.act(Do::Chan(d));
            assert!(c(&o) != before, "{d:?} changed nothing");
        }
        // Its logo in the logo maker.
        let before = c(&o);
        o.go(Page::Maker(MAKES + 1));
        o.step(0.4);
        o.draw((1920.0, 1080.0), true);
        assert!(o.maker.mark.pieces.len() == before.mark.pieces.len());
        let _ = o.act(Do::Make(maker::Make::Shape(44)));
        let _ = o.act(Do::Make(maker::Make::Done));
        assert!(o.at == Page::Channel(1) && c(&o).mark.pieces.len() == before.mark.pieces.len() + 1, "{:?}", o.at);
        let _ = o.act(Do::Make(maker::Make::Done));
        // Its show: it begins, and one can leave it.
        o.l.as_mut().unwrap().channels[1].often = 3;
        let week = o.l.as_ref().unwrap().shows_of(1)[0];
        o.go(Page::Show(1, week as u8));
        o.step(0.1);
        o.draw((1920.0, 1080.0), true);
        assert!(o.news.on() && o.places.iter().any(|p| p.1 == Do::Back));
        let _ = o.act(Do::Back);
        o.step(0.1);
        assert!(!o.news.on() && o.at == Page::Channel(1));
        // And it can go, but for the last one.
        for _ in 0..most + 2 {
            o.go(Page::Channel(0));
            (0..2).for_each(|_| drop(o.act(Do::Chan(Chan::Drop))));
            o.step(0.1);
            o.draw((1920.0, 1080.0), true);
        }
        assert_eq!(n(&o), 1);
    }

    /// On a day without games none is chosen, and nobody gets to another day's game without being told what they skip.
    #[test]
    fn no_day_is_skipped_by_mistake() {
        margins::plug_in();
        let mut o = Office::new();
        o.slot = SLOTS;
        let mut l = League::found(7);
        l.you = Some(1);
        while l.games.iter().any(|g| g.week == l.week && g.day == l.day) {
            l.advance();
        }
        assert!(l.week <= FINAL);
        let (when, next) = ((l.week, l.day), l.next_of(1).unwrap().id);
        o.l = Some(l);
        o.go(HOME);
        let sees = |o: &mut Office, d: Do| { o.step(0.5); o.draw((1920.0, 1080.0), true); o.places.iter().any(|p| p.1 == d) };
        let at = |o: &Office| o.l.as_ref().map(|l| (l.week, l.day)).unwrap();
        o.draw((1920.0, 1080.0), true);
        assert!(!o.places.iter().any(|p| matches!(p.1, Do::Play(_) | Do::Watch(_) | Do::Sim(_) | Do::Look(_))), "a game nobody chose");
        for d in [Do::Play(next), Do::Watch(next), Do::Sim(next)] {
            assert!(matches!(o.act(d), Event::Nothing) && at(&o) == when && o.at == HOME, "{d:?}");
            assert!(sees(&mut o, d) && sees(&mut o, Do::NotYet), "{d:?}: nobody was asked");
            let _ = o.act(Do::NotYet);
            assert!(at(&o) == when && !sees(&mut o, Do::NotYet));
        }
        // A day on at a time, and there the game is.
        while !o.l.as_ref().unwrap().today().contains(&next) {
            let was = at(&o);
            let _ = o.act(Do::Ask(false));
            let _ = o.act(Do::Ask(false));
            assert!(at(&o) == if was.1 == 6 { (was.0 + 1, 0) } else { (was.0, was.1 + 1) });
        }
        assert!(sees(&mut o, Do::Play(next)));
    }

    /// Everything about who somebody is can be written anew, and left empty; which hand they throw with stays.
    #[test]
    fn somebody_is_somebody_else() {
        use who::WHO;
        margins::plug_in();
        let mut o = Office::new();
        o.slot = usize::MAX;
        o.l = Some(League::found(5));
        // (Somebody left-handed: the easiest to lose.)
        let u = o.l.as_ref().unwrap().people.iter().find(|p| p.lefty() && p.club.is_some()).unwrap().uid;
        let size = (1280.0, 720.0);
        let see = |o: &mut Office| { o.step(0.05); o.draw(size, true).len() };
        let _ = o.act(Do::Open(Page::Person(u)));
        let _ = o.act(Do::Shape);
        see(&mut o);
        inside(&o, size);
        for k in 0..11 {
            assert!(o.places.iter().any(|p| p.1 == Do::Named(WHO + k)), "{k}");
        }
        let gone = "\u{8}".repeat(30);
        let mut write = |k: u8, t: &str| { let _ = o.act(Do::Named(WHO + k)); o.typed(&format!("{gone}{t}\r")); };
        for (k, t) in [(0, "anna"), (1, "hart"), (2, "marie"), (3, "june"), (4, "Dr."), (5, "jr."), (6, "3/14"), (7, ""), (8, ""), (9, "ze/zir")] {
            write(k, t);
        }
        // (A first name can't be nothing, and there is no thirtieth of February.)
        write(0, "");
        write(6, "2/30");
        let q = o.l.as_ref().unwrap().p(u).clone();
        assert_eq!((q.full(), q.name(), q.brief()), ("Dr. Anna-Marie June Hart Jr.".into(), "ANNA-MARIE HART JR.".into(), "A. HART".into()));
        // (Without a last name they go by the first one.)
        let gone = "\u{8}".repeat(30);
        for (t, full, name, brief) in [("", "Dr. Anna-Marie June Jr.", "ANNA-MARIE JR.", "ANNA"), ("hart", "Dr. Anna-Marie June Hart Jr.", "ANNA-MARIE HART JR.", "A. HART")] {
            let _ = o.act(Do::Named(WHO + 1));
            o.typed(&format!("{gone}{t}\r"));
            let q = o.l.as_ref().unwrap().p(u);
            assert_eq!((q.full(), q.name(), q.brief()), (full.into(), name.into(), brief.into()));
        }
        assert_eq!((q.born_on(), q.town.as_str(), q.school.as_str(), q.lefty()), ([3, 14], "", "", true));
        assert!(q.bio().starts_with("Nobody knows much about where Anna is from."));
        let _ = o.act(Do::Part(who::HOW, 0));
        assert_eq!(o.l.as_ref().unwrap().p(u).own.says, "She/her");
        for k in 0..7 {
            let _ = o.act(Do::Back);
            let _ = o.act(Do::Open(Page::Person(u)));
            let _ = o.act(Do::Sub(k));
            assert!(see(&mut o) > 60);
        }
    }

    /// What is known of a club can be seen, and what is changed about it is seen everywhere, until it is as it was.
    #[test]
    fn a_club_is_called_something_else() {
        margins::plug_in();
        let mut o = Office::new();
        o.slot = usize::MAX;
        let mut l = League::found(5);
        (0..30).for_each(|_| drop(l.advance_week()));
        o.l = Some(l);
        let size = (1600.0, 900.0);
        let see = |o: &mut Office| { o.step(0.05); o.draw(size, true).len() };
        let _ = o.act(Do::Open(Page::Team(5)));
        see(&mut o);
        assert!(o.places.iter().any(|p| p.1 == Do::Open(Page::About(5))));
        let _ = o.act(Do::Open(Page::About(5)));
        for k in 0..6 {
            let _ = o.act(Do::Sub(k));
            assert!(see(&mut o) > 60);
            inside(&o, size);
        }
        let _ = o.act(Do::Sub(1));
        see(&mut o);
        let _ = o.act(Do::Named(about::WRITES + 2));
        o.typed("\u{8}\u{8}\u{8}\u{8}zq9\r");
        let _ = o.act(Do::Named(about::WRITES + 5));
        o.typed(" And then, at last: \"nothing\".");
        // (Going on to something else ends it, too.)
        let _ = o.act(Do::Logo(0));
        let _ = o.act(Do::Shield(1, 1));
        see(&mut o);
        let club = |o: &Office| o.l.as_ref().unwrap().club(5).clone();
        assert_eq!(club(&o).brand.short, "ZQ9");
        // (Other leagues are looked at meanwhile, by the tests beside this one: what counts is what this one makes of it.)
        let shows = |o: &Office, short: &str| (0..2000).any(|_| { margins::brand::wears(o.l.as_ref().unwrap()); margins::stage::CLUBS[5].short == short });
        assert!(shows(&o, "ZQ9"));
        assert!(club(&o).about.lore.ends_with("And then, at last: \"nothing\".") && matches!(club(&o).brand.sign, margins::brand::Sign::Crest(_)));
        let _ = o.act(Do::Restore);
        let _ = o.act(Do::Restore);
        assert!(club(&o).brand == Default::default() && club(&o).about == Default::default() && shows(&o, "WHF"));
    }

    /// A club's stadium: everything on the page of it can be pressed in any order, and the club has what was chosen last.
    #[test]
    fn a_stadium_is_changed() {
        use grounds::Lay;
        use margins::ground::{Ground, Mid, Says};
        margins::plug_in();
        let mut o = Office::new();
        o.slot = usize::MAX;
        o.l = Some(League::found(5));
        let see = |o: &mut Office, size: (f32, f32)| { o.step(0.05); assert!(o.draw(size, true).len() > 20); inside(o, size) };
        let has = |o: &Office| o.l.as_ref().unwrap().ground(5);
        let first = has(&o);
        let _ = o.act(Do::Open(Page::Team(5)));
        see(&mut o, (1600.0, 900.0));
        assert!(o.places.iter().any(|p| p.1 == Do::Open(Page::Stadium(5))));
        let _ = o.act(Do::Open(Page::Stadium(5)));
        // (Until the stadium is there nothing can be pressed; here it never will be.)
        see(&mut o, (1600.0, 900.0));
        assert!(!o.places.iter().any(|p| matches!(p.1, Do::Lay(_))));
        o.yard = crate::yard::Yard::nowhere();
        for (k, lay) in [(0, Lay::Real(!first.real)), (1, Lay::Numbers(!first.numbers)), (2, Lay::Mid(0)), (3, Lay::Says(4)), (3, Lay::Mirrored(!first.zone.mirrored))] {
            let _ = o.act(Do::Sub(k));
            see(&mut o, (1600.0, 900.0));
            assert!(o.places.iter().any(|p| p.1 == Do::Lay(lay)), "{lay:?}");
            let _ = o.act(Do::Lay(lay));
        }
        let g = has(&o);
        assert!(g.real != first.real && g.numbers != first.numbers && g.mid == Mid::Nothing && g.zone.mirrored != first.zone.mirrored && matches!(g.zone.says, Says::Words(_)));
        // (What the end zones say is written there.)
        let _ = o.act(Do::Named(grounds::WORDS));
        o.typed("\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}\u{8}HOME\r");
        assert_eq!(has(&o).zone.says, Says::Words("HOME".into()));
        // (A colour goes where it was last said to.)
        let _ = o.act(Do::Sub(4));
        let _ = o.act(Do::Slot(1));
        see(&mut o, (1600.0, 900.0));
        let ink = o.places.iter().find_map(|p| match p.1 { Do::Tint(k) => Some(Do::Tint(k)), _ => None }).unwrap();
        let _ = o.act(ink);
        assert!(has(&o).accents[1].is_some() && has(&o).accents[0] == first.accents[0]);
        // Anything, in any order, in any window.
        let mut rng = Rng::stream(9, "stadium");
        for i in 0..700 {
            see(&mut o, [(1920.0, 1080.0), (1280.0, 720.0), (2560.0, 1080.0), (1024.0, 768.0)][i % 4]);
            if o.at != Page::Stadium(5) {
                let _ = o.act(Do::Open(Page::Stadium(5)));
                o.yard = crate::yard::Yard::nowhere();
                continue;
            }
            let list: Vec<Do> = o.places.iter().map(|p| p.1).filter(|d| !matches!(d, Do::Folder | Do::Import | Do::Make(_))).collect();
            if !list.is_empty() {
                let _ = o.act(list[(rng.next_u64() % list.len() as u64) as usize]);
            }
        }
        // And everything is as it was. (Somebody is asked first.)
        let _ = o.act(Do::Open(Page::Stadium(5)));
        for _ in 0..2 {
            let _ = o.act(Do::Reset);
        }
        assert!(o.l.as_ref().unwrap().clubs[5].ground.is_none() && has(&o) == first && first == Ground::first(5, o.l.as_ref().unwrap().seed));
    }

    /// In the logo maker everything can be pressed in any order, what was done can be undone, and the mouse moves, turns and
    /// stretches what lies under it.
    #[test]
    fn a_logo_is_put_together() {
        margins::plug_in();
        let mut o = Office::new();
        o.slot = usize::MAX;
        o.l = Some(League::found(5));
        let size = (1920.0, 1080.0);
        let see = |o: &mut Office, dt: f32| { o.step(dt); assert!(o.draw(size, true).len() > 60); inside(o, size) };
        let _ = o.act(Do::Open(Page::Maker(5)));
        see(&mut o, 1.0);
        let first = o.maker.mark.clone();
        assert!(first.pieces.len() > 2);
        // With the mouse: something new, moved, made larger and turned.
        let _ = o.act(Do::Make(Make::Shape(10)));
        see(&mut o, 1.0);
        let n = o.maker.mark.pieces.len();
        assert_eq!(n, first.pieces.len() + 1);
        let on = |o: &Office, x: f32, y: f32| { let f = o.maker.field; Some([f[0] + (x + 1.0) * 0.5 * f[2], f[1] + (y + 1.0) * 0.5 * f[3]]) };
        let drag = |o: &mut Office, a: (f32, f32), b: (f32, f32)| {
            assert!(o.grabs(on(o, a.0, a.1)));
            // (With control nothing is lined up with anything.)
            o.held_keys()[1] = true;
            for i in 1..=8 {
                let t = i as f32 / 8.0;
                o.drags(on(o, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                see(o, 0.02);
            }
            o.holds(None);
            o.lets_go();
            o.held_keys()[1] = false;
        };
        drag(&mut o, (0.0, 0.2), (0.3, 0.5));
        let p = o.maker.mark.pieces[n - 1].clone();
        assert!((p.at[0] - 0.3).abs() < 0.02 && (p.at[1] - 0.3).abs() < 0.02, "{:?}", p.at);
        // (A side goes along with the mouse, and the one across from it stays.)
        let side = (p.at[0] + 0.8 * p.size[0], p.at[1]);
        drag(&mut o, side, (side.0 + 0.2, side.1));
        let q = o.maker.mark.pieces[n - 1].clone();
        assert!(((q.at[0] - 0.8 * q.size[0]) - (p.at[0] - 0.8 * p.size[0])).abs() < 0.01 && ((q.at[0] + 0.8 * q.size[0]) - side.0 - 0.2).abs() < 0.03 && q.size[1] == p.size[1], "{q:?}");
        let _ = o.act(Do::Make(Make::Undo));
        let _ = o.act(Do::Make(Make::Undo));
        assert!(o.maker.mark.pieces[n - 1].at == [0.0; 2]);
        let _ = o.act(Do::Make(Make::Redo));
        assert!(o.maker.mark.pieces[n - 1] == p);
        // What the mouse would do there can be seen before it does.
        o.mouse = on(&o, p.at[0], p.at[1]);
        assert_eq!(o.hand(), Some(Hand::Icon(winit::window::CursorIcon::Move)));
        o.mouse = on(&o, p.at[0] + 0.8 * p.size[0], p.at[1]);
        assert_eq!(o.hand(), Some(Hand::Icon(winit::window::CursorIcon::EwResize)));
        o.mouse = on(&o, p.at[0] + 0.8 * p.size[0], p.at[1] + 0.8 * p.size[1]);
        assert_eq!(o.hand(), Some(Hand::Icon(winit::window::CursorIcon::NwseResize)));
        // A press on a row chooses that layer, also of those that lie in the same place; with shift and control more of them.
        let row = |o: &Office, i: usize| { let r = o.maker.rows.iter().find(|r| r.1 == i && r.2 == 0).unwrap().0; Some([r[0] + r[2] * 0.4, r[1] + r[3] * 0.5]) };
        for i in (0..n).rev() {
            see(&mut o, 0.6);
            let at = row(&o, i);
            assert!(o.grabs(at), "row {i} at {at:?}: {:?}, {:?}", o.under(at), o.maker.rows);
            o.lets_go();
            assert_eq!(o.maker.sel, [i]);
        }
        see(&mut o, 0.6);
        o.held_keys()[1] = true;
        assert!(o.grabs(row(&o, n - 1)));
        o.lets_go();
        o.held_keys()[1] = false;
        assert_eq!(o.maker.sel, [0, n - 1]);
        // Together in a group they are one: pressed on the picture all of it is chosen, and pressed twice only that one.
        let _ = o.act(Do::Make(Make::Group));
        see(&mut o, 1.0);
        let own = o.maker.sel.clone();
        assert!(own.len() == 2 && o.maker.mark.groups.len() == 1);
        let _ = o.act(Do::Make(Make::All(false)));
        let last = o.maker.mark.pieces[own[1]].clone();
        let m = on(&o, last.at[0], last.at[1]);
        assert!(o.grabs(m));
        o.lets_go();
        assert_eq!(o.maker.sel, own);
        assert!(o.grabs(m));
        o.lets_go();
        assert_eq!(o.maker.sel, [own[1]]);
        // What is locked isn't taken hold of there, and doesn't move.
        let _ = o.act(Do::Make(Make::Pick(own[1] as u8)));
        let _ = o.act(Do::Make(Make::Lock(own[1] as u8)));
        let _ = o.act(Do::Make(Make::Step(0, 5)));
        assert_eq!(o.maker.mark.pieces[own[1]].at, last.at);
        let _ = o.act(Do::Make(Make::All(false)));
        o.grabs(m);
        o.lets_go();
        assert!(!o.maker.sel.contains(&own[1]));
        let _ = o.act(Do::Make(Make::Lock(own[1] as u8)));
        // A row that is dragged to the foot of the list lies below all others.
        see(&mut o, 1.0);
        let top = o.maker.mark.pieces.len() - 1;
        let (a, b) = (o.maker.rows[0].0, o.maker.rows[o.maker.rows.len() - 1].0);
        let _ = o.act(Do::Make(Make::All(false)));
        let whose = (o.maker.rows[0].1, o.maker.rows[0].2);
        let names: Vec<_> = if whose.1 == 0 { vec![o.maker.mark.pieces[top].clone()] } else { own.iter().map(|i| o.maker.mark.pieces[*i].clone()).collect() };
        assert!(o.grabs(Some([a[0] + a[2] * 0.4, a[1] + a[3] * 0.5])));
        o.drags(Some([a[0] + a[2] * 0.4, a[1] + a[3] * 2.5]));
        see(&mut o, 0.02);
        o.drags(Some([b[0] + b[2] * 0.4, b[1] + b[3] * 1.6]));
        see(&mut o, 0.02);
        o.lets_go();
        assert!(o.maker.mark.pieces[..names.len()] == names[..], "{:?}", o.maker.mark.pieces.iter().map(|q| q.name()).collect::<Vec<_>>());
        // A word of one's own, and everything there is to press, as it comes.
        let _ = o.act(Do::Make(Make::Pick(255)));
        let _ = o.act(Do::Make(Make::Tab(1)));
        let _ = o.act(Do::Named(maker::WORD));
        o.typed("\u{8}\u{8}\u{8}\u{8}HEX 9\r");
        assert!(matches!(&o.maker.mark.pieces.last().unwrap().what, margins::marks::What::Word(_, t) if t == "HEX 9"));
        let mut rng = Rng::stream(7, "logo");
        for i in 0..900 {
            see(&mut o, if i % 7 == 0 { 0.5 } else { 0.02 });
            assert!(o.at == Page::Maker(5) && o.maker.mark.pieces.len() <= margins::marks::MOST);
            let list: Vec<Do> = o.places.iter().map(|p| p.1).filter(|d| matches!(d, Do::Make(m) if *m != Make::Done && (i % 3 == 0 || *m != Make::Gone)) || matches!(d, Do::Tint(_) | Do::Hue(_) | Do::Light(_) | Do::Wheel)).collect();
            let _ = o.act(list[(rng.next_u64() % list.len() as u64) as usize]);
        }
        // (Whoever goes is asked first.)
        let _ = o.act(Do::Make(Make::Shape(3)));
        let _ = o.act(Do::Wheel);
        let _ = o.act(Do::Wheel);
        let _ = o.act(Do::Back);
        assert!(o.at == Page::Maker(5));
        let _ = o.act(Do::Back);
        assert!(o.at != Page::Maker(5));
    }

    fn presses(seed: u64, build: bool) {
        let mut rng = Rng::stream(seed, "presses");
        let mut o = Office::new();
        // (Nothing of it is kept.)
        o.slot = usize::MAX;
        let size = [(1920.0, 1080.0), (1280.0, 720.0), (2560.0, 1080.0), (1024.0, 768.0)][seed as usize % 4];
        o.l = Some(League::found(seed + 40));
        if build {
            o.l = None;
            o.show(Page::Found);
            for _ in 0..240 {
                o.step(0.05);
                o.draw(size, true);
                inside(&o, size);
                let list: Vec<Do> = o.places.iter().map(|p| p.1).filter(|d| matches!(d, Do::Dial(..) | Do::Shaped(_) | Do::Build(_))).collect();
                let _ = o.act(list[(rng.next_u64() % list.len() as u64) as usize]);
            }
            // (With a clock of its own nobody can hurry it: half of them have none, and get through a few years.)
            let live = if seed % 2 == 0 { 0 } else { o.plan.rules.live.max(1) };
            o.l = Some(League::with(seed + 40, margins::league::shape::Rules { live, ..o.plan.rules.clone() }, true));
        }
        o.show(HOME);
        let mut seen = std::collections::HashSet::new();
        for i in 0..1600u32 {
            o.step(0.05);
            let out = o.draw(size, i % 2 == 0);
            assert!(!out.is_empty());
            seen.insert(std::mem::discriminant(&o.at));
            inside(&o, size);
            let list: Vec<Do> = o.places.iter().map(|p| p.1).filter(|d| !matches!(d, Do::New(_) | Do::Load(_) | Do::Erase(_) | Do::Named(_) | Do::Folder | Do::Make(Make::Done))).collect();
            // (Time goes by often enough to get through a year.)
            let drafts = o.l.as_ref().is_some_and(|l| l.week == DRAFT) && !matches!(o.at, CLASS | Page::Person(_));
            // (Nor does anybody leave it.)
            let stays = o.at == HOME && o.before.is_empty();
            let list: Vec<Do> = list.into_iter().filter(|d| !stays || *d != Do::Back).collect();
            // (And a league with a clock is founded by hand, step by step.)
            let founds = i % 5 == 0 && o.l.as_ref().is_some_and(|l| l.is_live() && l.founding.is_some());
            let on = list.iter().copied().find(|d| matches!(d, Do::ToHirings | Do::HandOut | Do::All)).unwrap_or(Do::Open(if i % 10 == 0 { HOME } else { CLASS }));
            let d = if founds { on } else if drafts && rng.f32() < 0.6 { Do::Open(CLASS) } else if i % 9 == 0 { Do::Week } else if (i % 13 == 0 || list.is_empty()) && !stays { Do::Back } else { list[(rng.next_u64() % list.len() as u64) as usize] };
            let _ = o.leads(d);
            match o.act(d) {
                Event::Match { game, plays, .. } => {
                    let l = o.l.as_mut().unwrap();
                    assert!(plays.is_none_or(|k| l.game(game).unwrap().clubs()[k as usize] == l.you.unwrap()));
                    let f = Fixture::new(l, game).expect("both clubs have enough players");
                    if rng.f32() < 0.5 {
                        l.simulate(game, None);
                    }
                    o.over(&f, Vec::new(), &margins::wear::Shop::default().worn, Some(sim::kick_off(f.long as f32, &mut rng)));
                }
                Event::Quit => o.show(HOME),
                _ => {}
            }
            if i % 50 == 0 {
                let l = o.l.as_ref().unwrap();
                // (Between two seasons they may be short of some.)
                for c in l.clubs.iter().filter(|_| l.week <= FINAL && l.founding.is_none()) {
                    assert!(c.sheet.len() == margins::league::DRESSED && c.sheet.iter().all(|u| l.p(*u).club == Some(c.id)), "team {} at {i}: {:?}", c.id, c.sheet);
                }
            }
        }
        let l = o.l.as_ref().unwrap();
        assert!((l.year > if build { 2 } else { 6 } || l.rules.live > 0) && l.founding.is_none() && seen.len() >= 5, "year {}, {} kinds of pages", l.year, seen.len());
    }
}
