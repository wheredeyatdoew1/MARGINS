//! Letters drawn as strokes with round ends, so that they are sharp at any size: made for this game.

use russet_render::UiShape;

/// A letter's strokes, on a grid 4 wide and 6 high (y down): points as digit pairs, a space
/// between strokes.
fn strokes(c: char) -> &'static str {
    match c {
        'A' => "0602204246 0444",
        'B' => "00063645443303 0030414233",
        'C' => "4130100105163645",
        'D' => "00062644422000",
        'E' => "40000646 0333",
        'F' => "400006 0333",
        'G' => "41301001051636454323",
        'H' => "0006 4046 0343",
        'I' => "2026",
        'J' => "4045361605",
        'K' => "0006 4003 1346",
        'L' => "000646",
        'M' => "0600234046",
        'N' => "06004640",
        'O' => "100105163645413010",
        'P' => "06003041423303",
        'Q' => "100105163645413010 2546",
        'R' => "06003041423303 2346",
        'S' => "413010010213334445361605",
        'T' => "0040 2026",
        'U' => "000516364540",
        'V' => "002640",
        'W' => "0016233640",
        'X' => "0046 4006",
        'Y' => "002340 2326",
        'Z' => "00400646",
        '0' => "100105163645413010",
        '1' => "112026",
        '2' => "01103041420646",
        '3' => "01103041423323 334445361605",
        '4' => "36300444",
        '5' => "400002324345361605",
        '6' => "413010010516364544331304",
        '7' => "004016",
        '8' => "103041423313020110 1304051636454433",
        '9' => "051636454130100102133342",
        '+' => "2125 0343",
        '-' => "0343",
        '/' => "0640",
        '.' => "1616",
        ',' => "1607",
        '\'' => "2021",
        _ => "",
    }
}

/// How wide `text` is at `size` (the height of a letter).
pub fn width(text: &str, size: f32) -> f32 {
    let u = size / 6.0;
    text.chars().map(|c| advance(c) * u).sum::<f32>() - 1.9 * u
}

fn advance(c: char) -> f32 {
    match c {
        ' ' => 3.6,
        'I' | '.' | ',' | '\'' => 4.0,
        _ => 5.9,
    }
}

/// Writes `text` with its top left corner at (x, y).
pub fn write(out: &mut Vec<UiShape>, text: &str, x: f32, y: f32, size: f32, thick: f32, rgba: [u8; 4]) {
    let u = size / 6.0;
    let mut x = x;
    for c in text.chars() {
        let off = if advance(c) == 4.0 { -1.0 } else { 0.0 };
        for s in strokes(c).split(' ') {
            let p: Vec<[f32; 2]> = s.as_bytes().as_chunks::<2>().0.iter().map(|d| [x + ((d[0] - b'0') as f32 + off) * u, y + (d[1] - b'0') as f32 * u]).collect();
            out.extend(p.windows(2).map(|w| UiShape::line(w[0], w[1], thick, rgba)));
        }
        x += advance(c) * u;
    }
}
