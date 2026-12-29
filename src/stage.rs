//! The clubs, and the field with any two of them on it: `scenes/field.ron` has seven each of the two of the
//! test match (from `tools/gen_field.py`), and everybody else is built for it here.

use crate::forge;
use std::path::Path;
use std::sync::{LazyLock, RwLock};

pub struct Club {
    pub id: String,
    pub town: String,
    pub name: String,
    /// What it is called on the board.
    pub short: String,
    pub color: [u8; 3],
    pub second: [u8; 3],
    pub dark: [u8; 3],
    /// Who they are, in a sentence or two.
    pub about: String,
}

/// As they were from the start.
static FIRSTS: LazyLock<Vec<Club>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../clubs/clubs.json")).unwrap_or_default();
    let list = v["clubs"].as_array().cloned().unwrap_or_default();
    let hex = |v: &serde_json::Value| {
        let n = v.as_str().and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok()).unwrap_or(0xffffff);
        [(n >> 16) as u8, (n >> 8) as u8, n as u8]
    };
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_uppercase();
    list.iter().map(|c| Club { id: c["id"].as_str().unwrap_or_default().into(), town: text(&c["town"]), name: text(&c["name"]), short: text(&c["short"]), color: hex(&c["colors"]["primary"]), second: hex(&c["colors"]["secondary"]), dark: hex(&c["colors"]["dark"]), about: c["about"].as_str().unwrap_or_default().into() }).collect()
});

/// All of them, in the order of `clubs/clubs.json`, called what they are called now ([`rename`]).
pub static CLUBS: Clubs = Clubs;
pub struct Clubs;

/// Those who are called something else just now.
static CALLED: RwLock<Vec<Option<&'static Club>>> = RwLock::new(Vec::new());

impl Clubs {
    pub fn len(&self) -> usize {
        FIRSTS.len()
    }
    pub fn is_empty(&self) -> bool {
        FIRSTS.is_empty()
    }
    pub fn get(&self, k: usize) -> Option<&'static Club> {
        let first = FIRSTS.get(k)?;
        Some(CALLED.read().ok().and_then(|c| c.get(k).copied().flatten()).unwrap_or(first))
    }
    pub fn iter(&self) -> impl Iterator<Item = &'static Club> {
        (0..self.len()).filter_map(|k| CLUBS.get(k))
    }
}
impl std::ops::Index<usize> for Clubs {
    type Output = Club;
    fn index(&self, k: usize) -> &Club {
        self.get(k).unwrap_or(&FIRSTS[k])
    }
}

/// What a club was called from the start.
pub fn first(club: usize) -> &'static Club {
    &FIRSTS[club]
}

/// From now on the clubs are called this: the town, the name and the letters of each (empty: as always).
pub fn rename(names: Vec<[String; 3]>) {
    let new = names.into_iter().zip(FIRSTS.iter()).map(|([town, name, short], c)| {
        (!(town.is_empty() && name.is_empty() && short.is_empty())).then(|| {
            let or = |a: String, b: &String| if a.is_empty() { b.clone() } else { a };
            // (It stays for good: somebody may still be reading it. A name is a few letters.)
            &*Box::leak(Box::new(Club { id: c.id.clone(), about: c.about.clone(), town: or(town, &c.town), name: or(name, &c.name), short: or(short, &c.short), ..*c }))
        })
    }).collect();
    if let Ok(mut c) = CALLED.write() {
        *c = new;
    }
}

/// So many clubs have drawn logos of their own; the others wear a crest ([`crate::logos`]).
pub const FILED: u32 = 8;

/// The two of the test match (`scenes/field.ron`).
pub const FIRST: [u32; 2] = [0, 6];

/// The club a robot plays for, by the name of its part: `home_kites_72`.
pub fn of(part: &str) -> Option<usize> {
    let id = part.split('_').nth(1)?;
    CLUBS.iter().position(|c| c.id == id)
}

/// Whose robot it is, whichever side it plays on: `kites_72`.
pub fn who(part: &str) -> &str {
    part.split_once('_').map_or(part, |x| x.1)
}

/// The field with other robots on it than those the clubs began with: the materials and the parts of each side, everything
/// called `home_..` or `away_..` already.
pub fn field_of(scenes: &Path, clubs: [u32; 2], mats: &str, parts: &str) -> Result<String, String> {
    let read = |p: std::path::PathBuf| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()));
    let text = read(scenes.join("field.ron"))?;
    let home = CLUBS.get(clubs[0] as usize).ok_or("no such club")?;
    let turf = match read(scenes.join("clubs").join(format!("{}.ron", home.id))) {
        Ok(own) => own.lines().next().unwrap_or("").trim_start_matches("== turf ").trim().to_string(),
        Err(_) => forge::text_of(home.color),
    };
    put(&text, mats, parts, &turf).ok_or("field.ron: no place for other clubs".into())
}

/// The text of the field with these two clubs on it, everybody each of them dresses; `scenes`: the folder it is in.
pub fn field(scenes: &Path, clubs: [u32; 2]) -> Result<String, String> {
    let (mut mats, mut parts) = (String::new(), String::new());
    for (side, k) in ["home", "away"].into_iter().zip(clubs) {
        let club = CLUBS.get(k as usize).ok_or("no such club")?;
        let paint = forge::Paint::club(k as usize, false);
        for (number, spec) in &forge::SQUADS[k as usize] {
            let (name, kit) = (format!("{side}_{}_{number}", club.id), forge::build(*spec));
            mats += &(forge::material(&name, &kit, &paint, *number) + "\n");
            parts += &(forge::player(&name, &kit) + "\n");
        }
    }
    field_of(scenes, clubs, &mats, &parts)
}

/// `text` with other robots between its marks, and the end zones in this color.
fn put(text: &str, mats: &str, parts: &str, turf: &str) -> Option<String> {
    const FROM: &str = "// (robots)\n";
    const TO: &str = "// (all)\n";
    let (a, rest) = text.split_once(FROM)?;
    let (_, rest) = rest.split_once(TO)?;
    let (b, rest) = rest.split_once(FROM)?;
    let (_, c) = rest.split_once(TO)?;
    // (The end zones' color is the first one after the stripes.)
    let i = b.find("name: \"turf\"")?;
    let j = i + b[i..].find(", smoothstep(")? - 7;
    let was = b.get(j..j + 7).filter(|s| s.starts_with('#'))?;
    let b = b.replacen(was, turf, 1);
    Some([a, mats, b.as_str(), parts, c].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_two_clubs_can_play() {
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        assert_eq!(CLUBS.len(), 32);
        crate::plug_in();
        // (Those on file, and those built on the spot.)
        for clubs in (0..4).map(|k| [k, k + 4]).chain([[8, 2], [5, 31]]) {
            let s = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &field(&scenes, clubs).unwrap()).unwrap();
            let app = russet_core::App::from_scene(s).unwrap();
            let parts = &app.world.resource::<russet_core::grunge::Parts>().0;
            for (side, c) in clubs.into_iter().enumerate() {
                let own: Vec<&str> = crate::play::squad(parts, side as u32).map(|i| parts[i].name.as_str()).collect();
                assert_eq!(own.len(), crate::wear::MOST);
                assert!(own.iter().all(|n| of(n) == Some(c as usize)), "{own:?}");
            }
        }
    }
}
