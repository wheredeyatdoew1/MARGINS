//! What comes before a match: the menu, over shots of whoever plays, and the versus screen, where two clubs stand
//! against each other until both are chosen ([`crate::duel`], [`crate::versus`]).

use crate::kit::{self, BONE, DIM, Face, INK, LIT, LINE, Out, PANEL, ROW, Watch, barcode, center, chevron, comes, corners, decode, fit, frame, mid, plate, plus, rect, right, see, wide, write};
use crate::pads::Hands;
use crate::ui::{banner, heading};
use crate::light::Hour;
use crate::versus;
use margins::league::closet::{EVERY, LARGE, NONE, Rule};
use margins::books;
use margins::stage::{CLUBS, FIRST};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Hub,
    Versus,
    /// Franchise mode ([`crate::office`]).
    Office,
    /// Playbooks, and plays of one's own ([`crate::studio`]).
    Books,
    /// The game itself.
    Field,
}

/// What somebody asks for in a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// This row, and what is chosen; one of the tiles beside it.
    Row(usize),
    Tile(usize),
    Go,
    Back,
    /// Another club on this side: the next one, or the one before.
    Club(usize, i32),
    /// The next one there is of this rule; the match itself.
    Next(usize),
    Kick,
}

/// What a tile does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Franchise,
    Match { eleven: bool },
    Settings,
    Books,
    /// Nothing yet.
    Soon,
}

/// A row of the menu: what it is called, whether it is one of the large ones, and the tiles beside it (a name, what it
/// is, where it leads).
struct Mode {
    name: &'static str,
    large: bool,
    tiles: &'static [(&'static str, &'static str, Way)],
}

const MODES: [Mode; 11] = [
    Mode { name: "FRANCHISE", large: true, tiles: &[("YOUR LEAGUES", "8 to 32 clubs that run themselves: trades, contracts, sackings, the draft, the papers. Watch any game, let seasons go by, or take a club over.", Way::Franchise)] },
    Mode { name: "QUICK PLAY", large: true, tiles: &[("11 ON 11", "Full teams, runs and passes.", Way::Match { eleven: true }), ("7 ON 7", "Open field, passes, seven a side.", Way::Match { eleven: false })] },
    Mode { name: "SUPERSTAR", large: true, tiles: &[("ONE CAREER", "One pilot, one agon unit, from the draft to the last season.", Way::Soon)] },
    Mode { name: "HEAD TO HEAD", large: true, tiles: &[("TWO PEOPLE", "One club each, on one screen or two.", Way::Soon)] },
    Mode { name: "DREAM TEAM", large: true, tiles: &[("ANYBODY, TOGETHER", "The best of every league you have run, in one line-up.", Way::Soon)] },
    Mode { name: "TRAINING CAMP", large: false, tiles: &[("DRILLS", "Every move by itself, as often as you like.", Way::Soon)] },
    Mode { name: "CREATION CENTER", large: false, tiles: &[("PLAYBOOKS", "Draw plays of your own: who stands where, who gets the ball, who runs which route. Put them into books, and play out of them.", Way::Books), ("CLUBS OF YOUR OWN", "Names, colors, logos, a garage. For now every pilot, unit and uniform in a franchise can be made over.", Way::Soon)] },
    Mode { name: "NEWS", large: false, tiles: &[("NOTHING NEW", "What has changed, build by build.", Way::Soon)] },
    Mode { name: "EXTRAS", large: false, tiles: &[("THE SHELF", "Trophies, records, the best plays.", Way::Soon)] },
    Mode { name: "SETTINGS", large: false, tiles: &[("AS YOU LIKE IT", "Graphics, performance, sound, controls and the game itself: 50 settings on five pages. In a game: pause it and press O.", Way::Settings)] },
    Mode { name: "ACCESSIBILITY", large: false, tiles: &[("EASIER TO SEE AND HOLD", "Colors, sizes, fewer keys.", Way::Soon)] },
];

/// A club that comes in while the one before it goes.
#[derive(Clone, Copy)]
struct Side {
    now: u32,
    /// Seconds since it was chosen.
    since: f32,
}

pub struct Menu {
    pub at: Screen,
    row: usize,
    /// Which of its tiles is chosen, and whether the hands are on the tiles.
    tile: usize,
    beside: bool,
    sides: [Side; 2],
    clock: f32,
    /// Since this screen came up.
    since: f32,
    /// Where something can be pressed: x, y, wide, high.
    places: Vec<([f32; 4], Act)>,
    /// What stands on the versus screen is there; and somebody already waits for it.
    pub ready: bool,
    /// Something to know, and the key that has to do with it (at the top of the first screen).
    pub news: Option<(&'static str, &'static str)>,
    waits: bool,
    /// By which rules a quick match is played, what it begins from, and which of the lines in the middle is chosen (the last
    /// one: it kicks off).
    pub rule: Rule,
    pub scene: u64,
    /// Out of which book one plays, by name (none: whichever suits the club).
    pub book: Option<String>,
    line: usize,
    /// How long ago what changed.
    watch: Watch,
    /// The hands a frame ago, for what is new in them.
    was: Hands,
}

/// What is settled before a quick match, and the minutes there are to choose from.
const RULES: [&str; 5] = ["CLOCK", "QUARTERS", "KICKOFF", "REPLAYS", "YOUR PLAYBOOK"];
const LONG: [u32; 8] = [1, 2, 3, 5, 8, 10, 12, 15];

impl Menu {
    pub fn new(at: Screen) -> Menu {
        let side = |now| Side { now, since: 9.0 };
        Menu { at, row: 0, tile: 0, beside: false, sides: FIRST.map(side), clock: 0.0, since: 0.0, places: Vec::new(), ready: false, news: None, waits: false, rule: Rule::default(), scene: 1, book: None, line: RULES.len(), watch: Watch::default(), was: Hands::default() }
    }

    /// This screen has only just come up.
    pub fn new_here(&self) -> bool {
        self.since < 0.05
    }

    pub fn clubs(&self) -> [u32; 2] {
        [self.sides[0].now, self.sides[1].now]
    }

    /// Whether it is to be eleven on each side.
    pub fn eleven(&self) -> bool {
        matches!(self.way(), Way::Match { eleven: true })
    }

    /// Whether it is to be seven on each side.
    pub fn seven(&self) -> bool {
        matches!(self.way(), Way::Match { eleven: false })
    }

    /// How many lines there are: seven a side have no playbooks.
    fn lines(&self) -> usize {
        if self.seven() { RULES.len() - 1 } else { RULES.len() }
    }
    /// The books the two of them play out of.
    pub fn books(&self) -> [u32; 2] {
        let own = self.book.as_deref().and_then(books::find);
        let [a, b] = self.clubs().map(books::usually);
        [own.unwrap_or(a), b]
    }

    /// When it is on, and how long its quarters are (minutes).
    pub fn hour(&self) -> Hour {
        Hour::by(self.rule.time, self.scene as u32)
    }
    pub fn minutes(&self) -> u32 {
        self.rule.long((margins::seven::QUARTER / 60.0) as u32)
    }

    /// What a rule is at now.
    fn says(&self, k: usize) -> String {
        match k {
            0 => margins::pace::NAMES[self.rule.pace as usize % 3].into(),
            1 => format!("{} MIN", self.minutes()),
            2 => self.hour().name().into(),
            3 => match self.rule.replays { LARGE => "BIG PLAYS", NONE => "NONE", _ => "EVERY PLAY" }.into(),
            _ => books::book(self.books()[0]).name.into(),
        }
    }

    fn way(&self) -> Way {
        let t = MODES[self.row].tiles;
        t[self.tile.min(t.len() - 1)].2
    }

    pub fn show(&mut self, at: Screen) {
        (self.at, self.since) = (at, 0.0);
        self.places.clear();
    }

    /// What is under the mouse.
    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Act> {
        let m = m?;
        self.places.iter().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands: the left stick (or W A S D) for the rows and one's own club, the right one (or the
    /// arrows) for the other's.
    pub fn asks(&mut self, h: Hands) -> Vec<Act> {
        use margins::{A, AGAIN, B, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let mut out = Vec::new();
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let fresh = h.buttons & !was.buttons;
        match self.at {
            Screen::Hub => {
                let by = step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]);
                let aside = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]);
                let n = MODES[self.row].tiles.len() as i32;
                if aside > 0 && !self.beside {
                    out.push(Act::Tile(self.tile));
                } else if aside < 0 && self.beside {
                    out.push(Act::Row(self.row));
                } else if by != 0 && self.beside {
                    out.push(Act::Tile((self.tile as i32 - by).rem_euclid(n) as usize));
                } else if by != 0 {
                    out.push(Act::Row((self.row as i32 - by).rem_euclid(MODES.len() as i32) as usize));
                }
            }
            Screen::Versus => {
                for (side, now, was) in [(0, h.left[0], was.left[0]), (1, h.right[0], was.right[0])] {
                    let by = step(now, was);
                    if by != 0 {
                        out.push(Act::Club(side, by));
                    }
                }
                let by = step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]);
                if by != 0 {
                    out.push(Act::Row((self.line as i32 - by).rem_euclid(self.lines() as i32 + 1) as usize));
                }
            }
            Screen::Office | Screen::Books | Screen::Field => {}
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.push(Act::Go);
        }
        if fresh & B != 0 {
            out.push(Act::Back);
        }
        out
    }

    /// Does it. True: a match between the chosen clubs begins.
    pub fn act(&mut self, a: Act) -> bool {
        match (self.at, a) {
            (Screen::Hub, Act::Row(k)) if k < MODES.len() => {
                if k != self.row {
                    self.tile = 0;
                }
                (self.row, self.beside) = (k, false);
            }
            (Screen::Hub, Act::Tile(k)) => (self.tile, self.beside) = (k.min(MODES[self.row].tiles.len() - 1), true),
            (Screen::Hub, Act::Back) => self.beside = false,
            (Screen::Hub, Act::Go) => match self.way() {
                Way::Match { .. } => {
                    // (`step` goes there once it is all there.)
                    self.waits = true;
                    self.step(0.0);
                }
                Way::Franchise => self.show(Screen::Office),
                Way::Books => self.show(Screen::Books),
                _ => {}
            },
            (Screen::Versus, Act::Back) => self.show(Screen::Hub),
            (Screen::Versus, Act::Club(k, by)) if k < 2 => {
                let n = CLUBS.len() as i32;
                let other = self.sides[1 - k].now;
                let s = &mut self.sides[k];
                let mut to = s.now as i32;
                loop {
                    to = (to + by).rem_euclid(n);
                    if to as u32 != other {
                        break;
                    }
                }
                *s = Side { now: to as u32, since: 0.0 };
            }
            (Screen::Versus, Act::Row(k)) if k <= self.lines() => self.line = k,
            (Screen::Versus, Act::Go) if self.line < self.lines() => return self.act(Act::Next(self.line)),
            (Screen::Versus, Act::Next(k)) if k < self.lines() => {
                self.line = k;
                match k {
                    // (The quarters are as long as goes with it.)
                    0 => (self.rule.pace, self.rule.minutes) = ((self.rule.pace + 1) % 3, 0),
                    1 => self.rule.minutes = LONG[(LONG.iter().position(|m| *m == self.minutes()).unwrap_or(0) + 1) % LONG.len()],
                    2 => self.rule.time = (self.hour() as u8 + 1) % 3 + 1,
                    3 => self.rule.replays = match self.rule.replays { EVERY => LARGE, LARGE => NONE, _ => EVERY },
                    _ => {
                        // (Round all there are, beginning with the club's own.)
                        let all = books::list();
                        let now = self.books()[0];
                        let to = all[(all.iter().position(|b| *b == now).unwrap_or(0) + 1) % all.len()];
                        self.book = (to != books::usually(self.sides[0].now)).then(|| books::book(to).name.to_string());
                    }
                }
            }
            (Screen::Versus, Act::Go | Act::Kick) if self.since > 0.3 => {
                self.show(Screen::Field);
                return true;
            }
            _ => {}
        }
        false
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        self.watch.step(dt);
        for s in &mut self.sides {
            s.since += dt;
        }
        if self.waits && self.ready {
            (self.waits, self.line) = (false, self.lines());
            self.show(Screen::Versus);
        }
    }

    /// Where this takes one, if that is another screen: its name, for the way there.
    pub fn leads(&self, a: Act) -> Option<&'static str> {
        match (self.at, a) {
            (Screen::Hub, Act::Go) => match self.way() {
                Way::Franchise => Some("FRANCHISE"),
                Way::Books => Some("PLAYBOOKS"),
                Way::Match { eleven } => Some(if eleven { "11 ON 11" } else { "7 ON 7" }),
                _ => None,
            },
            (Screen::Versus, Act::Back) => Some("MARGINS"),
            (Screen::Versus, Act::Go) if self.line < self.lines() => None,
            (Screen::Versus, Act::Go | Act::Kick) if self.since > 0.3 => Some("KICK OFF"),
            _ => None,
        }
    }

    /// Whether this opens the settings, which the window sees to.
    pub fn sets(&self, a: Act) -> bool {
        self.at == Screen::Hub && a == Act::Go && self.way() == Way::Settings
    }

    /// How large the first screen is drawn, and how far its lists go to the right.
    pub fn reach(size: (f32, f32)) -> (f32, f32) {
        let k = (size.1 / 1080.0).min(size.0 / 1740.0).max(0.1);
        (k, (size.0 * 0.62).min(size.0 - 420.0 * k).max(1072.0 * k).min(size.0).round())
    }

    pub fn draw(&mut self, size: (f32, f32), hot: Option<Act>, keys: bool) -> Out {
        let mut out = Vec::new();
        self.places.clear();
        let k = if self.at == Screen::Hub { Menu::reach(size).0 } else { crate::ui::scale(size) };
        match self.at {
            Screen::Hub => self.hub(&mut out, size, k, hot, keys),
            Screen::Versus => self.versus(&mut out, size, k, hot, keys),
            Screen::Office | Screen::Books | Screen::Field => {}
        }
        out
    }

    fn hub(&mut self, out: &mut Out, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool) {
        let since = self.since;
        // The left is the menu's, on the right is who stands behind it in the dark ([`crate::aura`]).
        let band = 172.0 * k;
        let wall = Menu::reach(size).1;
        banner(out, band, "MARGINS", "ENGINE / RUSSET", size, k, since);
        for (px, py) in [(band + 26.0 * k, 26.0 * k), (wall - 26.0 * k, 26.0 * k), (band + 26.0 * k, size.1 - 90.0 * k), (wall - 26.0 * k, size.1 - 90.0 * k)] {
            plus(out, px, py, 9.0 * k, kit::fine(k), see(LINE, 1.0));
        }
        // The list: the large ones, then the small ones.
        let (x, w) = (band + 56.0 * k, 440.0 * k);
        let (high, low, gap) = (88.0 * k, 44.0 * k, 6.0 * k);
        let large = MODES.iter().filter(|m| m.large).count();
        let all = large as f32 * (high + gap) + (MODES.len() - large) as f32 * (low + gap) + 34.0 * k;
        let mut y = ((size.1 - 56.0 * k - all) * 0.5 + 16.0 * k).max(60.0 * k).round();
        let top = y;
        heading(out, "PLAY", large, x, y - 34.0 * k, w, k);
        let chose = self.watch.since("row", self.row as u64);
        for (i, m) in MODES.iter().enumerate() {
            if i == large {
                y += 34.0 * k;
            }
            let h = if m.large { high } else { low };
            let own = i == self.row;
            let there = m.tiles.iter().any(|t| t.2 != Way::Soon);
            let act = Act::Row(i);
            let from = out.len();
            let lit = own && !self.beside;
            rect(out, x, y, w, h, see(if lit { LIT } else if own { BONE } else if hot == Some(act) { ROW } else { PANEL }, 1.0));
            let ink = if own { INK } else if there { BONE } else { DIM };
            if m.large {
                write(out, fit(Face::Big.at(52.0 * k), m.name, w - 110.0 * k), m.name, x + 24.0 * k, y + 20.0 * k, see(ink, 1.0));
            } else {
                mid(out, Face::Bold.at(15.0 * k), m.name, x + 24.0 * k, y + h * 0.5, see(ink, 1.0));
            }
            if !there {
                right(out, Face::Mono.at(11.0 * k), "SOON", x + w - 18.0 * k, y + h * 0.5, see(if own { INK } else { DIM }, 1.0));
            } else if own {
                chevron(out, x + w - 26.0 * k, y + h * 0.5, 22.0 * k, 1.0, see(ink, 1.0));
            }
            let b = [x, y, w, h];
            let came = since - 0.06 - 0.03 * i as f32;
            comes(out, from, b, if lit { came.min(chose) } else { came }, 9.0, k, if lit && came > chose { BONE } else { LIT });
            self.places.push((b, act));
            y += h + gap;
        }
        // Beside it, what is behind the chosen one: a tile each.
        let mode = &MODES[self.row];
        let (tx, tw) = (x + w + 28.0 * k, wall - (x + w + 28.0 * k) - 48.0 * k);
        let n = mode.tiles.len() as f32;
        let whole = all - 6.0 * k;
        let th = if n > 1.0 { (whole - (n - 1.0) * 12.0 * k) / n } else { whole };
        for (i, (name, what, way)) in mode.tiles.iter().enumerate() {
            let ty = top + i as f32 * (th + 12.0 * k);
            let own = i == self.tile;
            let from = out.len();
            let there = *way != Way::Soon;
            let lit = own && self.beside && there;
            rect(out, tx, ty, tw, th, see(if lit { LIT } else if hot == Some(Act::Tile(i)) && there { ROW } else { PANEL }, 1.0));
            if own && !lit {
                frame(out, tx, ty, tw, th, 2.0 * k, see(if there { BONE } else { LINE }, 1.0));
            }
            let (ink, dim) = if lit { (INK, INK) } else if there { (BONE, DIM) } else { (DIM, DIM) };
            let p = 30.0 * k;
            // (Many tiles are low ones: no more in them than fits, and the key beside the number.)
            let low = th < 200.0 * k;
            let (first, name_at, line) = if low { (22.0 * k, 36.0 * k, 21.0 * k) } else { (30.0 * k, 52.0 * k, 25.0 * k) };
            mid(out, Face::Mono.at(11.0 * k), &format!("{:02} / {:02}", i + 1, mode.tiles.len()), tx + p, ty + first, see(dim, 1.0));
            let word = name.to_string();
            let t = fit(Face::Big.at((74.0 * k).min(th * if low { 0.29 } else { 0.34 })), &word, tw - 2.0 * p);
            write(out, t, &word, tx + p, ty + name_at, see(ink, 1.0));
            let s = Face::Mono.at(if low { 13.0 } else { 14.0 } * k);
            for (j, l) in kit::wrap(s, what, tw - 2.0 * p).iter().enumerate() {
                mid(out, s, l, tx + p, ty + name_at + t.high + if low { 18.0 } else { 30.0 } * k + line * j as f32, see(dim, 1.0));
            }
            let foot = if low { ty + first - 3.0 * k } else { ty + th - 34.0 * k };
            if *way == Way::Franchise {
                // (Everybody who is in it.)
                let one = (tw - 2.0 * p) / 8.0;
                let rows = CLUBS.len().div_ceil(8);
                kit::ahead(0..CLUBS.len() as u8, one * 0.84);
                for c in 0..CLUBS.len() {
                    kit::logo(out, c as u8, tx + p + (c % 8) as f32 * one + one * 0.5, foot - 40.0 * k - one * (rows as f32 - 0.5 - (c / 8) as f32), one * 0.84, 1.0);
                }
            }
            if there {
                let key = if keys { "SPACE" } else { "A" };
                if own {
                    let from = if low { tx + tw - p - 150.0 * k } else { tx + p };
                    let l = kit::key(out, key, from, foot, if low { 26.0 } else { 34.0 } * k, see(ink, 1.0));
                    mid(out, Face::Bold.at(13.0 * k), "GO", from + l + 12.0 * k, foot, see(ink, 1.0));
                }
                if self.waits && own {
                    for j in 0..3 {
                        let d = 9.0 * k;
                        rect(out, tx + tw - p - d - j as f32 * 16.0 * k, foot - d * 0.5, d, d, see(ink, if (self.clock * 5.0) as i32 % 3 == 2 - j { 1.0 } else { 0.25 }));
                    }
                } else if !low {
                    barcode(out, tx + tw - p - 96.0 * k, foot - 10.0 * k, 96.0 * k, 20.0 * k, (self.row * 3 + i) as u32 + 5, see(ink, 1.0));
                }
            } else {
                right(out, Face::Bold.at(13.0 * k), "SOON", tx + tw - p, foot, see(DIM, 1.0));
            }
            let b = [tx, ty, tw, th];
            comes(out, from, b, (since - 0.18 - 0.05 * i as f32).min(chose - 0.03 * i as f32), 9.0, k, LIT);
            // (A press on the tile that is chosen goes there.)
            self.places.push((b, if own && self.beside { Act::Go } else { Act::Tile(i) }));
        }
        // What is seen on the right.
        let m = 30.0 * k;
        corners(out, wall + m, m, size.0 - wall - 2.0 * m, size.1 - 2.0 * m - 56.0 * k, 26.0 * k, 3.0 * k, see(BONE, 1.0));
        if let Some((what, does)) = self.news {
            let t = Face::Bold.at(13.0 * k);
            let (w, h) = (wide(t, what).max(kit::does_wide("F8", does, 32.0 * k)) + 60.0 * k, 104.0 * k);
            let (x, y) = (wall + m + 18.0 * k, m + 18.0 * k);
            let since = self.watch.since("news", what.len() as u64).min(since - 0.4);
            let from = out.len();
            plate(out, x, y, w, h, k, 1.0);
            rect(out, x, y, 8.0 * k, h, see(LIT, 1.0));
            mid(out, t, what, x + 30.0 * k, y + 32.0 * k, see(BONE, 1.0));
            kit::does(out, "F8", does, x + 30.0 * k, y + 70.0 * k, 32.0 * k, 1.0);
            comes(out, from, [x, y, w, h], since, 9.0, k, LIT);
        }
        // Along the lower edge: the keys.
        let bar = 56.0 * k;
        rect(out, band, size.1 - bar, size.0 - band, bar, see(PANEL, 1.0));
        rect(out, band, size.1 - bar, size.0 - band, kit::fine(k), see(LINE, 1.0));
        let mut at = x;
        for (key, does) in if keys { &[("WASD", "CHOOSE"), ("SPACE", "GO"), ("BACKSPACE", "QUIT")][..] } else { &[("LS", "CHOOSE"), ("A", "GO")][..] } {
            at += kit::does(out, key, does, at, size.1 - bar * 0.5, 30.0 * k, 1.0) + if does.is_empty() { -4.0 * k } else { 30.0 * k };
        }
        right(out, Face::Mono.at(12.0 * k), if self.waits { "LOADING" } else { "READY" }, size.0 - 34.0 * k, size.1 - bar * 0.5, see(DIM, 1.0));
    }

    /// Before a quick match: whoever plays stands behind this ([`crate::duel`]).
    fn versus(&mut self, out: &mut Out, size: (f32, f32), k: f32, hot: Option<Act>, keys: bool) {
        let (w, h) = size;
        let since = self.since;
        let mx = (w * 0.5).round();
        for i in 0..2 {
            let Some(c) = CLUBS.get(self.sides[i].now as usize) else { continue };
            let back = self.sides[i].since.min(since);
            let foot = versus::title(out, i, w, k, &c.name, &c.town, "", back);
            // Below the name: whose it is, and the way to the others.
            let from = out.len();
            let (high, t) = (40.0 * k, Face::Wide.at(14.0 * k));
            let who = if i == 0 { "YOU" } else { "AI" };
            let tw = wide(t, who) + 34.0 * k;
            let (arrow, count) = (if keys && i == 1 { 116.0 } else { 84.0 } * k, 104.0 * k);
            let all = tw + 2.0 * arrow + count + 16.0 * k;
            let x0 = if i == 0 { 44.0 * k } else { w - 44.0 * k - all };
            let y = foot - high * 0.5;
            let tx = if i == 0 { x0 } else { x0 + all - tw };
            rect(out, tx, y, tw, high, see(if i == 0 { LIT } else { INK }, 1.0));
            if i == 1 {
                frame(out, tx, y, tw, high, 2.0 * k, see(LIT, 1.0));
            }
            center(out, t, who, tx + tw * 0.5, foot, see(if i == 0 { INK } else { LIT }, 1.0));
            let ax = if i == 0 { x0 + tw + 16.0 * k } else { x0 };
            rect(out, ax, y, 2.0 * arrow + count, high, see(INK, 0.62));
            for (n, by) in [-1, 1].into_iter().enumerate() {
                let act = Act::Club(i, by);
                let lit = hot == Some(act) || back < 0.12 && since > 0.5;
                let x = ax + n as f32 * (arrow + count);
                if lit {
                    rect(out, x, y, arrow, high, see(LIT, 1.0));
                }
                let c = see(if lit { INK } else { LIT }, 1.0);
                let key = if !keys { "" } else if i == 0 { ["A", "D"][n] } else { ["LEFT", "RIGHT"][n] };
                let off = if key.is_empty() { 0.0 } else { by as f32 * (arrow * 0.5 - 18.0 * k) };
                chevron(out, x + arrow * 0.5 + off, foot, 22.0 * k, by as f32, c);
                center(out, Face::Bold.at(12.0 * k), key, x + arrow * 0.5 - off * 0.22, foot, c);
                self.places.push(([x, y, arrow, high], act));
            }
            center(out, Face::Mono.at(14.0 * k), &format!("{:02} / {:02}", self.sides[i].now + 1, CLUBS.len()), ax + arrow + count * 0.5, foot, see(LIT, 1.0));
            comes(out, from, [x0, y, all, high], since - 0.20 - 0.06 * i as f32, 9.0, k, LIT);
        }
        // The middle: how many a side, the two letters, by which rules, and on with it.
        let (row, wide_) = (46.0 * k, 344.0 * k);
        let button = 76.0 * k;
        let by = h - 44.0 * k - 40.0 * k - button;
        let top = by - 22.0 * k - self.lines() as f32 * row;
        versus::between(out, w, top - 22.0 * k, h * 0.36, k, since);
        let word = if self.seven() { "7 ON 7" } else { "11 ON 11" };
        let t = Face::Wide.at(17.0 * k);
        let (tw, th) = (wide(t, word) + 40.0 * k, 42.0 * k);
        let from = out.len();
        rect(out, mx - tw * 0.5, 40.0 * k, tw, th, see(INK, 1.0));
        frame(out, mx - tw * 0.5, 40.0 * k, tw, th, 2.0 * k, see(LIT, 1.0));
        center(out, t, word, mx, 40.0 * k + th * 0.5, see(LIT, 1.0));
        comes(out, from, [mx - tw * 0.5, 40.0 * k, tw, th], since - 0.16, 9.0, k, LIT);
        let x = mx - wide_ * 0.5;
        for (i, what) in RULES.into_iter().take(self.lines()).enumerate() {
            let y = top + i as f32 * row;
            let act = Act::Next(i);
            let (own, over) = (self.line == i, hot == Some(act));
            let from = out.len();
            let b = [x, y, wide_, row - 4.0 * k];
            let m = y + b[3] * 0.5;
            rect(out, x, y, wide_, b[3], see(if own { LIT } else if over { ROW } else { INK }, if own || over { 1.0 } else { 0.72 }));
            rect(out, x, y + b[3], wide_, kit::fine(k), see(LINE, 1.0));
            let (ink, dim) = if own { (INK, INK) } else { (LIT, DIM) };
            mid(out, Face::Mono.at(13.0 * k), what, x + 16.0 * k, m, see(dim, 1.0));
            let says = self.says(i);
            let turned = self.watch.since(["rule 0", "rule 1", "rule 2", "rule 3", "rule 4"][i], says.bytes().fold(7u64, |h, b| h.wrapping_mul(31) + b as u64));
            right(out, Face::Bold.at(16.0 * k), &decode(&says, turned), x + wide_ - 38.0 * k, m, see(ink, 1.0));
            chevron(out, x + wide_ - 18.0 * k, m, 13.0 * k, 1.0, see(ink, 1.0));
            comes(out, from, b, since - 0.28 - 0.05 * i as f32, 9.0, k, LIT);
            self.places.push((b, act));
        }
        let from = out.len();
        let own = self.line == self.lines();
        let lit = own || hot == Some(Act::Kick);
        let b = [x, by, wide_, button];
        rect(out, x, by, wide_, button, see(if lit { LIT } else { INK }, 1.0));
        if !lit {
            frame(out, x, by, wide_, button, 2.0 * k, see(LIT, 1.0));
        }
        let ink = if lit { INK } else { LIT };
        center(out, Face::Big.at(46.0 * k), "KICK OFF", mx, by + button * 0.5, see(ink, 1.0));
        comes(out, from, b, since - 0.42, 9.0, k, LIT);
        if own && since > 0.9 && (self.clock * 1.4).fract() < 0.5 {
            frame(out, x - 6.0 * k, by - 6.0 * k, wide_ + 12.0 * k, button + 12.0 * k, 2.0 * k, see(LIT, 1.0));
        }
        self.places.push((b, Act::Kick));
        // Below it, the keys.
        let high = 26.0 * k;
        let foot = by + button + 28.0 * k;
        let list = if keys { [("W S", "RULES"), ("SPACE", "GO"), ("ESC", "MENU")] } else { [("LS", "RULES"), ("A", "GO"), ("B", "MENU")] };
        let gap = 22.0 * k;
        let long = list.iter().map(|l| kit::does_wide(l.0, l.1, high) + gap).sum::<f32>() - gap;
        let mut at = mx - long * 0.5;
        for (i, (key, what)) in list.into_iter().enumerate() {
            let l = kit::does_wide(key, what, high);
            if i == 2 {
                let r = [at - 10.0 * k, foot - high * 0.5 - 6.0 * k, l + 20.0 * k, high + 12.0 * k];
                if hot == Some(Act::Back) {
                    rect(out, r[0], r[1], r[2], r[3], see(ROW, 1.0));
                }
                self.places.push((r, Act::Back));
            }
            kit::does(out, key, what, at, foot, high, 1.0);
            at += l + gap;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_the_menu_to_a_match() {
        let mut m = Menu::new(Screen::Hub);
        m.act(Act::Row(1));
        assert!(!m.act(Act::Go) && m.at == Screen::Hub, "it isn't loaded yet");
        m.ready = true;
        m.step(0.0);
        assert!(m.at == Screen::Versus);
        m.act(Act::Back);
        assert!(!m.act(Act::Go) && m.at == Screen::Versus && m.eleven());
        m.act(Act::Back);
        m.act(Act::Tile(1));
        assert!(!m.act(Act::Go) && m.at == Screen::Versus && !m.eleven());
        // What isn't there yet leads nowhere; a franchise does.
        m.act(Act::Back);
        m.act(Act::Row(2));
        assert!(m.leads(Act::Go).is_none() && !m.act(Act::Go) && m.at == Screen::Hub);
        m.act(Act::Row(0));
        assert!(m.leads(Act::Go).is_some() && !m.act(Act::Go) && m.at == Screen::Office);
        m.show(Screen::Hub);
        m.act(Act::Row(1));
        m.act(Act::Go);
        assert_eq!(m.clubs(), FIRST);
        // All the way round, never against itself.
        for by in [1, -1] {
            for k in [0, 1] {
                let from = m.clubs();
                for _ in 0..CLUBS.len() - 1 {
                    m.act(Act::Club(k, by));
                    assert_ne!(m.clubs()[0], m.clubs()[1]);
                }
                assert_eq!(m.clubs(), from);
            }
        }
        m.step(1.0);
        // Every rule goes all the way round, and none of them begins the match.
        for k in 0..RULES.len() {
            m.act(Act::Row(k));
            let from = m.says(k);
            let n = (1..20).find(|_| { assert!(m.leads(Act::Go).is_none() && !m.act(Act::Go)); m.says(k) == from });
            assert_eq!(n, Some([3, LONG.len(), 3, 3, margins::books::usual() as usize][k]));
        }
        m.act(Act::Row(RULES.len()));
        assert!(m.leads(Act::Go).is_some() && m.act(Act::Go) && m.at == Screen::Field);
    }

    #[test]
    fn a_stick_held_asks_once() {
        let mut m = Menu::new(Screen::Versus);
        let right = Hands { left: [1.0, 0.0], ..Default::default() };
        assert_eq!(m.asks(right), [Act::Club(0, 1)]);
        assert_eq!(m.asks(right), []);
        assert_eq!(m.asks(Hands { left: [0.0, 1.0], ..Default::default() }), [Act::Row(RULES.len() - 1)]);
        assert_eq!(m.asks(Hands { right: [-1.0, 0.0], ..Default::default() }), [Act::Club(1, -1)]);
    }
}
