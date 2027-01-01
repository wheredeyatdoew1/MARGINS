//! Playbooks. Every play there is has a number: first those with a formation of the usual ones ([`eleven::PLAYS`]), then
//! those that come drawn with the game (`plays/plays.txt`), then whatever somebody has drawn themselves. A book is a list
//! of them, and each club plays out of one.

use crate::design::{self, Design};
use crate::eleven::{self, Call};
use crate::play::Play;
use crate::seven;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};

pub struct Book {
    pub name: &'static str,
    /// What it is, in a few words.
    pub about: &'static str,
    /// Which plays, by number.
    pub plays: Vec<u32>,
    /// Somebody put it together themselves.
    pub own: bool,
}

/// Those that come with the game. The first book is the plays with the usual formations.
static GIVEN: LazyLock<(Vec<Call>, Vec<Book>)> = LazyLock::new(|| {
    let (mut plays, mut books) = (Vec::new(), Vec::new());
    let n = eleven::PLAYS.len() as u32;
    books.push(Book { name: "CLASSIC", about: "A bit of everything", plays: (0..n).collect(), own: false });
    let mut by: HashMap<String, u32> = eleven::PLAYS.iter().enumerate().map(|(k, c)| (c.name.to_string(), k as u32)).collect();
    for l in include_str!("../plays/plays.txt").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(l) = l.strip_prefix("BOOK ") {
            let mut part = l.splitn(3, '|').map(str::trim);
            let (name, about, list) = (part.next().unwrap_or(""), part.next().unwrap_or(""), part.next().unwrap_or(""));
            let plays = list.split(';').filter_map(|t| by.get(t.trim()).copied()).collect();
            books.push(Book { name, about, plays, own: false });
        } else if let Ok(d) = design::read(l) {
            by.insert(d.name.clone(), n + plays.len() as u32);
            plays.push(d.call());
        }
    }
    (plays, books)
});

/// What somebody drew and put together since the game runs. Nothing ever goes from here: whoever plays one just now goes
/// on with it, however often it is changed.
#[derive(Default)]
struct Own {
    plays: Vec<&'static Call>,
    books: Vec<&'static Book>,
    /// Books somebody threw away: whoever plays out of one goes on with it, and nobody finds it any more.
    gone: Vec<String>,
}
static OWN: RwLock<Own> = RwLock::new(Own { plays: Vec::new(), books: Vec::new(), gone: Vec::new() });
fn own<T>(f: impl FnOnce(&Own) -> T) -> T {
    f(&OWN.read().unwrap_or_else(|e| e.into_inner()))
}

/// How many plays come with the game.
pub fn given() -> u32 {
    (eleven::PLAYS.len() + GIVEN.0.len()) as u32
}

/// The play with this number.
pub fn play(k: u32) -> &'static Call {
    let n = eleven::PLAYS.len();
    if let Some(c) = eleven::PLAYS.get(k as usize) {
        return c;
    }
    if let Some(c) = GIVEN.0.get(k as usize - n) {
        return c;
    }
    own(|o| o.plays.get((k - given()) as usize).copied()).unwrap_or(&eleven::PLAYS[k as usize % n])
}
/// The newest one that is called that.
pub fn named(name: &str) -> Option<u32> {
    let own = own(|o| o.plays.iter().rposition(|c| c.name == name)).map(|k| given() + k as u32);
    own.or_else(|| (0..given()).find(|k| play(*k).name == name))
}

/// The book with this number: the first ones come with the game.
pub fn book(k: u32) -> &'static Book {
    let n = GIVEN.1.len();
    GIVEN.1.get(k as usize).or_else(|| own(|o| o.books.get(k as usize - n).copied())).unwrap_or(&GIVEN.1[0])
}
/// How many come with the game.
pub fn usual() -> u32 {
    GIVEN.1.len() as u32
}
/// All there are now, each once: of one's own that were changed only the newest.
pub fn list() -> Vec<u32> {
    let n = usual() + own(|o| o.books.len()) as u32;
    (0..n).filter(|k| !book(*k).name.starts_with('~') && find(book(*k).name) == Some(*k)).collect()
}
/// Everything of one's own since the game runs, in its order, so that somebody else can count it the same way (the log).
pub fn kept() -> Kept {
    own(|o| Kept {
        plays: o.plays.iter().filter_map(|c| c.design.cloned()).collect(),
        books: o.books.iter().map(|b| List { name: b.name.into(), about: b.about.into(), plays: b.plays.iter().map(|k| play(*k).name.to_string()).collect() }).collect(),
        quick: None,
    })
}
pub fn find(name: &str) -> Option<u32> {
    let own = own(|o| o.books.iter().rposition(|b| b.name == name && !o.gone.iter().any(|g| g == name))).map(|k| usual() + k as u32);
    own.or_else(|| GIVEN.1.iter().position(|b| b.name == name).map(|k| k as u32))
}

/// What a book is for, like what coaches like ([`crate::cast`]): to throw, to throw far, to try something.
const FOR: [(&str, [f32; 3]); 8] = [
    ("PRO STYLE", [0.50, 0.50, 0.40]), ("SPREAD AIR", [0.85, 0.66, 0.55]), ("GROUND AND POUND", [0.14, 0.34, 0.34]), ("OPTION", [0.24, 0.40, 0.72]),
    ("QUICK GAME", [0.74, 0.16, 0.42]), ("DEEP SHOTS", [0.62, 0.90, 0.64]), ("MOTION", [0.42, 0.30, 0.62]), ("MAD SCIENCE", [0.55, 0.62, 0.98]),
];
/// The book that suits whoever calls the plays. `n`: a number of their own, for those between two of them.
pub fn suits(l: &crate::cast::Likes, n: u32) -> u32 {
    use crate::cast::{BOLD, DEEP, HEAD_BOLD, HEAD_DEEP, HEAD_PASS, LETS, PASS};
    // (The head coach has as much of a say as they don't leave to others.)
    let of = |own: usize, head: usize| { let u = 0.25 + 0.5 * (1.0 - l[LETS]); l[own] * (1.0 - u) + l[head] * u };
    let want = [of(PASS, HEAD_PASS), of(DEEP, HEAD_DEEP), of(BOLD, HEAD_BOLD)];
    let far = |k: usize| {
        let own = (n.wrapping_mul(0x9e37_79b1) ^ (k as u32).wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35) >> 24;
        want.iter().zip(FOR[k].1).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() + 0.05 * own as f32 / 255.0
    };
    (0..FOR.len()).min_by(|a, b| far(*a).total_cmp(&far(*b))).and_then(|k| find(FOR[k].0)).unwrap_or(0)
}
/// What a club plays out of in a quick match.
pub fn usually(club: u32) -> u32 {
    find(FOR[(club.wrapping_mul(0x9e37_79b1) >> 27) as usize % FOR.len()].0).unwrap_or(0)
}

/// The book of one of the two clubs of a match.
pub fn of(p: &Play, club: u32) -> &'static Book {
    book(p.books[club.min(1) as usize])
}

// ---- What can be called, counted from 0: what is in the book of whoever has the ball.

pub fn many(p: &Play) -> u32 {
    if p.eleven == 0 { seven::PLAYS.len() as u32 } else { of(p, p.club).plays.len() as u32 }
}
/// Which of them is called now.
pub fn place(p: &Play) -> u32 {
    if p.eleven == 0 {
        return p.call % seven::PLAYS.len() as u32;
    }
    of(p, p.club).plays.iter().position(|k| *k == p.call).unwrap_or(0) as u32
}
/// And the other way round: the number of the `k`th of them.
pub fn nth(p: &Play, k: u32) -> u32 {
    if p.eleven == 0 {
        return k % seven::PLAYS.len() as u32;
    }
    let b = &of(p, p.club).plays;
    b[k as usize % b.len()]
}
/// So many further on, and round again.
pub fn on(p: &Play, by: i32) -> u32 {
    if by == 0 { p.call } else { nth(p, (place(p) as i32 + by).rem_euclid(many(p) as i32) as u32) }
}

// ---- One's own.

/// What is kept of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    #[serde(default)]
    pub plays: Vec<Design>,
    #[serde(default)]
    pub books: Vec<List>,
    /// Out of which one somebody plays their quick matches (none: whichever suits the club).
    #[serde(default)]
    pub quick: Option<String>,
}
/// A book: its plays by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct List {
    pub name: String,
    #[serde(default)]
    pub about: String,
    pub plays: Vec<String>,
}
/// So many plays one book can have, and so many of one's own there can be.
pub const MOST: usize = 200;

/// Where else it is kept, for whoever only tries this out.
pub static PLACE: RwLock<Option<PathBuf>> = RwLock::new(None);

pub fn file() -> Option<PathBuf> {
    if let Some(p) = PLACE.read().unwrap_or_else(|e| e.into_inner()).clone() {
        return Some(p);
    }
    russet_core::cache::folder().map(|f| f.with_file_name("margins-playbooks.json"))
}

/// Nobody finds the book with this name any more.
pub fn drops(name: &str) {
    OWN.write().unwrap_or_else(|e| e.into_inner()).gone.push(name.into());
}

/// Puts what was kept among the others. Of what can't be played there is nothing to see but in the list of it.
pub fn takes(k: &Kept) {
    let plays: Vec<&'static Call> = k.plays.iter().filter(|d| d.wrong().is_none()).map(|d| {
        // (As it was: the same one.)
        let same = own(|o| o.plays.iter().rfind(|c| c.design == Some(d)).copied());
        same.unwrap_or_else(|| Box::leak(Box::new(d.clone().call())))
    }).collect();
    {
        let mut o = OWN.write().unwrap_or_else(|e| e.into_inner());
        o.gone.retain(|g| !k.books.iter().any(|b| b.name == *g));
        for c in plays {
            if !o.plays.iter().any(|x| std::ptr::eq(*x, c)) {
                o.plays.push(c);
            }
        }
    }
    for b in &k.books {
        let mut plays: Vec<u32> = b.plays.iter().filter_map(|n| named(n)).collect();
        plays.truncate(MOST);
        if plays.is_empty() {
            continue;
        }
        let same = find(&b.name).map(book).is_some_and(|x| x.own && x.plays == plays && x.about == b.about);
        if !same {
            let new: &'static Book = Box::leak(Box::new(Book { name: b.name.clone().leak(), about: b.about.clone().leak(), plays, own: true }));
            OWN.write().unwrap_or_else(|e| e.into_inner()).books.push(new);
        }
    }
}

/// What is on this computer.
pub fn load() -> Kept {
    file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
pub fn save(k: &Kept) -> Result<(), String> {
    let f = file().ok_or("THE PLAYBOOK FOLDER IS MISSING")?;
    let _ = f.parent().map(std::fs::create_dir_all);
    // (Written beside it first: nothing is lost if the power goes.)
    let new = f.with_extension("new");
    std::fs::write(&new, serde_json::to_string_pretty(k).map_err(|e| e.to_string())?).and_then(|_| std::fs::rename(&new, &f)).map_err(|e| e.to_string().to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of the file is a play that can be played, every book has what it says it has, and no two are called the
    /// same.
    #[test]
    fn what_comes_with_the_game_can_be_played() {
        let lines = || include_str!("../plays/plays.txt").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let bad: Vec<String> = lines().filter(|l| !l.starts_with("BOOK ")).filter_map(|l| design::read(l).err()).collect();
        assert!(bad.is_empty(), "{bad:#?}");
        let mut names: Vec<&str> = (0..given()).map(|k| play(k).name).collect();
        assert_eq!(names.len(), eleven::PLAYS.len() + lines().filter(|l| !l.starts_with("BOOK ")).count());
        names.sort();
        names.windows(2).for_each(|w| assert!(w[0] != w[1], "{} twice", w[0]));
        for l in lines().filter_map(|l| l.strip_prefix("BOOK ")) {
            let mut part = l.splitn(3, '|').map(str::trim);
            let b = book(find(part.next().unwrap()).unwrap());
            let list: Vec<&str> = part.nth(1).unwrap().split(';').map(str::trim).collect();
            let has: Vec<&str> = b.plays.iter().map(|k| play(*k).name).collect();
            assert_eq!(list, has, "{}", b.name);
            // (Something for every down.)
            let kinds: Vec<_> = b.plays.iter().map(|k| play(*k).kind).collect();
            assert!(kinds.iter().filter(|k| **k == eleven::Kind::Run).count() >= 4 && kinds.iter().filter(|k| **k == eleven::Kind::Pass).count() >= 4, "{}", b.name);
        }
        let used = |k: u32| (0..usual()).any(|b| book(b).plays.contains(&k));
        let idle: Vec<&str> = (0..given()).filter(|k| !used(*k)).map(|k| play(k).name).collect();
        assert!(idle.is_empty(), "in no book: {idle:?}");
    }

    /// What somebody draws gets a number, keeps it while it stays as it is, and goes into their books by name.
    #[test]
    fn ones_own_plays_go_into_ones_own_books() {
        let mut d = design::read("TEST SWEEP | GUN SPREAD | C>QB; QB hands; RB runs | RB way -4 5, 2 7").unwrap();
        let mut k = Kept { plays: vec![d.clone()], books: vec![List { name: "TEST BOOK".into(), about: String::new(), plays: vec!["TEST SWEEP".into(), "FOUR VERTS".into(), "NOT THERE".into()] }], quick: None };
        takes(&k);
        let (was, b) = (named("TEST SWEEP").unwrap(), find("TEST BOOK").unwrap());
        assert!(was >= given() && b >= usual() && book(b).plays.len() == 2 && play(was).name == "TEST SWEEP");
        takes(&k);
        assert_eq!((named("TEST SWEEP"), find("TEST BOOK")), (Some(was), Some(b)));
        d.men[4].way[0][1] = 6.0;
        k.plays[0] = d.clone();
        takes(&k);
        let now = named("TEST SWEEP").unwrap();
        assert!(now > was && play(was).design.unwrap().men[4].way[0][1] == 5.0 && play(now).design == Some(&d) && book(find("TEST BOOK").unwrap()).plays[0] == now);
        let text = serde_json::to_string(&k).unwrap();
        assert_eq!(serde_json::from_str::<Kept>(&text).unwrap(), k);
    }

    /// Coaches of every kind find a book, and not all of them the same.
    #[test]
    fn everybody_has_a_book() {
        let mut seen = std::collections::HashSet::new();
        for k in 0..400u32 {
            let die = |i: u32| ((k * 31 + i * 17 + 7).wrapping_mul(0x9e37_79b1) >> 24) as f32 / 255.0;
            let l: crate::cast::Likes = std::array::from_fn(|i| 0.1 + 0.8 * die(i as u32));
            seen.insert(suits(&l, k));
            assert!(book(usually(k)).plays.len() > 20);
        }
        assert!(seen.len() >= 6 && !seen.contains(&0), "{seen:?}");
        let mut runs = crate::cast::ANYBODY;
        (runs[crate::cast::PASS], runs[crate::cast::HEAD_PASS], runs[crate::cast::DEEP], runs[crate::cast::HEAD_DEEP]) = (0.05, 0.05, 0.3, 0.3);
        assert!(matches!(book(suits(&runs, 3)).name, "GROUND AND POUND" | "OPTION"));
    }

    /// Every play of the usual ones can be drawn out, and is one that can be played then.
    #[test]
    fn the_usual_ones_can_be_drawn() {
        for (k, c) in eleven::PLAYS.iter().enumerate() {
            let d = Design::of(c, k as u32);
            assert_eq!(d.wrong(), None, "{}", c.name);
            assert_eq!(d.men.len(), 11);
        }
    }
}
