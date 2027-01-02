//! What signs are made of: letters cut out of plate, plates to put them on, and shapes to put beside them. A club that has
//! no logo gets a crest of these ([`crest`]); whoever wants another one puts it together themselves ([`Mark`]) and it is
//! kept as an SVG file that any drawing program can open.

use crate::canvas::path;
use crate::forge::Rgb;
use crate::logos::{Layer, Logo};
use crate::trace::{Drawn, How};
use glam::Vec2;
use serde::{Deserialize, Serialize};

const fn p(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
type Ring = Vec<Vec2>;

// ---- Letters ----------------------------------------------------------------------------------------------------------

/// How letters are cut: their names, how wide they are to their height, how thick their strokes, how far they lean, how
/// large the cut corners are (to the height as well), and what goes through them.
struct Cut {
    name: &'static str,
    wide: f32,
    thick: f32,
    lean: f32,
    corner: f32,
    slit: Slit,
}
#[derive(Clone, Copy, PartialEq)]
enum Slit {
    None,
    /// Lines across, thinner from the foot up.
    Speed,
    /// One line that climbs.
    Split,
}
const CUTS: [Cut; 5] = [
    Cut { name: "PLATE", wide: 0.60, thick: 0.235, lean: 0.0, corner: 0.17, slit: Slit::None },
    Cut { name: "SPEED", wide: 0.66, thick: 0.225, lean: 0.24, corner: 0.15, slit: Slit::Speed },
    Cut { name: "WIDE", wide: 0.98, thick: 0.205, lean: 0.0, corner: 0.20, slit: Slit::None },
    Cut { name: "SPLIT", wide: 0.64, thick: 0.245, lean: 0.0, corner: 0.13, slit: Slit::Split },
    Cut { name: "TALL", wide: 0.42, thick: 0.150, lean: 0.0, corner: 0.11, slit: Slit::None },
];
pub const LETTERS: usize = CUTS.len();
pub fn lettering(style: usize) -> &'static str {
    CUTS[style % LETTERS].name
}

/// The strokes of a letter in a box of one by one, y down, and how wide it is to the others. A way that ends where it began
/// is closed.
fn strokes(c: char) -> Option<(&'static [&'static [[f32; 2]]], f32)> {
    Some(match c {
        'A' => (&[&[[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]], &[[0.0, 0.60], [1.0, 0.60]]], 1.0),
        'B' => (&[&[[0.0, 0.0], [0.92, 0.0], [0.92, 0.48], [0.0, 0.48], [0.0, 0.0]], &[[0.0, 0.48], [1.0, 0.48], [1.0, 1.0], [0.0, 1.0], [0.0, 0.48]]], 1.0),
        'C' => (&[&[[1.0, 0.24], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.76]]], 1.0),
        'D' => (&[&[[0.0, 0.0], [0.66, 0.0], [1.0, 0.24], [1.0, 0.76], [0.66, 1.0], [0.0, 1.0], [0.0, 0.0]]], 1.0),
        'E' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]], &[[0.0, 0.5], [0.84, 0.5]]], 0.94),
        'F' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 1.0]], &[[0.0, 0.52], [0.84, 0.52]]], 0.92),
        'G' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.56], [0.74, 0.56]]], 1.2),
        'H' => (&[&[[0.0, 0.0], [0.0, 1.0]], &[[1.0, 0.0], [1.0, 1.0]], &[[0.0, 0.5], [1.0, 0.5]]], 1.0),
        'I' => (&[&[[0.5, 0.0], [0.5, 1.0]]], 0.0),
        'J' => (&[&[[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.66]]], 0.94),
        'K' => (&[&[[0.0, 0.0], [0.0, 1.0]], &[[1.0, 0.0], [0.30, 0.50], [1.0, 1.0]], &[[0.0, 0.5], [0.36, 0.5]]], 1.0),
        'L' => (&[&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]]], 0.90),
        'M' => (&[&[[0.0, 1.0], [0.0, 0.0], [0.5, 0.56], [1.0, 0.0], [1.0, 1.0]]], 1.42),
        'N' => (&[&[[0.0, 1.0], [0.0, 0.0], [1.0, 1.0], [1.0, 0.0]]], 1.12),
        'O' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]]], 1.0),
        'P' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.56], [0.0, 0.56], [0.0, 0.0]], &[[0.0, 0.3], [0.0, 1.0]]], 1.0),
        'Q' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.84], [0.0, 0.84], [0.0, 0.0]], &[[0.62, 0.84], [0.62, 1.0]]], 1.06),
        'R' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.54], [0.0, 0.54], [0.0, 0.0]], &[[0.0, 0.3], [0.0, 1.0]], &[[0.56, 0.72], [1.0, 1.0]]], 1.0),
        'S' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 0.5], [1.0, 0.5], [1.0, 1.0], [0.0, 1.0]]], 1.0),
        'T' => (&[&[[0.0, 0.0], [1.0, 0.0]], &[[0.5, 0.0], [0.5, 1.0]]], 0.98),
        'U' => (&[&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]], 1.0),
        'V' => (&[&[[0.0, 0.0], [0.0, 0.42], [0.5, 1.0], [1.0, 0.42], [1.0, 0.0]]], 1.08),
        'W' => (&[&[[0.0, 0.0], [0.0, 1.0], [0.5, 0.46], [1.0, 1.0], [1.0, 0.0]]], 1.42),
        'X' => (&[&[[0.0, 0.0], [1.0, 1.0]], &[[1.0, 0.0], [0.0, 1.0]]], 1.08),
        'Y' => (&[&[[0.0, 0.0], [0.0, 0.5], [1.0, 0.5], [1.0, 0.0]], &[[0.5, 0.5], [0.5, 1.0]]], 1.0),
        'Z' => (&[&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]], 1.0),
        '0' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]], &[[0.5, 0.42], [0.5, 0.58]]], 1.0),
        '1' => (&[&[[0.1, 0.0], [0.5, 0.0], [0.5, 1.0]], &[[0.0, 1.0], [1.0, 1.0]]], 0.80),
        '2' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5], [0.0, 1.0], [1.0, 1.0]]], 1.0),
        '3' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], &[[0.22, 0.5], [1.0, 0.5]]], 1.0),
        '4' => (&[&[[0.0, 0.0], [0.0, 0.58], [1.0, 0.58]], &[[1.0, 0.0], [1.0, 1.0]]], 1.0),
        '5' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 0.46], [0.62, 0.46], [1.0, 0.70], [1.0, 1.0], [0.0, 1.0]]], 1.0),
        '6' => (&[&[[1.0, 0.0], [0.0, 0.0], [0.0, 0.5]], &[[0.0, 0.48], [1.0, 0.48], [1.0, 1.0], [0.0, 1.0], [0.0, 0.48]]], 1.0),
        '7' => (&[&[[0.0, 0.0], [1.0, 0.0], [0.36, 1.0]]], 1.0),
        '8' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]], &[[0.0, 0.5], [1.0, 0.5]]], 1.0),
        '9' => (&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 0.52], [0.0, 0.52], [0.0, 0.0]], &[[1.0, 0.5], [1.0, 1.0], [0.0, 1.0]]], 1.0),
        '&' => (&[&[[0.5, 0.18], [0.5, 0.82]], &[[0.0, 0.5], [1.0, 0.5]]], 0.8),
        '-' => (&[&[[0.0, 0.5], [1.0, 0.5]]], 0.5),
        '.' => (&[&[[0.5, 0.96], [0.5, 1.0]]], 0.0),
        '\'' => (&[&[[0.5, 0.0], [0.5, 0.14]]], 0.0),
        '!' => (&[&[[0.5, 0.0], [0.5, 0.56]], &[[0.5, 0.96], [0.5, 1.0]]], 0.0),
        ' ' => (&[], 0.45),
        _ => return None,
    })
}

/// A way as thick as `t` with sharp corners: its outline, and the one inside if it is closed.
fn stroke(way: &[Vec2], t: f32) -> Vec<Ring> {
    let closed = way.len() > 3 && way[0] == way[way.len() - 1];
    let way = if closed { &way[1..] } else { way };
    let n = way.len();
    let side = |s: f32| -> Ring {
        (0..n).map(|i| {
            let before = if i > 0 { Some(way[i - 1]) } else { closed.then(|| way[n - 1]) };
            let after = if i + 1 < n { Some(way[i + 1]) } else { closed.then(|| way[0]) };
            let d = |a: Option<Vec2>, b: Option<Vec2>| Some((b? - a?).normalize_or_zero());
            let (a, b) = (d(before, Some(way[i])), d(Some(way[i]), after));
            let (Some(a), Some(b)) = (a.or(b), b.or(a)) else { return way[i] };
            let (na, nb) = (p(-a.y, a.x), p(-b.y, b.x));
            let m = (na + nb).normalize_or(na);
            // (Its ends go on by half as much as it is thick; what is too much is cut off later.)
            let on = if closed { Vec2::ZERO } else if i == 0 { -b * t * 0.5 } else if i + 1 == n { a * t * 0.5 } else { Vec2::ZERO };
            way[i] + on + m * (s * t * 0.5 / m.dot(na).max(0.25))
        }).collect()
    };
    let (mut l, mut r) = (side(1.0), side(-1.0));
    if !closed {
        r.reverse();
        l.extend(r);
        return vec![turned(l, true)];
    }
    if area(&l).abs() < area(&r).abs() {
        std::mem::swap(&mut l, &mut r);
    }
    vec![turned(l, true), turned(r, false)]
}
fn area(r: &[Vec2]) -> f32 {
    (0..r.len()).map(|i| r[i].perp_dot(r[(i + 1) % r.len()])).sum::<f32>() * 0.5
}
/// The same way round as all others that are filled, or as all holes.
fn turned(mut r: Ring, filled: bool) -> Ring {
    if (area(&r) > 0.0) != filled {
        r.reverse();
    }
    r
}
/// What of it lies on that side of a line: where `way.dot(p) <= far`.
fn cut(r: &[Vec2], way: Vec2, far: f32) -> Ring {
    let mut out = Vec::with_capacity(r.len() + 2);
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        let (u, v) = (way.dot(a) - far, way.dot(b) - far);
        if u <= 0.0 {
            out.push(a);
        }
        if (u < 0.0 && v > 0.0) || (u > 0.0 && v < 0.0) {
            out.push(a.lerp(b, u / (u - v)));
        }
    }
    out
}

/// A word, its middle at (0, 0), one high: and how wide that is.
fn word(text: &str, style: usize) -> (Vec<Ring>, f32) {
    worded(text, style, false)
}
/// `solid`: without what is cut through them.
fn worded(text: &str, style: usize, solid: bool) -> (Vec<Ring>, f32) {
    let c = &CUTS[style % LETTERS];
    let mut out: Vec<Ring> = Vec::new();
    let mut x = 0.0;
    let gap = 0.075 + c.thick * 0.12;
    let text = text.to_uppercase();
    for (i, l) in text.chars().enumerate() {
        let (ways, w) = strokes(l).or_else(|| strokes(plain(l))).unwrap_or((&[&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]]], 1.0));
        let wide = if w == 0.0 { c.thick } else { (c.wide * w).max(if ways.is_empty() { 0.0 } else { c.thick * 2.2 }) };
        if i > 0 {
            x += gap;
        }
        let h = c.thick * 0.5;
        for way in ways {
            let way: Vec<Vec2> = way.iter().map(|q| p(h + q[0] * (wide - c.thick).max(0.0), h + q[1] * (1.0 - c.thick))).collect();
            for r in stroke(&way, c.thick) {
                // (All of it stays within the letter's box, whose corners are cut: two of them more than the others.)
                let (a, b) = (c.corner.min(wide * 0.42), (c.corner * 0.45).min(wide * 0.3));
                let mut r = cut(&cut(&cut(&cut(&r, Vec2::X, wide), -Vec2::X, 0.0), Vec2::Y, 1.0), -Vec2::Y, 0.0);
                if w > 0.0 {
                    r = cut(&r, p(-1.0, -1.0), -a);
                    r = cut(&r, p(1.0, 1.0), wide + 1.0 - a);
                    r = cut(&r, p(1.0, -1.0), wide - b);
                    r = cut(&r, p(-1.0, 1.0), 1.0 - b);
                }
                let parts: Vec<Ring> = match if solid { Slit::None } else { c.slit } {
                    Slit::None => vec![r],
                    // (Between two lines each, from the top.)
                    Slit::Speed => [(-0.1f32, 0.50f32), (0.545, 0.665), (0.725, 0.805), (0.885, 1.1)].iter().map(|(u, v)| cut(&cut(&r, Vec2::Y, *v), -Vec2::Y, -u)).collect(),
                    Slit::Split => {
                        let n = p(0.34, 1.0).normalize();
                        let at = n.dot(p(wide * 0.5, 0.53));
                        vec![cut(&r, n, at - 0.028), cut(&r, -n, -(at + 0.028))]
                    }
                };
                out.extend(parts.into_iter().filter(|r| r.len() > 2 && area(r).abs() > 1e-5).map(|r| r.into_iter().map(|q| p(q.x + x + (0.5 - q.y) * c.lean, q.y - 0.5)).collect()));
            }
        }
        x += wide;
    }
    out.iter_mut().flatten().for_each(|q| q.x -= x * 0.5);
    (out, x + c.lean)
}
/// The letter without what stands over or under it.
fn plain(c: char) -> char {
    match c {
        'À'..='Å' | 'Ā' | 'Ă' | 'Ą' | 'Æ' => 'A',
        'Ç' | 'Ć' | 'Č' => 'C',
        'Ð' | 'Ď' | 'Đ' => 'D',
        'È'..='Ë' | 'Ē' | 'Ė' | 'Ę' | 'Ě' => 'E',
        'Ì'..='Ï' | 'Ī' | 'Į' | 'İ' => 'I',
        'Ł' | 'Ĺ' | 'Ľ' => 'L',
        'Ñ' | 'Ń' | 'Ň' => 'N',
        'Ò'..='Ö' | 'Ø' | 'Ō' | 'Ő' | 'Œ' => 'O',
        'Ŕ' | 'Ř' => 'R',
        'Ś' | 'Š' | 'Ş' | 'Ș' => 'S',
        'Ţ' | 'Ť' | 'Ț' => 'T',
        'Ù'..='Ü' | 'Ū' | 'Ů' | 'Ű' => 'U',
        'Ý' | 'Ÿ' => 'Y',
        'Ź' | 'Ż' | 'Ž' => 'Z',
        _ => '\0',
    }
}

/// A word as closed lines, its middle at `mid`: as high as `high`, but no wider than `room`.
pub fn lines(text: &str, style: usize, high: f32, room: f32, mid: Vec2) -> Vec<(Vec<Vec2>, bool)> {
    lined(word(text, style), high, room, mid)
}
/// The same without what is cut through the letters: a figure is plain to read then.
pub fn solid(text: &str, style: usize, high: f32, room: f32, mid: Vec2) -> Vec<(Vec<Vec2>, bool)> {
    lined(worded(text, style, true), high, room, mid)
}
fn lined((ways, wide): (Vec<Ring>, f32), high: f32, room: f32, mid: Vec2) -> Vec<(Vec<Vec2>, bool)> {
    let k = high.min(room / wide.max(0.01));
    ways.into_iter().map(|r| (r.into_iter().map(|q| q * k + mid).collect(), true)).collect()
}

// ---- Shapes -----------------------------------------------------------------------------------------------------------

/// A shape in a box of 200 by 200 with its middle at (100, 100): what it is called, its lines, and whether only its right
/// half is there (the left one is the same the other way round). What goes the other way round within another is a hole.
pub struct Shape {
    pub name: &'static str,
    d: &'static str,
    half: bool,
}
const fn s(name: &'static str, d: &'static str, half: bool) -> Shape {
    Shape { name, d, half }
}
/// How many of them are plates, how many after those plain shapes, and how many after those pictures of something; the rest
/// goes over a plate and lies within it.
pub const KINDS: [(&str, usize); 4] = [("PLATES", 10), ("SHAPES", 20), ("SIGNS", 24), ("PATTERNS", 12)];
/// Where the patterns begin.
const OVER: usize = 54;
pub static SHAPES: [Shape; 66] = [
    // ---- Plates.
    s("HULL", "M100 8H156L184 36V116L100 194Z", true),
    s("VISOR", "M100 26L122 10H186V104L160 150L100 192Z", true),
    s("HATCH", "M100 10H150L190 50V150L150 190H100Z", true),
    s("BLADE", "M100 4L180 58L164 142L100 196Z", true),
    s("GATE", "M100 12H176L184 20V134L150 168V188H100Z", true),
    s("ANVIL", "M100 14H190L170 66V118L190 148L154 186H100Z", true),
    s("CARD", "M44 14H186V156L156 186H14V44Z", false),
    s("SLAB", "M56 34H198L144 166H2Z", false),
    s("CORE", "M100 4H110L196 90V110L110 196H100Z", true),
    s("CROWN", "M100 34L130 8L148 40L184 22V124L100 194Z", true),
    // ---- Plain ones.
    s("SQUARE", "M20 20H180V180H20Z", false),
    s("ROUND", "M100 20L131 26L157 43L174 69L180 100L174 131L157 157L131 174L100 180Z", true),
    s("RING", "M100 10L134 17L164 36L183 66L190 100L183 134L164 164L134 183L100 190L66 183L36 164L17 134L10 100L17 66L36 36L66 17ZM100 44L79 48L60 60L48 79L44 100L48 121L60 140L79 152L100 156L121 152L140 140L152 121L156 100L152 79L140 60L121 48Z", false),
    s("FRAME", "M10 40L40 10H190V160L160 190H10ZM40 54V160H146L160 146V40H54Z", false),
    s("TRIANGLE", "M100 18L186 174H100Z", true),
    s("WEDGE", "M20 180V20L180 180Z", false),
    s("BAR", "M10 78H190V122H10Z", false),
    s("SLASH", "M60 74H196L140 126H4Z", false),
    s("STRIPES", "M34 40H200L186 62H20ZM24 89H190L176 111H10ZM14 138H180L166 160H0Z", false),
    s("CHEVRON", "M100 50L190 110V156L100 96Z", true),
    s("RANKS", "M100 20L180 74V106L100 52ZM100 76L180 130V162L100 108ZM100 132L180 186V200H152L100 164Z", true),
    s("ARROW", "M100 10L180 92H134V190H100Z", true),
    s("CROSS", "M74 14H126V74H186V126H126V186H74V126H14V74H74Z", false),
    s("STAR", "M100 8L122 72L190 73L136 114L156 180L100 141Z", true),
    s("SPARK", "M100 4L118 82L196 100L118 118L100 196Z", true),
    s("HEXAGON", "M100 10L178 55V145L100 190Z", true),
    s("NUT", "M100 10L22 55V145L100 190L178 145V55ZM100 62L133 81V119L100 138L67 119V81Z", false),
    s("RAYS", "M100 100L88 0H112ZM100 100L62 6L40 20ZM100 100L138 6L160 20ZM100 100L180 40L196 62ZM100 100L20 40L4 62ZM100 100L200 92V116ZM100 100L0 92V116ZM100 100L184 156L168 176ZM100 100L16 156L32 176ZM100 100L128 196H106ZM100 100L72 196H94Z", false),
    s("PIXELS", "M10 10H50V50H10ZM70 14H102V46H70ZM124 18H148V42H124ZM166 22H182V38H166ZM14 70H46V102H14ZM74 74H98V98H74ZM128 78H144V94H128ZM18 124H42V148H18ZM78 128H94V144H78ZM22 166H38V182H22Z", false),
    s("BARCODE", "M10 60H26V140H10ZM34 60H40V140H34ZM50 60H74V140H50ZM82 60H88V140H82ZM96 60H102V140H96ZM112 60H128V140H112ZM136 60H142V140H136ZM150 60H174V140H150ZM182 60H190V140H182Z", false),
    // ---- Of something.
    s("UNIT", "M100 14H132L164 40V84H176V120H164L150 150H128V178H100V142H134L142 118V104H100ZM100 52V88H150V52Z", true),
    s("HARE", "M100 92H118L130 8L160 2L150 96L166 118L146 168L112 194H100ZM116 122L142 112L134 134Z", true),
    s("WOLF", "M100 62L124 52L170 6L178 92L152 132L128 178L112 194H100ZM116 96L150 84L138 110Z", true),
    s("BULL", "M100 66H132L164 54L172 18L190 44L184 84L146 96L138 142L120 186H100ZM112 100L134 92L130 110Z", true),
    s("RAM", "M100 40H128L160 30L190 60L186 112L156 132L134 120L146 104L160 104L164 74L146 62L132 74L128 138L112 186H100Z", true),
    s("HAWK", "M14 84L70 30L140 22L196 78L150 80L166 104L196 112L178 130L132 124L104 158L66 186L74 136L30 132L54 108ZM116 62L142 56L136 74Z", false),
    s("SHARK", "M4 120L52 96L92 30L112 34L112 84L158 92L196 74L182 112L196 150L154 130L104 150L70 190L72 148ZM46 108L62 104L58 114Z", false),
    s("SERPENT", "M40 20H150L184 54V84H150V66L136 54H64V76H142L176 104V152L140 186H20V150H126L140 138V122L128 110H52L24 84V36Z", false),
    s("WING", "M6 54L196 20L172 62H190L152 96H168L124 126H138L84 158L40 150L78 130H46L70 108H32L54 86H18Z", false),
    s("CLAW", "M60 10L86 20L64 110L40 190L46 106ZM112 6L138 18L112 112L82 194L92 104ZM164 12L188 26L162 112L128 188L142 104Z", false),
    s("FANGS", "M100 30H196L176 78L160 138L142 78H128L116 112L104 78H100Z", true),
    s("EYE", "M4 104L60 52H140L196 104L140 148H60ZM100 66L66 100L100 134L134 100ZM100 84L116 100L100 116L84 100Z", false),
    s("SKULL", "M100 12H140L176 46V100L156 126V150H136V180H124V156H112V180H100V128H108L100 110ZM112 74L122 102L152 92V66Z", true),
    s("FLAME", "M104 4L122 52L146 30L176 92L172 146L132 194H72L30 150L32 92L60 54L70 96L92 62ZM104 104L74 144L90 176H114L130 146Z", false),
    s("BOLT", "M122 2L40 112H92L66 198L162 76H108L148 2Z", false),
    s("WAVE", "M0 150V96L40 46L96 30L146 52L164 92L146 112L122 106L118 84L92 78L74 104L88 138L126 150L200 138V170H20Z", false),
    s("PEAKS", "M4 176L66 52L90 92L124 22L196 176ZM124 62L108 98L124 88L140 100Z", false),
    s("KING", "M100 30L124 84L180 40L164 150H100ZM100 162H166V186H100Z", true),
    s("HAMMER", "M22 22H142L178 58V82H116V196H76V82H22Z", false),
    s("AXES", "M92 20H108V196H92ZM108 30L160 14L192 62L160 116L108 96ZM92 30V96L40 116L8 62L40 14Z", false),
    s("SPEAR", "M100 2L134 62L112 84V122H130V138H112V198H100Z", true),
    s("ANCHOR", "M100 6L122 28L112 46V60H148V80H112V160L144 146L138 124L184 130L164 176L100 198ZM100 20L88 28L100 36L112 28Z", true),
    s("GEAR", "M88 4H112L118 28L138 36L160 24L176 40L164 62L172 82L196 88V112L172 118L164 138L176 160L160 176L138 164L118 172L112 196H88L82 172L62 164L40 176L24 160L36 138L28 118L4 112V88L28 82L36 62L24 40L40 24L62 36L82 28ZM100 66L76 76L66 100L76 124L100 134L124 124L134 100L124 76Z", false),
    s("FIST", "M26 62L42 44H64V94H70V34H98V94H104V36H132V94H138V46H160L174 60V124L152 154V194H56V154L26 126ZM46 108H116L126 118L116 128H60V122H112V114H46Z", false),
    // ---- What goes over a plate.
    s("HALF", "M112 -10H210V210H64Z", false),
    s("SASH", "M-10 118L118 -10H190L-10 190ZM-10 206L206 -10H222L-10 222Z", false),
    s("FACETS, LIT", "M100 100L-20 60V-20ZM100 100L-20 -20H60ZM100 100L60 -20H118Z", false),
    s("FACETS, DARK", "M100 100L220 140V220ZM100 100L220 220H140ZM100 100L140 220H60Z", false),
    s("FANGS DOWN", "M-10 104L100 156L210 104V132L100 184L-10 132ZM-10 144L100 196L210 144V230H-10Z", false),
    s("GROUND", "M-10 128H210V134H-10ZM-10 142H210V210H-10Z", false),
    s("DISSOLVE", "M0 172H200V204H0ZM4 150H24V170H4ZM32 152H50V170H32ZM58 148H80V170H58ZM90 152H108V170H90ZM116 150H138V170H116ZM146 152H164V170H146ZM172 148H194V170H172ZM12 128H28V144H12ZM44 130H58V144H44ZM74 126H90V142H74ZM106 130H120V144H106ZM136 126H152V142H136ZM168 130H182V144H168ZM26 108H38V120H26ZM64 110H74V120H64ZM100 108H110V118H100ZM142 110H152V120H142ZM176 108H186V118H176ZM44 90H52V98H44ZM86 88H94V96H86ZM126 90H134V98H126ZM162 88H170V96H162Z", false),
    s("TARGET", "M60 -4H140L204 60V140L140 204H60L-4 140V60ZM66 12L12 66V134L66 188H134L188 134V66L134 12ZM74 30H126L170 74V126L126 170H74L30 126V74ZM80 46L46 80V120L80 154H120L154 120V80L120 46Z", false),
    s("HORIZON", "M0 30H200V33H0ZM0 50H200V55H0ZM0 72H200V79H0ZM0 96H200V106H0ZM0 124H200V138H0ZM0 156H200V210H0Z", false),
    s("PILLARS", "M78 -10H122V210H78ZM-4 -10H20V210H-4ZM180 -10H204V210H180ZM30 -10H36V210H30ZM164 -10H170V210H164Z", false),
    s("SLASHES", "M-20 60L60 -20H100L-20 100ZM-20 130L130 -20H152L-20 152ZM-20 180L180 -20H192L-20 192ZM-20 212L212 -20H218L-20 218Z", false),
    s("CORNER", "M210 -10V100L170 60V30H140L100 -10ZM-10 210V100L30 140V170H60L100 210Z", false),
];

impl Shape {
    /// Its lines in a box of two by two round (0, 0).
    pub fn ways(&self) -> Vec<Ring> {
        let small = |w: Vec<Vec2>| -> Ring { w.into_iter().map(|q| (q - 100.0) * 0.01).collect() };
        let all: Vec<Ring> = path(self.d).into_iter().map(|w| small(w.0)).collect();
        if !self.half {
            return holes(all);
        }
        // (What touches the middle goes on over there; what doesn't is there once more.)
        let mut out = Vec::new();
        for w in all {
            let other = |w: &Ring| -> Ring { w.iter().rev().map(|q| p(-q.x, q.y)).collect() };
            let mid: Vec<usize> = (0..w.len()).filter(|i| w[*i].x.abs() < 1e-3).collect();
            if mid.is_empty() {
                out.push(other(&w));
                out.push(w);
                continue;
            }
            // (From each place in the middle to the next, and back over there.)
            for (k, a) in mid.iter().enumerate() {
                let b = mid[(k + 1) % mid.len()];
                let n = (b + w.len() - a - 1) % w.len() + 1;
                if n > 1 {
                    let mut r: Ring = (0..=n).map(|i| w[(a + i) % w.len()]).collect();
                    r.extend((1..n).rev().map(|i| w[(a + i) % w.len()]).map(|q| p(-q.x, q.y)));
                    out.push(r);
                }
            }
        }
        holes(out)
    }
}
/// Whatever lies within another one is a hole in it.
fn holes(all: Vec<Ring>) -> Vec<Ring> {
    let within = |q: Vec2, r: &Ring| (0..r.len()).filter(|i| { let (a, b) = (r[*i], r[(i + 1) % r.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1;
    (0..all.len()).map(|i| {
        let mid = all[i][0].lerp(all[i][1], 0.5);
        let deep = (0..all.len()).filter(|j| *j != i && within(mid, &all[*j])).count();
        turned(all[i].clone(), deep % 2 == 0)
    }).collect()
}

// ---- What somebody puts together ----------------------------------------------------------------------------------------

/// A colour of the club, whichever that is, or one of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ink {
    First,
    Second,
    Light,
    Dark,
    /// The first one in the shade, and in the light.
    Deep,
    Bright,
    Own(Rgb),
}
/// A club's first colour, its second, the light one and the dark one round its letters.
pub type Inks = [Rgb; 4];
impl Ink {
    pub fn of(self, c: &Inks) -> Rgb {
        match self {
            Ink::First => c[0],
            Ink::Second => c[1],
            Ink::Light => c[2],
            Ink::Dark => c[3],
            Ink::Deep => crate::clay::mix(c[0], c[3], 0.34),
            Ink::Bright => crate::clay::mix(c[0], [255; 3], 0.16),
            Ink::Own(c) => c,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// One of [`SHAPES`].
    Shape(u8),
    /// A word, in one of the cuts ([`lettering`]).
    Word(u8, String),
}

/// One thing on it. Places and sizes go from -1 to 1 across the whole.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub what: What,
    pub ink: Ink,
    /// A line round it: how wide, and in which colour.
    pub line: f32,
    pub line_ink: Ink,
    /// Nothing but that line.
    #[serde(default)]
    pub hollow: bool,
    pub at: [f32; 2],
    pub size: [f32; 2],
    /// Degrees, clockwise.
    pub turn: f32,
    pub flip: bool,
    /// The same once more on the other side of the middle.
    pub twin: bool,
    /// Only what lies on the first one shows.
    pub inside: bool,
    /// What somebody calls it (nothing: what it is), that it stays where it is, that it isn't to be seen, and which group it
    /// belongs to ([`Group::id`]; 0: none).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "no")]
    pub lock: bool,
    #[serde(default, skip_serializing_if = "no")]
    pub hide: bool,
    #[serde(default, skip_serializing_if = "none")]
    pub group: u16,
}
fn no(b: &bool) -> bool {
    !*b
}
fn none(k: &u16) -> bool {
    *k == 0
}
/// Some of them that go together. They lie right over each other.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: u16,
    pub name: String,
    /// Its pieces aren't listed.
    #[serde(default)]
    pub shut: bool,
}
impl Piece {
    pub fn new(what: What, ink: Ink) -> Piece {
        let over = matches!(what, What::Shape(k) if k as usize >= OVER);
        Piece { what, ink, line: 0.0, line_ink: Ink::Dark, hollow: false, at: [0.0; 2], size: [1.0; 2], turn: 0.0, flip: false, twin: false, inside: over, name: String::new(), lock: false, hide: false, group: 0 }
    }
    pub fn name(&self) -> String {
        match &self.what {
            _ if !self.name.is_empty() => self.name.clone(),
            What::Shape(k) => SHAPES[*k as usize % SHAPES.len()].name.into(),
            What::Word(_, t) => format!("\"{t}\""),
        }
    }
    /// Its lines, where it is: in the box from -1 to 1.
    pub fn ways(&self) -> Vec<Ring> {
        let (mut all, k) = match &self.what {
            What::Shape(k) => (SHAPES[*k as usize % SHAPES.len()].ways(), 1.0),
            // (As large as it says is how high it is.)
            What::Word(style, t) => (word(t, *style as usize).0, 2.0),
        };
        let (s, c) = self.turn.to_radians().sin_cos();
        let f = if self.flip { -1.0 } else { 1.0 };
        for r in &mut all {
            r.iter_mut().for_each(|q| { let (x, y) = (q.x * k * self.size[0] * f, q.y * k * self.size[1]); *q = p(x * c - y * s + self.at[0], x * s + y * c + self.at[1]) });
            if self.flip {
                r.reverse();
            }
        }
        if self.twin {
            let other: Vec<Ring> = all.iter().map(|r| r.iter().rev().map(|q| p(-q.x, q.y)).collect()).collect();
            all.extend(other);
        }
        all
    }
    /// Whether something of it is to be seen right there, its line and its holes as they are drawn; `near`: or no further away
    /// than that.
    pub fn touches(&self, q: Vec2, near: f32) -> bool {
        let ways = self.ways();
        let reach = self.line.max(0.0) * 0.5 + near;
        let far = |r: &Ring| (0..r.len()).map(|i| { let (a, b) = (r[i], r[(i + 1) % r.len()]); let d = b - a; q.distance(a + d * ((q - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min);
        if reach > 0.0 && ways.iter().any(|r| far(r) <= reach) {
            return true;
        }
        let round: i32 = ways.iter().map(|r| (0..r.len()).map(|i| { let (a, b) = (r[i], r[(i + 1) % r.len()]); if (a.y <= q.y) != (b.y <= q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) { if b.y > a.y { 1 } else { -1 } } else { 0 } }).sum::<i32>()).sum();
        !self.hollow && round != 0
    }
    /// Whether this place is within what it goes round, holes or not.
    pub fn hit(&self, q: Vec2) -> bool {
        self.ways().iter().any(|r| (0..r.len()).filter(|i| { let (a, b) = (r[*i], r[(i + 1) % r.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1)
    }
}

/// A whole sign. `halo`: with a light and a dark edge round all of it, as the clubs' own have.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Mark {
    pub pieces: Vec<Piece>,
    pub halo: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
}
/// The most there can be on one.
pub const MOST: usize = 64;
const HALO: [f32; 2] = [0.20, 0.10];

/// One layer of it: its colour, its lines from -1 to 1, a line that wide round them, and whether it stays on the first.
struct Laid {
    color: Rgb,
    ways: Vec<Ring>,
    line: f32,
    inside: bool,
    hollow: bool,
}

impl Mark {
    fn laid(&self, c: &Inks) -> Vec<Laid> {
        let all: Vec<(&Piece, Vec<Ring>)> = self.pieces.iter().filter(|q| !q.hide).map(|q| (q, q.ways())).filter(|q| !q.1.is_empty()).collect();
        let mut out = Vec::new();
        if self.halo {
            for (k, wide) in HALO.iter().enumerate() {
                out.extend(all.iter().filter(|q| !q.0.inside).map(|(q, w)| Laid { color: c[2 + k], ways: w.clone(), line: wide + q.line, inside: false, hollow: q.hollow }));
            }
        }
        for (q, w) in all {
            if q.line > 0.0 {
                out.push(Laid { color: q.line_ink.of(c), ways: w.clone(), line: q.line, inside: q.inside, hollow: q.hollow });
            }
            if !q.hollow {
                out.push(Laid { color: q.ink.of(c), ways: w, line: 0.0, inside: q.inside, hollow: false });
            }
        }
        out
    }

    /// What the others can be kept to ([`Piece::inside`]): the first one that is to be seen.
    pub fn lowest(&self) -> Option<&Piece> {
        self.pieces.iter().find(|q| !q.hide)
    }

    /// As it is drawn.
    pub fn drawn(&self, c: &Inks) -> Drawn {
        let first = self.lowest().map(|q| q.ways()).unwrap_or_default();
        let out = |w: &[Ring]| -> Vec<Ring> { w.iter().map(|r| r.iter().map(|q| (*q * if self.halo { 0.90 } else { 1.0 } + 1.0) * 0.5 * crate::trace::N as f32).collect()).collect() };
        let k = if self.halo { 0.90 } else { 1.0 } * 0.5 * crate::trace::N as f32;
        let (layers, how) = self.laid(c).into_iter().map(|l| ((l.color, out(&l.ways)), How { line: l.line * k, inside: l.inside, hollow: l.hollow })).unzip();
        Drawn { layers, how, first: out(&first) }
    }

    /// As a file: shapes for any drawing program, and what it was put together from for this one.
    pub fn svg(&self, c: &Inks) -> String {
        let own = serde_json::to_string(self).unwrap_or_default().replace("--", "- -");
        self.drawn(c).svg().replacen("\n", &format!("\n<!-- margins {own} -->\n"), 1)
    }
    /// What such a file was put together from.
    pub fn reads(t: &str) -> Option<Mark> {
        serde_json::from_str::<Mark>(t.split_once("<!-- margins ")?.1.split_once(" -->")?.0).ok().filter(|m| !m.pieces.is_empty() && m.pieces.len() <= 2 * MOST)
    }
}

// ---- What a club without a logo has -------------------------------------------------------------------------------------

/// How many crests there are: ten plates, ten patterns on them, and letters in any cut, or as they go best with the two.
pub const CRESTS: u16 = (100 * (LETTERS + 1)) as u16;
/// Which plate, which pattern and which letters (0: as they go best) a crest has.
pub fn split(k: u16) -> [u16; 3] {
    let k = k % CRESTS;
    [k % 10, k / 10 % 10, k / 100]
}
pub const PATTERNS: [&str; 10] = ["PLAIN", "HALF", "SASH", "FACETS", "FANGS", "GROUND", "DISSOLVE", "TARGET", "HORIZON", "SLASHES"];

/// The crest with this number, with these letters on it.
pub fn crest(text: &str, k: u16) -> Mark {
    let [plate, over, cut] = split(k);
    // (Many wide letters are high and narrow ones instead, or they would be very small.)
    let style = if cut > 0 { cut as usize - 1 } else { Some([0, 1, 3, 0, 2][(plate as usize * 3 + over as usize) % 5]).filter(|s| word(text, *s).1 < 3.3).unwrap_or(4) };
    let on = |k: usize, ink: Ink| Piece { inside: true, ..Piece::new(What::Shape((OVER + k) as u8), ink) };
    let base = Piece::new(What::Shape(plate as u8), Ink::First);
    let mut all = vec![base.clone()];
    all.extend(match over {
        0 => vec![on(3, Ink::Deep)],
        1 => vec![on(0, Ink::Second)],
        2 => vec![on(1, Ink::Second)],
        3 => vec![on(2, Ink::Bright), on(3, Ink::Deep)],
        4 => vec![on(4, Ink::Second)],
        5 => vec![on(5, Ink::Second)],
        6 => vec![on(6, Ink::Second)],
        7 => vec![on(7, Ink::Deep)],
        8 => vec![on(8, Ink::Second)],
        _ => vec![on(10, Ink::Second)],
    });
    // (A rim inside its edge.)
    all.push(Piece { line: 0.13, line_ink: Ink::Second, hollow: true, inside: true, ..base.clone() });
    let edge = base.ways().swap_remove(0);
    let far = |q: Vec2| (0..edge.len()).map(|i| { let (a, b) = (edge[i], edge[(i + 1) % edge.len()]); let d = b - a; q.distance(a + d * ((q - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min);
    let fits = |w: &Piece| w.ways().iter().flatten().all(|q| base.hit(*q) && far(*q) > EDGE);
    // (As large as there is room for, wherever on the plate that is.)
    let mut best = Piece { line: 0.10, size: [0.10; 2], ..Piece::new(What::Word(style as u8, text.into()), Ink::Light) };
    for at in [0.0f32, -0.06, 0.06, -0.12, 0.12, 0.18, -0.18] {
        let mut high = best.size[0] + 0.012;
        while high < 0.48 {
            let w = Piece { at: [0.0, at], size: [high; 2], ..best.clone() };
            if !fits(&w) {
                break;
            }
            best = w;
            high += 0.012;
        }
    }
    all.push(best);
    Mark { pieces: all, halo: false, groups: Vec::new() }
}
/// How far its letters stay from its edge: the rim, their own line and a little air.
const EDGE: f32 = 0.065 + 0.05 + 0.02;

/// The same for whatever draws the clubs' logos: in a box of 200, with an edge round all of it.
pub fn logo(m: &Mark, c: &Inks) -> Logo {
    let layers = m.pieces.iter().flat_map(|q| {
        let ways: Vec<(Vec<Vec2>, bool)> = q.ways().into_iter().map(|r| (r.into_iter().map(|q| q * 100.0 + 100.0).collect(), true)).collect();
        let line = (q.line > 0.0).then(|| Layer { color: q.line_ink.of(c), line: q.line * 100.0, ways: ways.clone(), within: q.inside });
        line.into_iter().chain((!q.hollow).then(|| Layer { color: q.ink.of(c), line: 0.0, ways, within: q.inside }))
    }).collect();
    Logo { turn: 0.0, light: c[2], dark: c[3], layers }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Inks = [[200, 30, 40], [240, 200, 40], [250, 250, 245], [16, 12, 20]];

    /// Whatever a club is called and whichever crest it has: its letters can be read, and lie on it with air round them.
    #[test]
    fn letters_lie_on_their_plate() {
        let words = ["W", "I", "MWM", "QXZ", "AAA", "WWWW", "KC", "J9"];
        for k in 0..CRESTS {
            for w in [words[k as usize % 8], words[(k as usize / 8 + 3) % 8]] {
                let m = crest(w, k);
                let (plate, text) = (&m.pieces[0], m.pieces.last().unwrap());
                let all = text.ways();
                assert!(all.iter().flatten().all(|q| plate.hit(*q)), "{w} on {k}");
                let high = text.size[0] * 2.0;
                assert!(high > if k < 100 { 0.25 } else { 0.18 }, "{w} on {k}: only {high} high");
            }
        }
    }

    /// Every letter there is has something in it, no two of one cut are the same, and none is wider than its place.
    #[test]
    fn every_letter_is_one() {
        let all: Vec<char> = ('A'..='Z').chain('0'..='9').collect();
        for s in 0..LETTERS {
            let made: Vec<Vec<u8>> = all.iter().map(|c| {
                let n = 64;
                let w: Vec<Ring> = lines(&c.to_string(), s, 48.0, 64.0, Vec2::splat(32.0)).into_iter().map(|q| q.0).collect();
                crate::canvas::Canvas::new(n, n).inside(&w).bytes(n)
            }).collect();
            for (i, a) in made.iter().enumerate() {
                let full = a.iter().filter(|d| **d > 127).count();
                assert!(full > 250, "{} in {}", all[i], lettering(s));
                for (j, b) in made.iter().enumerate().skip(i + 1) {
                    let off = a.iter().zip(b).filter(|(a, b)| a.abs_diff(**b) > 127).count();
                    assert!(off > 24, "{} and {} in {} differ by {off}", all[i], all[j], lettering(s));
                }
            }
        }
    }

    /// What is kept as a file is the same when it is read again: to be drawn, and to be changed.
    #[test]
    fn a_mark_is_kept_as_an_svg() {
        let mut all = vec![Mark { halo: true, ..crest("RUN", 23) }, crest("GO", 444)];
        let mut own = Mark { halo: true, ..Default::default() };
        for k in 0..SHAPES.len() as u8 {
            own.pieces.push(Piece { at: [0.1, -0.2], size: [0.4, 0.7], turn: 31.0, flip: k % 2 == 0, twin: k % 3 == 0, hollow: k % 7 == 1, line: (k % 4) as f32 * 0.03, ..Piece::new(What::Shape(k), Ink::Own([k, 90, 200])) });
            if own.pieces.len() == MOST || k as usize + 1 == SHAPES.len() {
                all.push(std::mem::take(&mut own));
            }
        }
        all[0].pieces.push(Piece::new(What::Word(1, "A -- B".into()), Ink::Second));
        for m in all {
            let svg = m.svg(&C);
            let back = Mark::reads(&svg).expect("its own notes");
            assert!(back.pieces.len() == m.pieces.len() && back.halo == m.halo);
            let (a, b) = (m.drawn(&C), Drawn::reads(&svg).expect("its shapes"));
            let (a, b) = (a.flat(160), b.flat(160));
            assert_eq!(a.len(), b.len());
            for (i, ((c, x), (d, y))) in a.iter().zip(&b).enumerate() {
                // (One of a dot's finer rows may fall on the other side of a line: no more than that, and hardly ever.)
                let off = x.iter().zip(y).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
                let many = x.iter().zip(y).filter(|(x, y)| x.abs_diff(**y) > 12).count();
                assert!(c == d && off <= 52 && many < 8, "{off} at {i} of {}: {many} dots", a.len());
            }
        }
    }
}
