//! Where somebody changes a club's stadium: turf or grass and how it is cut, the numbers, what is in the middle and in the
//! end zones, and the colours of the stands. Behind it lies the stadium itself ([`crate::yard`]), as it looks now.

use super::pages::{P, name};
use super::{Do, Event, Office, Page};
use crate::kit::{BONE, C, DIM, Face, INK, LIT, LINE, PANEL, ROW, on};
use margins::brand::{self, Sign};
use margins::ground::{self, FILLS, Ground, Mid, PATTERNS, Says};
use margins::league::League;
use margins::marks;

/// The line of what is written in the end zones.
pub const WORDS: u8 = 203;
/// From here on a number of a page of the logo maker is a club's end zone.
pub const ZONES: u8 = 150;
/// Pictures for end zones are kept beside the logos, under names that begin so.
pub const FILED: &str = "end zone ";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lay {
    Real(bool),
    Greens(u8),
    Cut(u8),
    Numbers(bool),
    Style(u8),
    Arrows(bool),
    Mid(u8),
    Large(u8),
    Fill(u8),
    Says(u8),
    Letters(u8),
    Logos(bool),
    Mirrored(bool),
    /// One of the pictures there are, for the middle or the end zones.
    Picture(u16),
    /// What is painted now has the club's own colour again.
    Plain,
    /// What time of day it is looked at.
    Hour(u8),
}

const TABS: [&str; 5] = ["FIELD", "NUMBERS", "MIDFIELD", "END ZONES", "STANDS"];
const HOURS: [(&str, f32); 4] = [("DAY", 13.0), ("SUNSET", 18.6), ("DUSK", 19.6), ("NIGHT", 21.5)];
/// What can be painted on each page of it.
const WELLS: [&[&str]; 5] = [&["LIGHT", "DARK", "LINES", "BORDER"], &["NUMBERS", "OUTLINE"], &[], &["COLOR 1", "COLOR 2", "LETTERS", "OUTLINE"], &["WALLS AND ROOF", "SEATS", "GOAL POSTS"]];
/// Greens (and others) that go together: for turf, and for grass.
const GREENS: [(&str, [C; 2]); 10] = [
    ("TURF", ground::TURF), ("GRASS", ground::GRASS), ("DEEP", [[46, 108, 48], [36, 90, 40]]), ("BRIGHT", [[104, 168, 60], [84, 148, 50]]), ("DRY", [[142, 146, 74], [122, 128, 62]]),
    ("BLUE", [[44, 98, 178], [34, 80, 152]]), ("RED", [[168, 46, 44], [142, 36, 38]]), ("PURPLE", [[98, 66, 156], [80, 52, 132]]), ("BLACK", [[62, 64, 70], [44, 46, 52]]), ("SNOW", [[222, 228, 232], [200, 208, 216]]),
];
/// How much of the page the panel takes.
const WIDE: f32 = 620.0;

impl Office {
    fn stadium_of(&self) -> Option<(u8, Ground)> {
        match (self.at, &self.l) {
            (Page::Stadium(c), Some(l)) => Some((c, l.ground(c))),
            _ => None,
        }
    }
    /// How much of the window's width the panel covers.
    pub fn panel_of(&self, size: (f32, f32)) -> f32 {
        (WIDE + 80.0) * self.scale / size.0.max(1.0)
    }

    pub(super) fn stadium(&mut self, p: &mut P, l: &League, c: u8, keys: bool) {
        let g = l.ground(c);
        let tab = (self.sub() as usize).min(TABS.len() - 1);
        let (x, y, w, h) = (40.0, 40.0, WIDE, p.h - 52.0 - 80.0);
        p.panel(x, y, w, h);
        // (Nothing behind it can be taken hold of.)
        p.place(Do::Idle, x, y, w, h);
        let (x, w) = (x + 24.0, w - 48.0);
        p.fit(Face::Big, 34.0, &format!("{} STADIUM", name(c)), x, y + 38.0, w - 60.0, BONE);
        let first = Ground::first(c, l.seed);
        p.reset(Do::Reset, x + w - 42.0, y + 18.0, 42.0, self.sure == Some(Do::Reset), g != first);
        let list: Vec<(&str, Do)> = TABS.iter().enumerate().map(|(i, t)| (*t, Do::Sub(i as u8))).collect();
        p.tabs(&list, tab, x, y + 74.0, 38.0, 12.0);
        p.rule(x, y + 112.0, w);
        let mut at = y + 138.0;
        let lay = |l: Lay| Do::Lay(l);
        match tab {
            0 => {
                at = chips(p, "SURFACE", &[(lay(Lay::Real(false)), "TURF".into(), !g.real), (lay(Lay::Real(true)), "REAL GRASS".into(), g.real)], x, at, w, 2);
                let all: Vec<_> = (0..PATTERNS as u8).map(|k| (lay(Lay::Cut(k)), ground::pattern(k).to_string(), g.cut == k)).collect();
                at = chips(p, "PATTERN", &all, x, at, w, 3);
                p.head("FIELD COLOR", x, at, w);
                let one = (w + 8.0) / 5.0 - 8.0;
                for (i, (word, two)) in GREENS.iter().enumerate() {
                    let (bx, by) = (x + (i % 5) as f32 * (one + 8.0), at + 20.0 + (i / 5) as f32 * 42.0);
                    let lit = p.place(lay(Lay::Greens(i as u8)), bx, by, one, 34.0);
                    (0..4).for_each(|k| p.rect(bx + k as f32 * one * 0.25, by, one * 0.25 + 0.5, 34.0, two[k % 2], 1.0));
                    p.center(Face::Bold, 11.0, word, bx + one * 0.5, by + 17.0, on(two[1]));
                    if lit || g.greens == *two {
                        p.frame(bx, by, one, 34.0, 3.0, if g.greens == *two { LIT } else { BONE });
                    }
                }
                at += 124.0;
            }
            1 => {
                at = chips(p, "NUMBERS ON THE FIELD", &[(lay(Lay::Numbers(true)), "ON".into(), g.numbers), (lay(Lay::Numbers(false)), "OFF".into(), !g.numbers)], x, at, w, 2);
                if g.numbers {
                    let all: Vec<_> = (0..marks::LETTERS as u8).map(|k| (lay(Lay::Style(k)), marks::lettering(k as usize).to_string(), g.style == k)).collect();
                    at = chips(p, "STYLE", &all, x, at, w, 5);
                    at = chips(p, "ARROWS TO THE NEAR GOAL LINE", &[(lay(Lay::Arrows(true)), "ON".into(), g.arrows), (lay(Lay::Arrows(false)), "OFF".into(), !g.arrows)], x, at, w, 2);
                }
            }
            2 => {
                let now = match g.mid { Mid::Nothing => 0, Mid::Logo => 1, Mid::Letters => 2, Mid::Picture(_) => 3 };
                let all: Vec<_> = ["NOTHING", "TEAM LOGO", "TEAM LETTERS", "A PICTURE"].into_iter().enumerate().map(|(k, t)| (lay(Lay::Mid(k as u8)), t.to_string(), now == k)).collect();
                at = chips(p, "IN THE MIDDLE OF THE FIELD", &all, x, at, w, 4);
                if now != 0 {
                    let all: Vec<_> = ["SMALL", "MEDIUM", "LARGE"].into_iter().enumerate().map(|(k, t)| (lay(Lay::Large(k as u8)), t.to_string(), g.large as usize == k)).collect();
                    at = chips(p, "SIZE", &all, x, at, w, 3);
                }
                if let Mid::Picture(own) = &g.mid {
                    self.choose(p, c, own, false, x, at, w, y + h - at - 20.0);
                }
            }
            3 => {
                let z = &g.zone;
                let now = match z.says { Says::Nothing => 0, Says::Name => 1, Says::Town => 2, Says::Letters => 3, Says::Words(_) => 4, Says::Design(_) => 5 };
                let all: Vec<_> = ["NOTHING", "TEAM NAME", "CITY", "TEAM LETTERS", "OWN TEXT", "OWN DESIGN"].into_iter().enumerate().map(|(k, t)| (lay(Lay::Says(k as u8)), t.to_string(), now == k)).collect();
                at = chips(p, "IN THE END ZONES", &all, x, at, w, 3);
                if let Says::Words(t) = &z.says {
                    self.field(p, WORDS, t, x, at - 8.0, w, 42.0);
                    at += 54.0;
                }
                at = chips(p, "THE TWO END ZONES ARE", &[(lay(Lay::Mirrored(true)), "MIRRORED".into(), z.mirrored), (lay(Lay::Mirrored(false)), "NOT MIRRORED".into(), !z.mirrored)], x, at, w, 2);
                if let Says::Design(own) = &z.says {
                    self.choose(p, c, own, true, x, at, w, 196.0);
                    at += 206.0;
                } else {
                    if (1..5).contains(&now) {
                        let all: Vec<_> = (0..marks::LETTERS as u8).map(|k| (lay(Lay::Letters(k)), marks::lettering(k as usize).to_string(), z.style == k)).collect();
                        at = chips(p, "LETTERS", &all, x, at, w, 5);
                    }
                    at = chips(p, "LOGOS ON BOTH SIDES", &[(lay(Lay::Logos(true)), "ON".into(), z.logos), (lay(Lay::Logos(false)), "OFF".into(), !z.logos)], x, at, w, 2);
                }
                let all: Vec<_> = FILLS.iter().enumerate().map(|(k, t)| (lay(Lay::Fill(k as u8)), t.to_string(), z.fill as usize == k)).collect();
                at = chips(p, "BACKGROUND", &all, x, at, w, 4);
            }
            _ => {
                let s = ["WALLS, SEATS AND GOAL POSTS HAVE THE TEAM'S COLORS", "UNTIL YOU CHOOSE OTHER ONES."];
                for (i, t) in s.iter().enumerate() {
                    p.t(Face::Mono, 11.0, t, x, at + i as f32 * 20.0, DIM);
                }
                at += 62.0;
            }
        }
        // What of it is painted, and with what.
        let wells = WELLS[tab];
        if !wells.is_empty() && (tab != 1 || g.numbers) {
            let has = colors(&g, c, tab);
            let own = (self.wardrobe.slot as usize).min(wells.len() - 1);
            p.head("COLORS", x, at, w);
            let one = (w + 8.0) / wells.len() as f32 - 8.0;
            for (i, (word, ink)) in wells.iter().zip(has).enumerate() {
                let bx = x + i as f32 * (one + 8.0);
                let lit = p.place(Do::Slot(i as u8), bx, at + 20.0, one, 44.0);
                p.rect(bx, at + 20.0, one, 44.0, ink, 1.0);
                p.fit(Face::Bold, 12.0, word, bx + 10.0, at + 42.0, one - 20.0, on(ink));
                p.frame(bx, at + 20.0, one, 44.0, if i == own { 4.0 } else { 1.4 }, if i == own { LIT } else if lit { BONE } else { LINE });
            }
            at += 74.0;
            if chosen(&g, tab, own) {
                p.button(Do::Lay(Lay::Plain), "USE THE TEAM'S COLOR", x, at, w, 32.0, false);
                at += 42.0;
            }
            let left = y + h - at - 16.0;
            if left > 90.0 {
                self.inks(p, has_at(&g, c, tab, own), x, at, w, left.min(250.0));
            }
        }
        // At what time of the day.
        let (bx, by) = (p.w - 40.0 - 4.0 * 118.0, 40.0);
        for (i, (word, hour)) in HOURS.iter().enumerate() {
            let own = (self.yard.hour() - hour).abs() < 0.01;
            let lit = p.place(Do::Lay(Lay::Hour(i as u8)), bx + i as f32 * 118.0, by, 110.0, 38.0);
            p.rect(bx + i as f32 * 118.0, by, 110.0, 38.0, if lit { LIT } else if own { BONE } else { PANEL }, 1.0);
            p.center(Face::Bold, 13.0, word, bx + i as f32 * 118.0 + 55.0, by + 19.0, if lit || own { INK } else { BONE });
        }
        self.foot(p, keys, &[("DRAG", "TURN THE CAMERA"), ("WHEEL", "ZOOM")]);
        if !self.yard.fails() && (!self.yard.runs() || self.yard.since() < super::bay::LEAST + super::bay::GOES) {
            let t = if self.yard.runs() { self.yard.since() + super::bay::LEAST } else { 0.0 };
            self.card(p, c, name(c), "STADIUM", &["FIELD", "STANDS", "CROWD"], self.yard.done(), t);
        }
    }

    /// The pictures there are for that, and how to get another one.
    #[allow(clippy::too_many_arguments)]
    fn choose(&mut self, p: &mut P, c: u8, own: &str, zone: bool, x: f32, y: f32, w: f32, h: f32) {
        let all = self.pictures_for(zone);
        p.head(if zone { "DESIGN" } else { "PICTURE" }, x, y, w);
        let (bw, by) = ((w - 10.0) * 0.5, y + 20.0);
        if zone {
            p.button(Do::Open(Page::Maker(ZONES + c)), if own.ends_with(".svg") { "EDIT THIS DESIGN" } else { "DRAW A NEW DESIGN" }, x, by, bw, 38.0, true);
            p.button(Do::Import, "IMPORT A PICTURE", x + bw + 10.0, by, bw, 38.0, false);
        } else {
            p.button(Do::Import, "IMPORT A PICTURE", x, by, w, 38.0, true);
        }
        let (cw, ch, cols) = if zone { ((w - 16.0) / 3.0, 42.0, 3) } else { ((w - 40.0) / 6.0, (w - 40.0) / 6.0, 6) };
        let (y, h) = (by + 48.0, h - 68.0);
        let rows = (((h + 8.0) / (ch + 8.0)) as usize).max(1);
        let first = self.from(all.len().div_ceil(cols), rows) * cols;
        if all.is_empty() {
            p.t(Face::Mono, 11.0, if zone { "NO DESIGNS YET. 1920 BY 360 IS THE BEST SIZE FOR A PICTURE." } else { "NO PICTURES YET. YOU CAN DROP A PNG OR JPEG ON THE WINDOW." }, x, y + 14.0, DIM);
        }
        let two = [super::pages::color(c), super::pages::second(c)];
        for (i, n) in all.iter().enumerate().skip(first).take(rows * cols) {
            let j = i - first;
            let (cx, cy) = (x + (j % cols) as f32 * (cw + 8.0), y + (j / cols) as f32 * (ch + 8.0));
            let lit = p.place(Do::Lay(Lay::Picture(i as u16)), cx, cy, cw, ch);
            p.rect(cx, cy, cw, ch, if zone { two[0] } else { ROW }, 1.0);
            let (z, from) = (p.k, p.out.len());
            crate::kit::sign(p.out, &Sign::Picture(n.clone()), c, two, "", (cx + cw * 0.5) * z, (cy + ch * 0.5) * z, (cw * if zone { 1.10 } else { 0.94 }) * z);
            crate::kit::clip(p.out, from, [cx * z, cy * z, (cx + cw) * z, (cy + ch) * z]);
            if lit || n == own {
                p.frame(cx, cy, cw, ch, 3.0, if n == own { LIT } else { BONE });
            }
        }
        self.more_(p, all.len().div_ceil(cols), first / cols, rows, x + w + 6.0, y, rows as f32 * (ch + 8.0) - 8.0);
    }
    fn pictures_for(&self, zone: bool) -> Vec<String> {
        self.pictures.iter().filter(|n| n.starts_with(FILED) == zone).cloned().collect()
    }

    /// What is written there now.
    pub(super) fn words_there(&self) -> String {
        self.stadium_of().map_or(String::new(), |(_, g)| match g.zone.says { Says::Words(t) => t, _ => String::new() })
    }
    pub(super) fn words_go_there(&mut self, t: String) {
        self.grounds(|g| g.zone.says = Says::Words(t));
    }

    /// Something about it is different.
    fn grounds(&mut self, f: impl FnOnce(&mut Ground)) {
        let (Some((c, mut g)), Some(l)) = (self.stadium_of(), &mut self.l) else { return };
        f(&mut g);
        l.clubs[c as usize].ground = Some(g).filter(|g| *g != Ground::first(c, l.seed));
        ground::wears(l);
        self.touched();
    }

    pub(super) fn lays(&mut self, d: Do) -> Event {
        let tab = (self.sub() as usize).min(TABS.len() - 1);
        let slot = self.wardrobe.slot as usize;
        match d {
            Do::Slot(k) => self.wardrobe.slot = k,
            Do::Next(by) => self.yard.turns(by as f32 * std::f32::consts::FRAC_PI_4),
            Do::Reset => {
                if self.asked(d) {
                    if let (Page::Stadium(c), Some(l)) = (self.at, &mut self.l) {
                        l.clubs[c as usize].ground = None;
                        ground::wears(l);
                    }
                    self.touched();
                }
            }
            Do::Lay(k) => match k {
                Lay::Hour(k) => self.yard.dawns(HOURS[k as usize % HOURS.len()].1),
                Lay::Picture(i) => {
                    let zone = tab == 3;
                    if let Some(n) = self.pictures_for(zone).get(i as usize).cloned() {
                        self.grounds(|g| if zone { g.zone.says = Says::Design(n) } else { g.mid = Mid::Picture(n) });
                    }
                }
                _ => {
                    let first = |o: &Office, zone: bool| o.pictures_for(zone).first().cloned().unwrap_or_default();
                    let (any, drawn) = (first(self, false), first(self, true));
                    self.grounds(|g| match k {
                        Lay::Real(r) => {
                            // (Its greens go with it, unless somebody has chosen others.)
                            if g.greens == if g.real { ground::GRASS } else { ground::TURF } {
                                g.greens = if r { ground::GRASS } else { ground::TURF };
                            }
                            g.real = r;
                        }
                        Lay::Greens(k) => g.greens = GREENS[k as usize % GREENS.len()].1,
                        Lay::Cut(k) => g.cut = k,
                        Lay::Numbers(x) => g.numbers = x,
                        Lay::Style(k) => g.style = k,
                        Lay::Arrows(x) => g.arrows = x,
                        Lay::Mid(k) => g.mid = match k { 0 => Mid::Nothing, 1 => Mid::Logo, 2 => Mid::Letters, _ => Mid::Picture(any) },
                        Lay::Large(k) => g.large = k,
                        Lay::Fill(k) => g.zone.fill = k,
                        Lay::Says(k) => g.zone.says = match k { 0 => Says::Nothing, 1 => Says::Name, 2 => Says::Town, 3 => Says::Letters, 4 => Says::Words("YOUR TEXT".into()), _ => Says::Design(drawn) },
                        Lay::Letters(k) => g.zone.style = k,
                        Lay::Logos(x) => g.zone.logos = x,
                        Lay::Mirrored(x) => g.zone.mirrored = x,
                        Lay::Plain => if let Some(c) = own(g, tab, slot) { *c = None },
                        Lay::Hour(_) | Lay::Picture(_) => {}
                    });
                }
            },
            _ => {}
        }
        Event::Nothing
    }

    /// What is painted there just now has this colour.
    pub(super) fn paints_it(&mut self, ink: C) {
        let tab = (self.sub() as usize).min(TABS.len() - 1);
        let slot = (self.wardrobe.slot as usize).min(WELLS[tab].len().max(1) - 1);
        self.grounds(|g| match (tab, slot) {
            (0, 0 | 1) => g.greens[slot] = ink,
            (0, 2) => g.lines = ink,
            (0, _) => g.rim = ink,
            _ => if let Some(c) = own(g, tab, slot) { *c = Some(ink) },
        });
    }
    pub(super) fn painted_in(&self) -> C {
        let tab = (self.sub() as usize).min(TABS.len() - 1);
        self.stadium_of().map_or(LIT, |(c, g)| has_at(&g, c, tab, self.wardrobe.slot as usize))
    }

    /// A picture somebody has chosen somewhere, for the middle or the end zones.
    pub(super) fn brings_in(&mut self, file: &std::path::Path) {
        let zone = self.sub() == 3;
        match if zone { brand::imports_for_a_zone(file, FILED) } else { brand::imports(file) } {
            Ok(n) => {
                self.pictures = brand::pictures();
                self.sub.insert(Page::Stadium(0), if zone { 3 } else { 2 });
                self.grounds(|g| if zone { g.zone.says = Says::Design(n) } else { g.mid = Mid::Picture(n) });
                self.say(if zone { "PICTURE SET FOR THE END ZONES" } else { "PICTURE SET FOR MIDFIELD" });
            }
            Err(e) => self.say(e),
        }
    }
    /// The design somebody has drawn is in the end zones now.
    pub(super) fn drawn_there(&mut self, c: u8, n: String) {
        self.pictures = brand::pictures();
        if let Some(l) = &mut self.l {
            let mut g = l.ground(c);
            g.zone.says = Says::Design(n);
            l.clubs[c as usize].ground = Some(g);
            ground::wears(l);
        }
        self.touched();
        self.save();
    }
}

/// A heading and what there is to choose from below it; where it ends.
fn chips(p: &mut P, word: &str, all: &[(Do, String, bool)], x: f32, y: f32, w: f32, cols: usize) -> f32 {
    p.head(word, x, y, w);
    let one = (w + 8.0) / cols as f32 - 8.0;
    for (i, (d, word, own)) in all.iter().enumerate() {
        let (bx, by) = (x + (i % cols) as f32 * (one + 8.0), y + 20.0 + (i / cols) as f32 * 42.0);
        let lit = p.place(*d, bx, by, one, 34.0);
        p.rect(bx, by, one, 34.0, if lit { LIT } else if *own { BONE } else { ROW }, 1.0);
        let size = [12.5, 11.5, 10.5, 9.5, 8.5].into_iter().find(|s| p.wide(Face::Bold, *s, word) < one - 10.0).unwrap_or(8.0);
        p.center(Face::Bold, size, word, bx + one * 0.5, by + 17.0, if lit || *own { INK } else { BONE });
    }
    y + 20.0 + all.len().div_ceil(cols) as f32 * 42.0 + 20.0
}

/// The colour somebody chose for it, if that is one that can go back to the club's.
fn own(g: &mut Ground, tab: usize, k: usize) -> Option<&mut Option<C>> {
    match tab {
        1 => g.inks.get_mut(k),
        3 => g.zone.inks.get_mut(k),
        4 => g.accents.get_mut(k),
        _ => None,
    }
}
fn chosen(g: &Ground, tab: usize, k: usize) -> bool {
    own(&mut g.clone(), tab, k).is_some_and(|c| c.is_some())
}
fn colors(g: &Ground, c: u8, tab: usize) -> Vec<C> {
    match tab {
        0 => vec![g.greens[0], g.greens[1], g.lines, g.rim],
        1 => g.figures(c as usize).to_vec(),
        3 => g.zones(c as usize).to_vec(),
        4 => g.dress(c as usize).to_vec(),
        _ => Vec::new(),
    }
}
fn has_at(g: &Ground, c: u8, tab: usize, k: usize) -> C {
    let all = colors(g, c, tab);
    all.get(k.min(all.len().max(1) - 1)).copied().unwrap_or(LIT)
}
