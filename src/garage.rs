//! The garage: a workshop in the colours of a club, with somebody's robot on its stand, themselves in front of it, and
//! two arms at work on spare parts. It is written out as a scene, for whoever is to stand in it.

use crate::faces::{self, Face, LIBRARY};
use crate::forge::{self, Paint, SHOWN, Spec};
use crate::league::fixture::Dressed;
use crate::mannequin::{self, Look, Print, Suit, Way};
use crate::stage::CLUBS;
use std::fmt::Write;

type Rgb = [u8; 3];

/// Where the robot stands, and where its pilot does (m): ahead of the wall is +x, left on the screen +z.
pub const UNIT: [f32; 3] = [0.0, 0.0, 0.0];
pub const PILOT: [f32; 3] = [1.75, 0.0, 1.02];
/// So high is the stand it is on.
pub const STAND: f32 = 0.16;
/// Half as high as a pilot, and the size of a face in their picture (dots).
const TALL: f32 = 1.5;
const CELL: usize = 288;

fn mix(a: Rgb, b: Rgb, u: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * u) as u8)
}
fn rgb(c: Rgb) -> String {
    format!("({:.4}, {:.4}, {:.4})", c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0)
}

/// Pieces of a part, one after the other.
#[derive(Default)]
struct Rows(String, u32);
impl Rows {
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, shape: &str, at: [f32; 3], c: Rgb, mat: &str, bone: &str, more: &str) {
        self.1 += 1;
        let b = if bone.is_empty() { String::new() } else { format!(", bone: \"{bone}\"") };
        let _ = write!(self.0, "(name: \"q{}\", {shape}, at: ({:.3}, {:.3}, {:.3}), color: Some({}), material: \"{mat}\"{b}, collide: false{more}),\n            ", self.1, at[0], at[1], at[2], rgb(c));
    }
    fn block(&mut self, half: [f32; 3], at: [f32; 3], c: Rgb, mat: &str, bone: &str) {
        self.add(&format!("box: ({:.3}, {:.3}, {:.3})", half[0], half[1], half[2]), at, c, mat, bone, "");
    }
    /// Along x, y or z: how thick and how long (half).
    #[allow(clippy::too_many_arguments)]
    fn rod(&mut self, r: f32, half: f32, axis: &str, at: [f32; 3], c: Rgb, mat: &str, bone: &str) {
        self.add(&format!("cyl: ({r:.3}, {half:.3}), axis: \"{axis}\""), at, c, mat, bone, "");
    }
    fn part(self, name: &str, more: &str) -> String {
        format!("        (name: \"{name}\", pieces: [\n            {}(name: \"solid\", box: (0.05, 0.05, 0.05), render: false),\n        ]{more}),", self.0)
    }
}

/// What a workshop looks like: light, dark, and what its lamps are.
struct Tone {
    main: Rgb,
    second: Rgb,
    wall: Rgb,
    deep: Rgb,
    steel: Rgb,
}

fn tone(club: Option<u8>) -> Tone {
    let (main, second, dark) = match club {
        Some(c) => {
            let k = &CLUBS[c as usize % CLUBS.len()];
            (k.color, k.second, k.dark)
        }
        None => ([200, 242, 54], [226, 231, 220], [40, 44, 48]),
    };
    let ink = [22, 23, 34];
    Tone { main, second, wall: mix(mix(dark, ink, 0.55), [70, 74, 96], 0.22), deep: mix(dark, ink, 0.80), steel: mix([126, 131, 152], dark, 0.22) }
}

/// The room: walls, floor, light, racks and screens.
fn room(t: &Tone) -> String {
    let mut r = Rows::default();
    let Tone { main, second, wall, deep, steel } = *t;
    let dark = mix(deep, [0; 3], 0.35);
    // The back wall in plates, with seams of light between some of them.
    for i in 0..9 {
        let z = -5.6 + i as f32 * 1.4;
        for (j, (y, h)) in [(0.55, 0.50), (1.95, 0.82), (3.45, 0.60)].into_iter().enumerate() {
            let c = mix(wall, deep, [0.35, 0.0, 0.5][j] + 0.08 * ((i * 7 + j * 3) % 4) as f32);
            r.block([0.06, h, 0.665], [-3.2, y, z], c, "flat", "");
        }
        r.block([0.10, 2.1, 0.045], [-3.12, 2.05, z + 0.70], dark, "flat", "");
        if i % 2 == 0 {
            r.block([0.02, 0.80, 0.018], [-3.00, 1.95, z + 0.70], main, "light", "");
        }
    }
    r.block([0.10, 0.05, 6.4], [-3.08, 1.09, 0.0], dark, "flat", "");
    r.block([0.10, 0.05, 6.4], [-3.08, 2.81, 0.0], dark, "flat", "");
    r.block([0.02, 0.020, 6.4], [-2.97, 2.81, 0.0], second, "light", "");
    // Beams under the ceiling with long lamps between them.
    for x in [-2.4, -0.4, 1.6, 3.6] {
        r.block([0.10, 0.16, 6.6], [x, 4.15, 0.0], dark, "flat", "");
    }
    for z in [-4.2, -1.4, 1.4, 4.2] {
        r.block([3.4, 0.05, 0.10], [0.4, 3.92, z], steel, "flat", "");
        r.block([3.2, 0.02, 0.06], [0.4, 3.85, z], [255, 250, 236], "light", "");
    }
    // Pipes along the wall.
    for (k, y) in [(0, 3.02), (1, 3.12), (2, 0.98)] {
        r.rod(0.035, 6.4, "z", [-2.98, y, 0.0], if k == 1 { main } else { steel }, "flat", "");
    }
    // The stand: two rounds of steel with a ring of light.
    r.rod(1.06, 0.040, "y", [UNIT[0], 0.040, UNIT[2]], dark, "flat", "");
    r.rod(1.00, 0.030, "y", [UNIT[0], 0.085, UNIT[2]], main, "light", "");
    r.rod(0.94, 0.045, "y", [UNIT[0], STAND - 0.045, UNIT[2]], mix(steel, dark, 0.45), "plate", "");
    // Left of it: a bench with drawers, a screen on it, and tools on the wall.
    r.block([0.42, 0.04, 1.25], [-2.35, 0.92, 2.75], steel, "flat", "");
    r.block([0.38, 0.44, 0.50], [-2.35, 0.44, 2.05], mix(main, deep, 0.35), "flat", "");
    r.block([0.38, 0.44, 0.50], [-2.35, 0.44, 3.45], mix(main, deep, 0.35), "flat", "");
    for z in [2.05, 3.45] {
        for y in [0.20, 0.46, 0.72] {
            r.block([0.01, 0.10, 0.44], [-1.965, y, z], mix(main, deep, 0.15), "flat", "");
            r.block([0.02, 0.012, 0.16], [-1.94, y + 0.05, z], second, "flat", "");
        }
    }
    for (z, w, h) in [(2.35, 0.42, 0.26), (3.25, 0.34, 0.22)] {
        r.block([0.03, h + 0.03, w + 0.03], [-2.62, 1.40, z], dark, "flat", "");
        r.block([0.01, h, w], [-2.585, 1.40, z], main, "screen", "");
        r.block([0.03, 0.10, 0.04], [-2.62, 1.04, z], dark, "flat", "");
    }
    // Right of it: shelves for spares, crates below.
    for y in [0.72, 1.46, 2.20] {
        r.block([0.34, 0.03, 1.15], [-2.45, y, -3.45], steel, "flat", "");
        r.block([0.01, 0.012, 1.15], [-2.10, y, -3.45], main, "light", "");
    }
    for z in [-4.62, -2.28] {
        for x in [-2.76, -2.14] {
            r.block([0.03, 1.22, 0.03], [x, 1.22, z], dark, "flat", "");
        }
    }
    for (z, w, c) in [(-4.15, 0.34, main), (-3.40, 0.30, second), (-2.75, 0.26, main)] {
        r.block([0.28, 0.24, w], [-2.45, 0.26, z], mix(c, deep, 0.40), "flat", "");
        r.block([0.29, 0.03, w + 0.01], [-2.45, 0.40, z], mix(c, deep, 0.10), "flat", "");
    }
    // Far right and left: cabinets that close the picture.
    for s in [1.0, -1.0] {
        r.block([0.5, 1.15, 0.45], [-2.2, 1.15, s * 5.0], mix(wall, dark, 0.3), "flat", "");
        for k in 0..5 {
            r.block([0.01, 0.018, 0.30], [-1.69, 0.5 + 0.36 * k as f32, s * 5.0], if k % 2 == 0 { main } else { second }, "light", "");
        }
    }
    // Cables from the ceiling to the stand's back.
    for (z, sag) in [(0.62, 0.0), (-0.62, 0.0)] {
        r.rod(0.022, 1.30, "y", [-1.05 + sag, 2.80, z], dark, "flat", "");
        r.rod(0.055, 0.10, "y", [-1.05, 1.52, z], main, "flat", "");
    }
    // (Its middle is where its corners put it: the scene puts it back.)
    r.part("room", "")
}

/// An arm that welds: it swings, reaches down, holds still and goes again.
fn arm(name: &str, t: &Tone, late: f32) -> String {
    let mut r = Rows::default();
    let Tone { main, second, deep, steel, .. } = *t;
    let dark = mix(deep, [0; 3], 0.35);
    r.rod(0.30, 0.05, "y", [0.0, 0.05, 0.0], dark, "flat", "");
    r.rod(0.20, 0.22, "y", [0.0, 0.30, 0.0], mix(steel, deep, 0.3), "flat", "turret");
    r.block([0.16, 0.16, 0.20], [0.0, 0.62, 0.0], main, "flat", "turret");
    r.rod(0.13, 0.24, "z", [0.0, 0.72, 0.0], dark, "flat", "turret");
    r.block([0.085, 0.42, 0.095], [0.0, 1.16, 0.0], main, "flat", "upper");
    r.block([0.05, 0.36, 0.115], [0.0, 1.16, 0.0], mix(main, deep, 0.35), "flat", "upper");
    r.rod(0.035, 0.34, "y", [-0.13, 1.14, 0.0], steel, "flat", "upper");
    r.rod(0.12, 0.17, "z", [0.0, 1.62, 0.0], dark, "flat", "upper");
    r.block([0.075, 0.34, 0.075], [0.0, 1.98, 0.0], main, "flat", "fore");
    r.block([0.080, 0.05, 0.080], [0.0, 1.82, 0.0], second, "flat", "fore");
    r.rod(0.075, 0.11, "z", [0.0, 2.36, 0.0], dark, "flat", "fore");
    r.block([0.05, 0.10, 0.06], [0.0, 2.50, 0.0], steel, "flat", "wrist");
    r.rod(0.025, 0.09, "y", [0.0, 2.68, 0.0], dark, "flat", "wrist");
    r.add("ball: (0.030, 0.030, 0.030)", [0.0, 2.79, 0.0], [255, 246, 214], "light", "wrist", "");
    // Seconds, and how each joint is bent: the turret about y, the rest about z.
    let keys: [(f32, [f32; 4]); 8] = [(0.0, [-14.0, -34.0, -72.0, -58.0]), (1.1, [-10.0, -40.0, -76.0, -50.0]), (1.6, [16.0, -30.0, -66.0, -62.0]), (3.2, [18.0, -36.0, -70.0, -56.0]), (3.9, [40.0, -16.0, -58.0, -40.0]), (4.8, [36.0, -20.0, -84.0, -60.0]), (6.4, [-30.0, -24.0, -62.0, -66.0]), (7.4, [-22.0, -38.0, -74.0, -46.0])];
    let long = 8.6;
    let track = |bone: &str, k: usize| {
        let mut list: Vec<(f32, f32)> = keys.iter().map(|(s, v)| ((s + late) % long, v[k])).collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        // (It begins with where it ends.)
        let first = list.last().map_or(0.0, |l| l.1);
        if list[0].0 > 0.01 {
            list.insert(0, (0.0, first));
        }
        let turn = |v: f32| if k == 0 { format!("(0, {v}, 0)") } else { format!("(0, 0, {v})") };
        format!("(bone: \"{bone}\", turn: [{}])", list.iter().map(|(s, v)| format!("({s:.3}, {})", turn(*v))).collect::<Vec<_>>().join(", "))
    };
    let bones = [("turret", 0.30, ""), ("upper", 0.72, "turret"), ("fore", 1.62, "upper"), ("wrist", 2.36, "fore")];
    let list: Vec<String> = bones.iter().map(|(n, y, up)| format!("(name: \"{n}\", pivot: (0, {y}, 0), parent: \"{up}\")")).collect();
    let tracks: Vec<String> = bones.iter().enumerate().map(|(k, b)| track(b.0, k)).collect();
    r.part(name, &format!(", bones: [{}], clips: [(name: \"works\", length: {long}, loop: true, tracks: [{}])]", list.join(", "), tracks.join(", ")))
}

/// A pilot who stands there: their part and its materials; `face`: the picture of their faces.
fn pilot(d: &Dressed, face: &str) -> (String, String) {
    let body = mannequin::build(&d.look, &d.suit, Way::Stands(d.temper as usize % 4));
    let toon = |c: &str, ink: &str| format!("color: \"{c}\", cel: Some((shade: \"mix(({c}) * vec3<f32>(0.90, 0.85, 0.91), #4a3a6e, 0.05)\", ink: \"{ink}\"))");
    let half = TALL / 2.0;
    let h = mannequin::HALF;
    let mut mats = format!("(name: \"face\", image: \"{face}\", vars: [(\"y\", \"p.y + {half:.4}\"), (\"f\", \"sheet(vec2<f32>(0.5 + p.z / {:.4}, (y - {:.4}) / {:.4}), vec2<f32>(4.0, 4.0), eyes)\"), (\"c\", \"mix(base.rgb, f.rgb, f.a * step(0.12, n.x))\")], {}),\n        ", 2.0 * h, mannequin::MID - h, 2.0 * h, toon("c", "3.0"));
    let _ = write!(mats, "(name: \"cloth\", {}),\n        ", toon("base.rgb", "1.0 + floor(fract(dot(base.rgb, vec3<f32>(7.13, 3.37, 5.71))) * 50.0)"));
    let mut rows = String::new();
    for (k, p) in body.pieces.iter().enumerate() {
        let small = p.steps < 2;
        let finer;
        let net = if small { finer = mannequin::finer(&p.net); &finer } else { &p.net };
        let m = match p.print {
            Print::Face => "face".into(),
            Print::Suit => {
                let name = format!("print{k}");
                let w = body.wide;
                let _ = write!(mats, "(name: \"{name}\", image: \"tex/robots.png\", vars: [(\"y\", \"p.y + {half:.4}\"), (\"on\", \"step(0.0, p.x) * step(abs(p.z), {w:.4})\"), (\"l\", \"sheet(vec2<f32>(0.5 + (p.z + 0.066) / 0.084, 0.5 + (y - 0.880) / 0.084), vec2<f32>(8.0, 8.0), {}.0)\"), (\"k\", \"mix(base.rgb, #f6f2ea, max(step(abs(p.z), {w:.4}), step(y, 0.74)) * step({:.4} + 0.55 * max(0.0, y - 0.70), abs(p.z)) * step(y, 0.84))\"), (\"c\", \"mix(mix(k, k * vec3<f32>(0.80, 0.78, 0.86), on * step(abs(p.z), 0.0028)), l.rgb, l.a * on)\")], {}),\n        ", 10 + d.club, w * 0.56, toon("c", "7.0"));
                name
            }
            Print::Plain => "cloth".into(),
        };
        let v = |p: &[f64; 3]| format!("({:.4}, {:.4}, {:.4})", p[0], p[1], p[2]);
        let pts: Vec<String> = net.pts.iter().map(v).collect();
        let faces: Vec<String> = net.faces.iter().map(|f| format!("{f:?}")).collect();
        let _ = write!(rows, "(name: \"c{k}\", cage: Some((points: [{}], faces: [{}]{})), color: Some({}), material: \"{m}\", bone: \"{}\", collide: false, split: 1),\n            ", pts.join(", "), faces.join(", "), if small { ", flat: true" } else { "" }, rgb(p.color), if p.head { "head" } else { "body" });
    }
    let looks: Vec<String> = LIBRARY.iter().enumerate().map(|(k, f)| format!("(\"{}\", {k}, 0)", f.name)).collect();
    let set = faces::set(d.temper);
    // How they stand there: a little breath, a look aside, another face now and then.
    let (long, sway, look) = [(5.2, 0.8, [2.0, 8.0, 2.0]), (4.4, 0.6, [0.0, 5.0, -4.0]), (3.6, 2.0, [5.0, 10.0, 4.0]), (3.8, 1.2, [-3.0, 7.0, -5.0])][match d.temper { crate::temper::COOL => 0, crate::temper::GRITTY => 1, crate::temper::SHOWY => 2, _ => 3 }];
    let mut clips = Vec::new();
    for (name, a, b) in [("still", set[0].name, set[5].name), ("proud", set[5].name, set[1].name), ("low", set[6].name, set[0].name)] {
        let q = |u: f32| u * long;
        let nod = if name == "low" { -10.0 } else if name == "proud" { 5.0 } else { 0.0 };
        clips.push(format!("(name: \"{name}\", length: {long}, loop: true, tracks: [(bone: \"body\", turn: [(0, (0, 0, 0)), ({:.3}, ({sway}, 0, 0.6)), ({:.3}, (0, 0, 0)), ({:.3}, ({}, 0, 0.6))]), (bone: \"head\", turn: [(0, (0, 0, {nod})), ({:.3}, ({}, {}, {})), ({:.3}, ({}, {}, {})), ({:.3}, (0, 0, {nod})), ({:.3}, ({}, {}, {nod}))])], face: [(0, \"{a}\"), ({:.3}, \"{b}\"), ({:.3}, \"{a}\")])", q(0.25), q(0.5), q(0.75), -sway, q(0.3), look[0], look[1], look[2] + nod, q(0.45), look[0], look[1], look[2] + nod, q(0.6), q(0.8), -look[0], -look[1] * 0.5, q(0.62), q(0.9)));
    }
    let n = mannequin::NECK;
    let part = format!("        (name: \"pilot\", detail: \"10 mm\", pieces: [\n            {rows}(name: \"solid\", box: (0.12, {half}, 0.16), at: (0, {half}, 0), render: false),\n        ], bones: [(name: \"body\", pivot: (0, 0.6, 0), parent: \"\"), (name: \"head\", pivot: ({}, {}, {}), parent: \"body\")], faces: Some((looks: [{}])), clips: [{}]),", n[0], n[1], n[2], looks.join(", "), clips.join(", "));
    (mats, part)
}

/// The sixteen faces of somebody as one picture (four by four).
pub fn sheet(look: &Look) -> (u32, u32, Vec<u8>) {
    let mut c = crate::canvas::Canvas::new(4 * CELL, 4 * CELL);
    let list: Vec<(Face, bool)> = LIBRARY.iter().map(|f| (*f, false)).collect();
    faces::sheet(&mut c, look, &list, CELL);
    ((4 * CELL) as u32, (4 * CELL) as u32, c.rgba())
}

/// What a look comes to, as a name for its picture.
pub fn key(look: &Look) -> u64 {
    // (FNV: the same on every machine.)
    serde_json::to_string(look).unwrap_or_default().bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// The whole scene; `face`: where the picture of their faces lies.
pub fn text(d: &Dressed, club: Option<u8>, face: &str) -> String {
    let t = tone(club);
    let kit = forge::build(d.spec);
    let tall = kit.tall as f32;
    let (pm, pp) = pilot(d, &face.replace('\\', "/"));
    let logo = club.map_or(0, |c| c as usize % 8);
    let show = club.is_some() as u32;
    // Spares: heads on the shelf, a leg and an arm on the bench, a core that turns while the arms work on it.
    let paint = club.map_or(crate::league::people::BARE, |c| Paint::club(c as usize, false));
    let mut mats = forge::material("unit", &kit, &d.paint, d.number);
    let mut parts = forge::stands("unit", &kit, &[SHOWN]);
    let mut spawn = String::new();
    let mut spare = |i: usize, spec: Spec, slot: usize, right: bool, turns: f32, at: [f32; 3], turn: f32| {
        let k = forge::build(spec);
        mats += &format!("\n        {}", forge::material(&format!("spare{i}"), &k, &paint, 0));
        parts += &format!("\n{}", forge::loose(&format!("spare{i}"), &format!("spare{i}"), &k, slot, right, turns));
        let (s, c) = (turn * 0.5).sin_cos();
        let _ = write!(spawn, "(components: {{\"Name\": \"spare{i}\", \"Transform\": (pos: ({}, {}, {}), rot: (0, {s:.4}, 0, {c:.4})), \"Shape\": (part: \"spare{i}\"), \"Animator\": (clip: \"still\")}}),\n        ", at[0], at[1], at[2]);
    };
    for (i, (make, head, y, z)) in [(0, 0u8, 1.66, -4.05), (1, 2, 1.66, -3.25), (2, 4, 1.66, -2.60), (3, 6, 2.42, -3.80), (1, 7, 2.42, -2.90)].into_iter().enumerate() {
        spare(i, Spec::whole(make, head), 0, false, 0.0, [-2.42, y, z], 0.25 - 0.1 * i as f32);
    }
    spare(5, d.spec, 1, false, 360.0, [-1.55, 1.42, -1.72], 0.0);
    spare(6, d.spec, 5, true, 0.0, [-2.30, 1.36, 3.95], 0.4);
    let steel = "cel: Some((shade: \"base.rgb * vec3<f32>(0.60, 0.58, 0.70)\", ink: \"60.0 + floor(fract(dot(base.rgb, vec3<f32>(7.13, 3.37, 5.71))) * 50.0)\"))";
    let floor = mix(t.wall, t.deep, 0.55);
    let hex = |c: Rgb| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    format!(
        "(
    name: \"garage\", fixed_hz: 120, frame_hz: 60, max_substeps: 4,
    systems: (fixed: [\"animate\"]),
    look: Some((sun: (dir: (0.72, 0.60, 0.34)), sky: (zenith: (0.03, 0.03, 0.05), horizon: (0.03, 0.03, 0.05), clouds: 0), shadows: (ao: 0), ink: (wide: 0.005, most: 5, color: (0.05, 0.04, 0.10)))),
    materials: [
        {mats}
        {pm}(name: \"flat\", color: \"base.rgb\", {steel}),
        (name: \"plate\", color: \"mix(base.rgb, base.rgb * 0.8, step(0.9, fract((p.x + p.z) * 5.0)))\", {steel}),
        (name: \"light\", color: \"base.rgb\", glow: \"1.6\", cel: Some((shade: \"base.rgb\", ink: \"0\"))),
        (name: \"screen\", vars: [(\"g\", \"step(0.86, fract(p.y * 24.0)) * 0.5 + step(fract(p.z * 9.0), 0.4 + 0.5 * fract(floor(p.y * 24.0) * 0.37)) * step(0.35, fract(p.y * 24.0)) * 0.6\")], color: \"mix(base.rgb * 0.16, base.rgb, g)\", glow: \"1.2\", cel: Some((shade: \"mix(base.rgb * 0.16, base.rgb, g)\", ink: \"0\"))),
        (name: \"sign\", image: \"tex/logos.png\", vars: [(\"uv\", \"vec2<f32>(0.5 - p.z / 2.5, 0.5 + p.y / 2.5)\"), (\"l\", \"sheet(uv, vec2<f32>(3.0, 3.0), {logo}.0)\"), (\"c\", \"mix(base.rgb, l.rgb, l.a * {show}.0)\")], color: \"c\", cel: Some((shade: \"c * vec3<f32>(0.78, 0.76, 0.86)\", ink: \"0\"))),
        (name: \"floor\", vars: [(\"g\", \"max(step(0.985, fract(p.x / 1.2)), step(0.985, fract(p.z / 1.2)))\"), (\"r\", \"length(p.xz)\"), (\"way\", \"step(abs(abs(p.z + 0.0) - 1.9), 0.035) * step(-2.2, p.x)\")], color: \"mix(mix({0}, {1}, g), {2}, max(way, step(abs(r - 1.42), 0.02)))\", cel: Some((shade: \"lit * #7f7ba0\", ink: \"0\"))),
    ],
    parts: [
{parts}
{pp}
{3}
{4}
{5}
        (name: \"sign\", pieces: [(name: \"s\", box: (0.03, 1.25, 1.25), color: Some({6}), material: \"sign\", collide: false), (name: \"solid\", box: (0.03, 1.25, 1.25), render: false)]),
    ],
    spawn: [
        (components: {{\"Name\": \"camera\", \"Transform\": (pos: (6, 1.2, 0)), \"Camera\": (target: (0, 1.15, 0), fov_y_deg: 24)}}),
        (components: {{\"Name\": \"floor\", \"Transform\": (pos: (0, -0.5, 0)), \"Shape\": (box: (14, 0.5, 14)), \"Material\": (color: (0.1, 0.1, 0.15), shader: \"floor\")}}),
        (components: {{\"Name\": \"room\", \"Transform\": (pos: (0, 0, 0)), \"Shape\": (part: \"room\")}}),
        (components: {{\"Name\": \"sign\", \"Transform\": (pos: (-3.02, 2.45, -0.80)), \"Shape\": (part: \"sign\")}}),
        (components: {{\"Name\": \"arm1\", \"Transform\": (pos: (-0.98, 0, 1.30), rot: (0, 0.30, 0, 0.954)), \"Shape\": (part: \"arm1\"), \"Animator\": (clip: \"works\")}}),
        (components: {{\"Name\": \"arm2\", \"Transform\": (pos: (-1.35, 0, -2.75), rot: (0, -0.62, 0, 0.785)), \"Shape\": (part: \"arm2\"), \"Animator\": (clip: \"works\")}}),
        {spawn}(components: {{\"Name\": \"unit\", \"Transform\": (pos: ({7}, {8}, {9})), \"Shape\": (part: \"unit\"), \"Animator\": (clip: \"shown\")}}),
        (components: {{\"Name\": \"pilot\", \"Transform\": (pos: ({10}, 0.75, {11})), \"Shape\": (part: \"pilot\"), \"Animator\": (clip: \"still\")}}),
    ],
)
",
        hex(floor), hex(mix(floor, [0; 3], 0.4)), hex(mix(t.main, floor, 0.15)), room(&t), arm("arm1", &t, 0.0), arm("arm2", &t, 4.1), rgb(mix(t.wall, t.deep, 0.1)), UNIT[0], STAND + tall / 2.0, UNIT[2], PILOT[0], PILOT[2],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::League;

    #[test]
    fn the_garage_can_be_built_for_anybody() {
        crate::plug_in();
        let l = League::found(3);
        let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        for (u, club) in [(3, Some(0)), (77, Some(5)), (140, None)] {
            let d = Dressed::of(&l, u);
            let s = russet_core::scene::Scene::load_text(&scenes.join("garage.ron").to_string_lossy(), &text(&d, club, "tex/star_0.png")).unwrap();
            let mut app = russet_core::App::from_scene(s).unwrap();
            (0..30).for_each(|_| app.frame(1_000_000_000 / 60));
        }
        let _ = Suit([[0; 3]; 3]);
    }
}
