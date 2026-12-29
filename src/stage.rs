//! The clubs, and the field with any two of them on it: `scenes/field.ron` has the two of the test match, and
//! `scenes/clubs/` what the others have in place of them (both from `tools/gen_field.py`).

use crate::forge;
use std::path::Path;
use std::sync::LazyLock;

pub struct Club {
    pub id: String,
    pub town: String,
    pub name: String,
    /// What it is called on the board.
    pub short: String,
    pub color: [u8; 3],
    pub second: [u8; 3],
    pub dark: [u8; 3],
}

/// All of them, in the order of `clubs/clubs.json`.
pub static CLUBS: LazyLock<Vec<Club>> = LazyLock::new(|| {
    let v: serde_json::Value = serde_json::from_str(include_str!("../clubs/clubs.json")).unwrap_or_default();
    let list = v["clubs"].as_array().cloned().unwrap_or_default();
    let hex = |v: &serde_json::Value| {
        let n = v.as_str().and_then(|s| u32::from_str_radix(s.trim_start_matches('#'), 16).ok()).unwrap_or(0xffffff);
        [(n >> 16) as u8, (n >> 8) as u8, n as u8]
    };
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_uppercase();
    list.iter().map(|c| Club { id: c["id"].as_str().unwrap_or_default().into(), town: text(&c["town"]), name: text(&c["name"]), short: text(&c["short"]), color: hex(&c["colors"]["primary"]), second: hex(&c["colors"]["secondary"]), dark: hex(&c["colors"]["dark"]) }).collect()
});

/// So many clubs have their robots in files of their own (`scenes/clubs`).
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

/// The text of the field with these two clubs on it, eleven of each or seven, and four more on the bench; `scenes`: the folder it is in.
pub fn field(scenes: &Path, clubs: [u32; 2], eleven: bool) -> Result<String, String> {
    let read = |p: std::path::PathBuf| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()));
    let text = read(scenes.join("field.ron"))?;
    let mut mats = String::new();
    let mut parts = String::new();
    let mut turf = String::new();
    for (side, k) in ["home", "away"].into_iter().zip(clubs) {
        let club = CLUBS.get(k as usize).ok_or("no such club")?;
        if k >= FILED {
            // (Nobody has written these down: they are built now.)
            let paint = forge::Paint::club(k as usize, false);
            for (number, spec) in forge::SQUADS[k as usize].iter().enumerate().filter(|x| eleven || !(7..11).contains(&x.0)).map(|x| x.1) {
                let (name, kit) = (format!("{side}_{}_{number}", club.id), forge::build(*spec));
                mats += &(forge::material(&name, &kit, &paint, *number) + "\n");
                parts += &(forge::player(&name, &kit) + "\n");
            }
            if turf.is_empty() {
                turf = forge::text_of(club.color);
            }
            continue;
        }
        let own = read(scenes.join("clubs").join(format!("{}.ron", club.id)))?;
        let (head, rest) = own.split_once("== materials\n").ok_or("a club without materials")?;
        let (m, p) = rest.split_once("== parts\n").ok_or("a club without parts")?;
        let named = |s: &str| s.replace("SIDE_", &format!("{side}_"));
        mats += &named(m);
        parts += &named(p);
        for four in [eleven.then_some("more"), Some("bench")].into_iter().flatten() {
            let more = read(scenes.join("clubs").join(format!("{}_{four}.ron", club.id)))?;
            let (m, p) = more.strip_prefix("== materials\n").and_then(|x| x.split_once("== parts\n")).ok_or("a club without its other four")?;
            mats += &named(m);
            parts += &named(p);
        }
        if turf.is_empty() {
            turf = head.trim_start_matches("== turf ").trim().into();
        }
    }
    put(&text, &mats, &parts, &turf).ok_or("field.ron: no place for other clubs".into())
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
        // (Those on file, one of each and those built on the spot.)
        for clubs in (0..8).map(|k| [k, (k + 3) % 8]).chain([[8, 2], [5, 31], [14, 23], [27, 9]]) {
            let k = clubs[0];
            let s = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &field(&scenes, clubs, k % 2 == 1).unwrap()).unwrap();
            let app = russet_core::App::from_scene(s).unwrap();
            let parts = &app.world.resource::<russet_core::grunge::Parts>().0;
            for (side, c) in clubs.into_iter().enumerate() {
                let own: Vec<&str> = crate::play::squad(parts, side as u32).map(|i| parts[i].name.as_str()).collect();
                assert_eq!(own.len(), if k % 2 == 1 { 15 } else { 11 });
                assert!(own.iter().all(|n| of(n) == Some(c as usize)), "{own:?}");
            }
        }
    }
}
