//! Letters made of dots, five across and seven down, each dot by itself: what is certain stands in
//! rows, what isn't has dots that lose their places.

use russet_render::UiShape;

/// The columns of a letter from the left, two hex digits each, the top dot in the lowest bit.
fn columns(c: char) -> Option<u64> {
    Some(match c {
        'A' => 0x7E1111117E,
        'B' => 0x7F49494936,
        'C' => 0x3E41414122,
        'D' => 0x7F4141221C,
        'E' => 0x7F49494941,
        'F' => 0x7F09090901,
        'G' => 0x3E4149497A,
        'H' => 0x7F0808087F,
        'I' => 0x00417F4100,
        'J' => 0x2040413F01,
        'K' => 0x7F08142241,
        'L' => 0x7F40404040,
        'M' => 0x7F020C027F,
        'N' => 0x7F0408107F,
        'O' => 0x3E4141413E,
        'P' => 0x7F09090906,
        'Q' => 0x3E4151215E,
        'R' => 0x7F09192946,
        'S' => 0x4649494931,
        'T' => 0x01017F0101,
        'U' => 0x3F4040403F,
        'V' => 0x1F2040201F,
        'W' => 0x3F4038403F,
        'X' => 0x6314081463,
        'Y' => 0x0708700807,
        'Z' => 0x6151494543,
        '0' => 0x3E4141413E,
        '1' => 0x00427F4000,
        '2' => 0x4261514946,
        '3' => 0x2141454B31,
        '4' => 0x1814127F10,
        '5' => 0x2745454539,
        '6' => 0x3C4A494930,
        '7' => 0x0171090503,
        '8' => 0x3649494936,
        '9' => 0x064949291E,
        '+' => 0x08083E0808,
        '-' => 0x0808080808,
        '/' => 0x2010080402,
        '.' => 0x0060600000,
        ',' => 0x0050300000,
        '%' => 0x2313086462,
        '[' => 0x007F414100,
        ']' => 0x0041417F00,
        '\'' => 0x0005030000,
        ':' => 0x0000140000,
        _ => return None,
    })
}

/// From one dot to the next, in letters `size` high.
pub fn pitch(size: f32) -> f32 {
    size / 6.0
}

fn advance(c: char) -> f32 {
    if columns(c).is_some() { 6.0 } else { 3.0 }
}

/// How wide `text` is at `size` (the height of a letter).
pub fn width(text: &str, size: f32) -> f32 {
    (text.chars().map(advance).sum::<f32>() - 2.0).max(0.0) * pitch(size)
}

/// Writes `text` with its top left dot at (x, y).
pub fn write(out: &mut Vec<UiShape>, text: &str, x: f32, y: f32, size: f32, rgba: [u8; 4]) {
    scatter(out, text, x, y, size, rgba, 0.0, 0.0);
}

/// The same with dots that drift round their places, up to `loose` pixels away, as time `t` goes on.
#[allow(clippy::too_many_arguments)]
pub fn scatter(out: &mut Vec<UiShape>, text: &str, x: f32, y: f32, size: f32, rgba: [u8; 4], loose: f32, t: f32) {
    let p = pitch(size);
    let (mut at, mut n) = (x, 0u32);
    for c in text.chars() {
        let bits = columns(c).unwrap_or(0);
        for i in 0..5 {
            let column = bits >> (8 * (4 - i)) & 0xFF;
            for j in (0..7).filter(|j| column >> j & 1 == 1) {
                // (Each has a way and a pace of its own; some hardly leave.)
                let a = n as f32 * 2.4 + t * (1.7 + (n % 5) as f32 * 0.5);
                let far = loose * (n * 37 % 11) as f32 / 11.0;
                dot(out, [at + i as f32 * p + a.cos() * far, y + j as f32 * p + (a * 1.3).sin() * far], p * 0.88, rgba);
                n += 1;
            }
        }
        at += advance(c) * p;
    }
}

/// One dot, `wide` across.
pub fn dot(out: &mut Vec<UiShape>, at: [f32; 2], wide: f32, rgba: [u8; 4]) {
    out.push(UiShape::line(at, at, wide, rgba));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_stay_in_rows_until_they_are_loose() {
        let (mut still, mut wild) = (Vec::new(), Vec::new());
        write(&mut still, "88", 0.0, 0.0, 60.0, [255; 4]);
        scatter(&mut wild, "88", 0.0, 0.0, 60.0, [255; 4], 20.0, 3.0);
        assert_eq!(still.len(), wild.len());
        assert!(still.iter().all(|s| s.at.iter().all(|x| (x / 10.0).fract() == 0.0)));
        assert!(still.iter().all(|s| s.at[0] <= width("88", 60.0) && s.at[1] <= 60.0));
        let far = still.iter().zip(&wild).map(|(a, b)| (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1])).fold(0.0f32, f32::max);
        assert!((10.0..29.0).contains(&far), "{far}");
    }
}
