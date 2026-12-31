//! The colours there are to choose from on every page: those the game comes with, and whatever somebody has mixed for
//! themselves. They are kept beside the settings, for all leagues.

use crate::kit::C;
use std::path::PathBuf;
use std::sync::Mutex;

/// What it comes with.
pub const FIRST: [C; 48] = {
    const fn h(x: u32) -> C {
        [(x >> 16) as u8, (x >> 8) as u8, x as u8]
    }
    [
        h(0xF4F1EA), h(0xC9CCD3), h(0x8D92A0), h(0x565B69), h(0x2E313C), h(0x15171E), h(0xE8DCC0), h(0xB79F74),
        h(0xF7B2B0), h(0xF0635A), h(0xD8262E), h(0x9A1524), h(0x5E0D1B), h(0xFFB37A), h(0xFF7F32), h(0xC75316),
        h(0xFFE58A), h(0xFFC629), h(0xD99A0B), h(0x8A5E0A), h(0xE4F59A), h(0xC8F236), h(0x8FBF1F), h(0x4F7313),
        h(0xA9E8BC), h(0x3FC46E), h(0x158A4B), h(0x0B4E2E), h(0x9FF0E4), h(0x2CC9BC), h(0x12857F), h(0x0B4A4C),
        h(0xAEDDF9), h(0x4FAEF0), h(0x1E73D2), h(0x153F8C), h(0xBCC4FA), h(0x6D74EE), h(0x3B34B8), h(0x221C66),
        h(0xDDBDF7), h(0xA866EA), h(0x6E2CB4), h(0x3F1668), h(0xF9B8E0), h(0xF05CB4), h(0xC01F83), h(0x6D1050),
    ]
};
/// No more than so many.
pub const MOST: usize = 160;

/// Tests that change it wait for each other.
#[cfg(test)]
pub static ALONE: Mutex<()> = Mutex::new(());

static NOW: Mutex<Option<Vec<C>>> = Mutex::new(None);

fn file() -> Option<PathBuf> {
    // (No test ever changes what somebody has.)
    if cfg!(test) { None } else { russet_core::cache::folder().map(|f| f.with_file_name("margins-colors.txt")) }
}

/// `#1A2B3C`, with or without its sign.
pub fn read(t: &str) -> Option<C> {
    let t = t.trim().trim_start_matches('#');
    let x = u32::from_str_radix(t, 16).ok().filter(|_| t.len() == 6)?;
    Some([(x >> 16) as u8, (x >> 8) as u8, x as u8])
}
pub fn hex(c: C) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn with<T>(f: impl FnOnce(&mut Vec<C>) -> T) -> T {
    let mut all = NOW.lock().unwrap_or_else(|e| e.into_inner());
    let list = all.get_or_insert_with(|| {
        let own: Vec<C> = file().and_then(|f| std::fs::read_to_string(f).ok()).map_or(Vec::new(), |t| t.lines().filter_map(read).take(MOST).collect());
        if own.is_empty() { FIRST.to_vec() } else { own }
    });
    f(list)
}
fn keep(list: &[C]) {
    if let Some(f) = file() {
        let t: String = list.iter().map(|c| hex(*c) + "\n").collect();
        if let Err(e) = std::fs::write(&f, t) {
            eprintln!("[margins] the colors can't be kept: {e}");
        }
    }
}

pub fn all() -> Vec<C> {
    with(|l| l.clone())
}
/// One more, at the end; whether there was room, and it wasn't there yet.
pub fn add(c: C) -> bool {
    with(|l| {
        let new = l.len() < MOST && !l.contains(&c);
        if new {
            l.push(c);
            keep(l);
        }
        new
    })
}
/// One less. (The last one stays: a palette with nothing in it is no palette.)
pub fn drop(k: usize) -> bool {
    with(|l| {
        let there = k < l.len() && l.len() > 1;
        if there {
            l.remove(k);
            keep(l);
        }
        there
    })
}
/// As it came.
pub fn resets() {
    with(|l| {
        *l = FIRST.to_vec();
        keep(l);
    })
}

/// A hue (0 to 1, once round), how much of it there is and how light it is, as a colour; and back.
pub fn mixed([h, s, v]: [f32; 3]) -> C {
    let f = |n: f32| {
        let k = (n + h.rem_euclid(1.0) * 6.0).rem_euclid(6.0);
        ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [f(5.0), f(3.0), f(1.0)]
}
pub fn apart(c: C) -> [f32; 3] {
    let [r, g, b] = c.map(|x| x as f32 / 255.0);
    let (v, m) = (r.max(g).max(b), r.min(g).min(b));
    let d = v - m;
    let h = if d <= 0.0 { 0.0 } else if v == r { ((g - b) / d).rem_euclid(6.0) } else if v == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 } / 6.0;
    [h, if v > 0.0 { d / v } else { 0.0 }, v]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is mixed can be taken apart again, what somebody adds is there afterwards, and what they delete is gone.
    #[test]
    fn a_palette_grows_and_shrinks() {
        let _alone = ALONE.lock();
        for c in FIRST.into_iter().chain([[0; 3], [255; 3], [1, 200, 3]]) {
            let b = mixed(apart(c));
            assert!(c.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1), "{c:?} came back as {b:?}");
            assert_eq!(read(&hex(c)), Some(c));
        }
        assert_eq!((read("12345"), read("zzzzzz"), read(" 0a0B0c ")), (None, None, Some([10, 11, 12])));
        assert_eq!(all().len(), 48);
        assert!(add([1, 2, 3]) && !add([1, 2, 3]) && all().len() == 49 && all()[48] == [1, 2, 3]);
        assert!(drop(0) && all()[0] == FIRST[1] && all().len() == 48 && !drop(48));
        while drop(0) {}
        assert_eq!(all().len(), 1);
        resets();
        assert_eq!(all(), FIRST);
    }
}
