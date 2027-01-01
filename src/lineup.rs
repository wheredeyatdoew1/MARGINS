//! Pictures of pilots side by side, to look at how they are made (`margins crew`).

use glam::{Quat, Vec3};
use margins::clay::Rgb;
use margins::crew::{self, Figure, Look, Stance, Suit};
use margins::faces::{Face, LIBRARY};
use margins::forge::Paint;
use russet_core::App;
use russet_core::scene::Scene;
use russet_render::inset::{Inset, Piece};
use russet_render::{Gpu, GpuOptions, Renderer, UiShape, View};

/// Somebody to show: who, whose colours, how they stand, and which face they make.
pub struct Who {
    pub look: Look,
    pub club: usize,
    pub away: bool,
    pub stance: Stance,
    pub face: &'static str,
}

fn who(club: usize, stance: usize, face: &'static str, look: Look) -> Who {
    Who { look: Look { made: 1, ..look }, club, away: false, stance: Stance::Stands(stance), face }
}

/// Twelve who are as different as they get.
pub fn cast() -> Vec<Who> {
    let l = Look::default();
    vec![
        who(0, 1, "smirk", Look { face: 1, hair: 1, tint: 3, dip: 2, second: 5, eyes: 4, eye: 0, brow: 1, skin: 1, cut: 0, gear: 0, build: 1, ..l }),
        who(1, 2, "grin", Look { woman: true, face: 0, hair: 8, tint: 8, dip: 1, second: 4, eyes: 0, eye: 4, brow: 0, lash: 1, shadow: 3, lips: 0, skin: 6, cut: 3, gear: 3, ears: 2, bare: true, ..l }),
        who(2, 0, "bored", Look { face: 3, hair: 6, tint: 0, dip: 1, second: 14, eyes: 2, eye: 7, brow: 2, skin: 7, cut: 5, gear: 0, ears: 1, ..l }),
        who(3, 3, "shout", Look { woman: true, face: 1, hair: 9, tint: 9, dip: 2, second: 14, eyes: 1, eye: 3, brow: 2, lash: 2, shadow: 6, skin: 2, cut: 4, gear: 3, mark: 4, bare: true, ears: 1, ..l }),
        who(4, 0, "calm", Look { woman: true, face: 0, hair: 11, tint: 6, dip: 1, second: 13, eyes: 3, eye: 1, brow: 0, lash: 3, shadow: 2, lips: 3, skin: 0, cut: 1, gear: 0, ears: 3, ..l }),
        who(5, 1, "laugh", Look { face: 2, hair: 5, tint: 1, eyes: 0, eye: 4, brow: 1, skin: 5, cut: 2, gear: 0, build: 2, freckles: 2, ..l }),
        who(6, 2, "smirk", Look { woman: true, face: 2, hair: 2, tint: 15, dip: 0, second: 4, eyes: 1, eye: 6, brow: 3, lash: 1, shadow: 4, lips: 2, skin: 3, cut: 0, gear: 2, bare: true, ears: 3, ..l }),
        who(7, 3, "focus", Look { face: 1, hair: 0, tint: 7, dip: 1, second: 6, eyes: 4, eye: 6, brow: 1, skin: 4, cut: 1, gear: 1, build: 2, mark: 3, ..l }),
        who(0, 0, "smirk", Look { woman: true, face: 3, hair: 10, tint: 12, dip: 2, second: 10, eyes: 2, eye: 5, brow: 2, lash: 1, shadow: 1, lips: 4, skin: 5, cut: 5, gear: 3, ears: 2, ..l }),
        who(2, 2, "grin", Look { woman: true, face: 2, hair: 4, tint: 11, dip: 1, second: 9, eyes: 3, eye: 3, brow: 3, lash: 2, shadow: 5, skin: 7, cut: 2, gear: 2, bare: true, freckles: 1, wear: 1, ..l }),
        who(5, 3, "glare", Look { face: 0, hair: 13, tint: 4, dip: 1, second: 8, eyes: 1, eye: 2, brow: 3, skin: 2, cut: 4, gear: 0, ears: 1, wear: 3, bare: true, ..l }),
        who(4, 1, "calm", Look { woman: true, face: 1, hair: 7, tint: 5, dip: 2, second: 8, eyes: 0, eye: 6, brow: 0, lash: 1, shadow: 0, lips: 1, skin: 4, cut: 0, gear: 0, mark: 1, ..l }),
    ]
}

fn colors(w: &Who) -> [Rgb; 3] {
    let p = Paint::club(w.club, w.away);
    [p.base, p.second, p.third]
}

/// The pieces of a figure that stands at `at`, turned by so many degrees.
pub fn pieces(f: &Figure, model: u32, at: Vec3, yaw: f32, cell: usize) -> Vec<Piece> {
    let q = Quat::from_rotation_y(yaw.to_radians());
    let base = Piece { model, at, turn: q, ..Default::default() };
    let h = f.held;
    let head = Quat::from_rotation_y(h.y.to_radians()) * Quat::from_rotation_z(h.z.to_radians()) * Quat::from_rotation_x(h.x.to_radians());
    let on = Piece { at: at + q * (f.neck - head * f.neck), turn: q * head, ..base };
    let c = [(cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.2];
    vec![Piece { part: f.body, shine: 0.10, ..base }, Piece { part: f.skull, shine: 0.45, ..on }, Piece { part: f.face, cells: [c, c], facing: 0.10, shine: 0.10, ..on }]
}

pub fn lit(size: [f32; 2], fine: f32, view: View) -> Inset {
    Inset {
        size, fine, view, through: true,
key: Vec3::new(0.72, 0.52, 0.46).normalize(), rim: Vec3::new(-0.62, 0.50, -0.60),
        ink_wide: 0.0, real: Some(crate::stand::real(Vec3::new(0.0, 0.9, 0.0), 2.0)), ..Default::default()
    }
}

pub fn film(size: (u32, u32), out: &str, only: &[u64]) -> Result<Vec<String>, String> {
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 1);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut app = App::from_scene(Scene::from_ron("(name: \"none\", spawn: [(components: { \"Transform\": (pos: (0, 1, 3)), \"Camera\": (target: (0, 90, 0), fov_y_deg: 20.0) })])")?)?;
    let view = View::from_world(&app.world);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let all = cast();
    let mut made = Vec::new();
    let t = std::time::Instant::now();
    for c in &all {
        let f = crew::build(&c.look, &Suit(colors(c)), c.stance);
        let set: Vec<_> = LIBRARY.iter().map(|f| (*f, false)).collect();
        let image = crew::picture(&c.look, &set, c.club, 384);
        let n = f.clay.idx.len() / 3;
        let Figure { clay, body, skull, face, swings, neck, held, locks, specs, .. } = f;
        let m = clay.model(Some(image));
        let k = r.add_model(&m).ok_or("no room")?;
        made.push((Figure { clay: Default::default(), body, skull, face, swings, neck, held, locks, specs, limbs: Vec::new() }, k, n));
    }
    eprintln!("[margins] {} pilots in {:?}, about {} triangles each", all.len(), t.elapsed(), made.iter().map(|m| m.2).sum::<usize>() / made.len());
    let mut written = Vec::new();
    let mut shoot = |r: &mut Renderer, name: String, shapes: Vec<UiShape>, insets: Vec<Inset>| -> Result<(), String> {
        r.shapes = shapes;
        r.insets = insets;
        r.render(&mut app.world, &view).ok_or("no picture came out")?;
        let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
        let path = std::path::Path::new(out).join(name);
        russet_render::write_png(&path, size.0, size.1, &px)?;
        written.push(path.display().to_string());
        Ok(())
    };
    let panel = |c: Rgb, x: f32, y: f32, w: f32, h: f32| UiShape::panel(x, y, w, h, 0.0, [c[0], c[1], c[2], 255]);
    let picked = |k: u64| only.is_empty() || only.contains(&k);
    // Six to a picture, from the front; then from behind.
    for (page, (from, yaw)) in [(0, 0.0f32), (6, 0.0), (0, 152.0), (6, 152.0)].into_iter().enumerate() {
        if !picked(page as u64) {
            continue;
        }
        let mut shapes = vec![panel([0xe9, 0xe6, 0xf0], 0.0, 0.0, w, h)];
        let one = w / 6.0;
        let v = View { eye: Vec3::new(15.0, 1.15, 0.0), target: Vec3::new(0.0, 0.93, 0.0), fov_y_deg: 7.9, near: 1.0, far: 40.0 };
        let mut inset = lit([w, h], 2.0, v);
        let high = 15.0 * (7.9f32 * 0.5).to_radians().tan() * 2.0;
        for i in 0..6 {
            let c = colors(&all[from + i]);
            let p = Paint::club(all[from + i].club, false);
            let x = i as f32 * one;
            shapes.push(panel(if i % 2 == 0 { margins::clay::mix(c[1], [255; 3], 0.25) } else { margins::clay::mix(p.dark, c[1], 0.25) }, x, 0.0, one, h));
            shapes.push(panel(c[0], x, h * 0.82, one, h * 0.18));
            let z = ((i as f32 + 0.5) * one - w * 0.5) / h * high;
            let (f, k, _) = &made[from + i];
            // (Seen from ahead, right is on the left.)
            inset.pieces.extend(pieces(f, *k, Vec3::new(0.0, 0.0, -z), yaw + if yaw == 0.0 { [8.0, -10.0, 12.0, 0.0, -14.0, 6.0][i] } else { 0.0 }, LIBRARY.iter().position(|q| q.name == all[from + i].face).unwrap_or(0)));
        }
        shapes.push(UiShape { picture: 1, ..panel([255; 3], 0.0, 0.0, w, h) });
        shoot(&mut r, format!("crew{page}.png"), shapes, vec![inset])?;
    }
    // Faces: everybody close, then all the faces of two.
    if picked(4) || picked(5) || picked(7) {
        for (page, list) in [(4u64, (0..12).map(|i| (i, LIBRARY.iter().position(|q| q.name == all[i].face).unwrap_or(0))).collect::<Vec<_>>()), (5, [(0usize, "smirk"), (0, "glare"), (0, "grit"), (6, "calm"), (6, "grin"), (6, "shout"), (3, "sulk"), (3, "focus"), (3, "shout"), (8, "smirk"), (8, "laugh"), (8, "gasp")].iter().map(|(i, n)| (*i, LIBRARY.iter().position(|q| q.name == *n).unwrap_or(0))).collect()), (7, (0..12).map(|i| (i, LIBRARY.iter().position(|q| q.name == all[i].face).unwrap_or(0))).collect())] {
            if !picked(page) {
                continue;
            }
            let (cw, ch) = (w / 6.0, h / 2.0);
            let mut shapes = Vec::new();
            let mut insets = Vec::new();
            for (i, (who, cell)) in list.into_iter().enumerate() {
                let (x, y) = ((i % 6) as f32 * cw, (i / 6) as f32 * ch);
                let c = colors(&all[who]);
                shapes.push(panel(margins::clay::mix(c[(i + i / 6) % 2], [255; 3], 0.12), x, y, cw, ch));
                shapes.push(UiShape { picture: i as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let (f, k, _) = &made[who];
                let mid = f.neck + Vec3::new(0.0, 0.185, 0.0);
                let q = Quat::from_rotation_y((if page == 7 { [72.0f32, -84.0, 80.0, -72.0, 88.0, -78.0] } else { [16.0f32, -18.0, 14.0, -12.0, 18.0, -15.0] }[i % 6] * if page == 7 && i > 5 { -1.0 } else { 1.0 }).to_radians());
                let side = if page == 7 { Vec3::Z * (q * Vec3::X).z * 0.06 } else { Vec3::ZERO };
                let mut v = lit([cw, ch], 2.0, View { eye: mid + side + Vec3::new(4.2, 0.10, 0.0), target: mid + side, fov_y_deg: if page == 7 { 11.4 } else { 10.4 }, near: 0.5, far: 20.0 });
                v.pieces = pieces(f, *k, Vec3::ZERO, 0.0, cell).into_iter().map(|p| Piece { at: mid + q * (p.at - mid), turn: q * p.turn, ..p }).collect();
                insets.push(v);
            }
            shoot(&mut r, format!("crew{page}.png"), shapes, insets)?;
        }
    }
    // What is worn before the eyes, from ahead and from the side; then an outfit from near by; then every hair with glasses.
    // (11 and 12: the hair that is a man's, from ahead and from behind.)
    for page in [8u64, 9, 10, 11, 12, 13, 15, 16, 17] {
        if !picked(page) {
            continue;
        }
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for i in 0..12u8 {
            let look = if page == 8 {
                Look { made: 1, woman: i % 2 == 0, face: i / 4 % 3 + i % 2, hair: [13, 2, 7, 1][i as usize % 4], tint: 4 + i, gear: 3, skin: i % 8, wear: [1, 2, 1, 2, 1, 2, 3, 4, 1, 2, 3, 4][i as usize], cut: i % 6, ..Look::default() }
            } else if page > 14 {
                // (Every hair with the headset.)
                Look { made: 1, face: i % 4, hair: ((page as u8 - 15) * 12 + i) % crew::HAIR.len() as u8, tint: 4 + i, gear: 0, skin: i % 8, ..Look::default() }
            } else if page > 10 {
                Look { made: 1, face: [1, 1, 3, 2][i as usize % 4], hair: if page == 13 { 26 + i % 2 } else { 14 + i }, tint: [0, 1, 0, 2, 0, 7, 3, 4, 1, 0, 2, 5][i as usize], dip: [0, 1, 2, 0, 3, 1, 2, 0, 3, 1, 0, 2][i as usize], second: 5, gear: 3, brow: 1, skin: [2, 6, 1, 7, 5, 0, 3, 1, 6, 4, 7, 0][i as usize], ..Look::default() }
            } else if page == 10 {
                Look { made: 1, woman: i % 2 == 0, face: i % 4, hair: i + 1, tint: 4 + i, dip: 2, second: 5, gear: 3, skin: i % 8, wear: 1 + i % 2, ..Look::default() }
            } else {
                Look { made: 1, woman: i % 2 == 0, build: i / 2 % 3, face: i % 4, hair: [13, 8, 4, 0][i as usize % 4], tint: 5 + i, gear: 3, skin: [0, 3, 5, 7][i as usize % 4], cut: 3, bare: i % 3 == 0, ..Look::default() }
            };
            let club = i as usize % 8;
            let p = Paint::club(club, false);
            let mut f = crew::build(&look, &Suit([p.base, p.second, p.third]), Stance::Stands(i as usize % 4));
            let k = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&look, &[(LIBRARY[0], false)], club, 384)))).ok_or("no room")?;
            let (cw, ch) = (w / 6.0, h / 2.0);
            let (x, y) = ((i % 6) as f32 * cw, (i / 6) as f32 * ch);
            shapes.push(panel(if (i % 6 + i / 6) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
            shapes.push(UiShape { picture: i as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
            let mid = f.neck + if page != 9 { Vec3::new(if page == 8 { 0.05 } else { 0.0 }, 0.16, 0.0) } else { Vec3::new(0.0, -0.02, 0.0) };
            let q = Quat::from_rotation_y([20.0f32, -35.0, 62.0, -90.0, 90.0, -62.0][i as usize % 6].to_radians() * [1.0, 0.7, 0.3, 0.8, 1.0, 1.5, 0.0, 0.5, 0.5, 0.5][page as usize - 8] + if page == 12 { 2.6 } else { 0.0 });
            let mut v = lit([cw, ch], 2.0, View { eye: mid + Vec3::new(4.2, if page == 9 { 0.7 } else { 0.0 }, 0.0), target: mid, fov_y_deg: [9.0, 7.6, 10.5, 10.5, 10.5, 10.5, 0.0, 10.5, 10.5, 10.5][page as usize - 8], near: 0.5, far: 20.0 });
            v.pieces = pieces(&f, k, Vec3::ZERO, 0.0, 0).into_iter().map(|p| Piece { at: mid + q * (p.at - mid), turn: q * p.turn, ..p }).collect();
            insets.push(v);
        }
        shoot(&mut r, format!("crew{page}.png"), shapes, insets)?;
    }
    // Whatever grows on a face, from two sides.
    if picked(23) {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for b in 0..7u8 {
            let look = Look { made: 1, beard: (b + 1) % crew::BEARDS.len() as u8, face: [1, 3, 2, 0][b as usize % 4], hair: [14, 16, 0, 23, 13, 17, 1][b as usize], tint: [0, 1, 2, 3, 0, 1, 6][b as usize], gear: 3, skin: b, brow: 1, eyes: b % 5, ..Look::default() };
            let mut f = crew::build(&look, &Suit([[70, 120, 220], [240, 240, 240], [230, 140, 40]]), Stance::Stands(5));
            let m = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&look, &[(LIBRARY[[0, 11, 15][b as usize % 3]], false)], 0, 384)))).ok_or("no room")?;
            for side in 0..2 {
                let (cw, ch) = (w / 7.0, h / 2.0);
                let (x, y) = (b as f32 * cw, side as f32 * ch);
                shapes.push(panel(if (b as i32 + side) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let mid = f.neck + Vec3::new(0.0, 0.13, 0.0);
                let q = Quat::from_rotation_y(if side == 0 { 0.15 } else { 1.0 });
                let mut v = lit([cw, ch], 2.0, View { eye: mid + Vec3::new(4.2, 0.0, 0.0), target: mid, fov_y_deg: 8.4, near: 0.5, far: 20.0 });
                v.pieces = pieces(&f, m, Vec3::ZERO, 0.0, 0).into_iter().map(|p| Piece { at: mid + q * (p.at - mid), turn: q * p.turn, ..p }).collect();
                insets.push(v);
            }
        }
        shoot(&mut r, "crew23.png".into(), shapes, insets)?;
    }
    // Whoever a league comes up with: eight who are "she", eight who are "he" and sixteen who are neither.
    if picked(24) {
        use margins::league::{names, people};
        let mut rng = russet_core::components::Rng::stream(5, "people");
        let all: Vec<people::Person> = (1..400).map(|u| people::born(u, &mut rng, people::ALL[u as usize % people::ALL.len()], 24, 0.0)).collect();
        let of = |says: &'static str, n: usize| all.iter().filter(move |p| p.own.says == says).take(n);
        let who: Vec<&people::Person> = of(names::SHE, 8).chain(of(names::HE, 8)).chain(of(names::THEY, 16)).collect();
        for (page, who) in who.chunks(16).enumerate() {
            let (mut shapes, mut insets) = (Vec::new(), Vec::new());
            for (i, p) in who.iter().enumerate() {
                println!("{}, {}", [&p.own.prefix, &p.first, &p.own.second, &p.own.middle, &p.last, &p.own.suffix].into_iter().filter(|x| !x.is_empty()).cloned().collect::<Vec<_>>().join(" "), p.own.says);
                let mut f = crew::build(&p.look, &Suit([[70, 120, 220], [240, 240, 240], [230, 140, 40]]), Stance::Stands(i % 4));
                let m = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&p.look, &[(LIBRARY[0], false)], 0, 256)))).ok_or("no room")?;
                let (cw, ch) = (w / 8.0, h / 2.0);
                let (x, y) = ((i % 8) as f32 * cw, (i / 8) as f32 * ch);
                shapes.push(panel(if (i + i / 8) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let mut v = lit([cw, ch], 2.0, View { eye: Vec3::new(9.0, 1.05, 0.0), target: Vec3::new(0.0, 0.85, 0.0), fov_y_deg: 11.6, near: 0.5, far: 20.0 });
                v.pieces = pieces(&f, m, Vec3::ZERO, 10.0, 0);
                insets.push(v);
            }
            shoot(&mut r, format!("crew24_{page}.png"), shapes, insets)?;
        }
    }
    // Every way to stand, from ahead and from the side.
    if picked(22) {
        for half in 0..2usize {
            let (mut shapes, mut insets) = (Vec::new(), Vec::new());
            for i in 0..16 {
                let (k, side) = (half * 8 + i / 2, i % 2 == 1);
                if k >= crew::STANCES.len() {
                    break;
                }
                let look = Look { made: 1, gear: 0, hair: 13, tint: 4, bare: false, woman: k % 2 == 0, build: k as u8 % 3, cut: k as u8 % 6, skin: 2, ..Look::default() };
                let mut f = crew::build(&look, &Suit([[70, 120, 220], [240, 240, 240], [230, 140, 40]]), Stance::Stands(k));
                let m = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&look, &[(LIBRARY[0], false)], 0, 256)))).ok_or("no room")?;
                let (cw, ch) = (w / 8.0, h / 2.0);
                let (x, y) = ((i % 8) as f32 * cw, (i / 8) as f32 * ch);
                shapes.push(panel(if (i / 2 + i / 8) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let mut v = lit([cw, ch], 2.0, View { eye: Vec3::new(9.0, 1.05, 0.0), target: Vec3::new(0.0, 0.85, 0.0), fov_y_deg: 11.6, near: 0.5, far: 20.0 });
                v.pieces = pieces(&f, m, Vec3::ZERO, if side { 62.0 } else { 8.0 }, 0);
                insets.push(v);
            }
            shoot(&mut r, format!("crew22_{half}.png"), shapes, insets)?;
        }
    }
    // Hands: closed, pointing, two up, holding; on the palm's side, on the thumb's, and on the fingers'.
    if picked(14) {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for (g, grip) in [crew::FIST, crew::POINT, crew::PEACE, crew::HOLD].into_iter().enumerate() {
            let mut p = crew::pose(Stance::Stands(1));
            p.hands[0] = (Vec3::new(0.20, 1.15, 0.30), Vec3::new(0.0, -1.0, 0.4), Vec3::Y, Vec3::NEG_X, grip);
            let look = Look { made: 1, gear: 3, bare: true, skin: 2, ..Look::default() };
            let mut f = crew::body(&look, &Suit([[120, 90, 200]; 3]), &p, false, &[]);
            let k = r.add_model(&std::mem::take(&mut f.clay).model(None)).ok_or("no room")?;
            for (j, from) in [Vec3::new(1.0, 0.1, 0.0), Vec3::new(0.45, 0.15, 1.0), Vec3::new(0.65, 0.1, -1.0)].into_iter().enumerate() {
                let (cw, ch) = (w / 4.0, h / 3.0);
                let (x, y) = (g as f32 * cw, j as f32 * ch);
                shapes.push(panel(if (g + j) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let mid = Vec3::new(0.20, 1.19, 0.30);
                let mut v = lit([cw, ch], 2.0, View { eye: mid + from.normalize() * 2.0, target: mid, fov_y_deg: 6.4, near: 0.2, far: 20.0 });
                v.pieces = vec![Piece { model: k, part: f.body, ..Default::default() }];
                insets.push(v);
            }
        }
        shoot(&mut r, "crew14.png".into(), shapes, insets)?;
    }
    // The heads by themselves: four shapes from three sides, and with their hair.
    if picked(6) {
        let mut shapes = vec![panel([0x24, 0x22, 0x30], 0.0, 0.0, w, h)];
        let mut insets = Vec::new();
        for face in 0..4u8 {
            let look = Look { made: 1, woman: face % 2 == 0, face, hair: 255, gear: 3, skin: [1, 3, 0, 5][face as usize], eyes: [0, 4, 3, 1][face as usize], eye: face, lash: [1, 0, 2, 0][face as usize], brow: 1, shadow: [1, 0, 2, 0][face as usize], bare: true, cut: 3, ..Look::default() };
            let mut f = crew::build(&look, &Suit([[210, 210, 216]; 3]), Stance::Stands(0));
            let k = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&look, &[(LIBRARY[0], false)], 0, 384)))).ok_or("no room")?;
            let still = Figure { held: Vec3::ZERO, ..f };
            for (j, yaw) in [0.0f32, -38.0, -90.0].into_iter().enumerate() {
                let (cw, ch) = (w / 4.0, h / 3.0);
                let i = j * 4 + face as usize;
                let (x, y) = ((i % 4) as f32 * cw, (i / 4) as f32 * ch);
                shapes.push(panel(if (i % 4 + i / 4) % 2 == 0 { [0x34, 0x32, 0x46] } else { [0x44, 0x40, 0x5c] }, x, y, cw, ch));
                shapes.push(UiShape { picture: face as u32 * 3 + j as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                let mid = still.neck + Vec3::new(0.02, 0.17, 0.0);
                let q = Quat::from_rotation_y(yaw.to_radians());
                let mut v = lit([cw, ch], 2.0, View { eye: mid + Vec3::new(4.2, 0.0, 0.0), target: mid, fov_y_deg: 7.2, near: 0.5, far: 20.0 });
                v.pieces = pieces(&still, k, Vec3::ZERO, 0.0, 0).into_iter().map(|p| Piece { at: mid + q * (p.at - mid), turn: q * p.turn, ..p }).collect();
                insets.push(v);
            }
        }
        shoot(&mut r, "crew6.png".into(), shapes, insets)?;
    }
    // All that a face can be put together from: eyes, mouths, brows, and what else there is.
    for page in 18..22u64 {
        if !picked(page) {
            continue;
        }
        use margins::faces::{EXTRA, FLUSH, FROWNS, LOOKS, MOUTHS, Own};
        let n = [LOOKS.len(), MOUTHS.len(), FROWNS.len() + FLUSH.len() + EXTRA.len(), 25][page as usize - 18];
        let list: Vec<(Face, bool)> = (0..n as u8).map(|i| {
            let o = Own { on: 1, ..Own::default() };
            (match page {
                18 => Own { eyes: i, ..o },
                19 => Own { mouth: i, ..o },
                20 if i < 10 => Own { brows: i, ..o },
                20 if i < 15 => Own { flush: i - 10, ..o },
                20 => Own { extra: 1 << (i - 15), ..o },
                _ => Own { eyes: (i * 7 + 3) % 25, mouth: (i * 11 + 13) % 25, brows: i * 3 % 10, flush: i % 5, extra: if i % 3 == 0 { 1 << (i % 8) } else { 0 }, ..o },
            }.face(), false)
        }).collect();
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        let (cw, ch) = (w / 7.0, h / 4.0);
        for (part, some) in list.chunks(16).enumerate() {
            let look = Look { made: 1, woman: page % 2 == 0, face: 1, hair: 13, gear: 3, skin: 1, eyes: (page % 5) as u8, eye: 1, tint: 9, lash: (page % 2) as u8, brow: 1, ..Look::default() };
            let mut f = crew::build(&look, &Suit([[210, 210, 216]; 3]), Stance::Stands(0));
            let k = r.add_model(&std::mem::take(&mut f.clay).model(Some(crew::picture(&look, some, 0, 384)))).ok_or("no room")?;
            for j in 0..some.len() {
                let i = part * 16 + j;
                let (x, y) = ((i % 7) as f32 * cw, (i / 7) as f32 * ch);
                shapes.push(panel(if (i % 7 + i / 7) % 2 == 0 { [0xb8, 0xb4, 0xc6] } else { [0xcb, 0xc8, 0xd6] }, x, y, cw, ch));
                // (Only so many pictures in one: the rest is another call.)
                let mid = f.neck + Vec3::new(0.0, 0.17, 0.0);
                let mut v = lit([cw, ch], 2.0, View { eye: mid + Vec3::new(4.2, 0.0, 0.0), target: mid, fov_y_deg: 5.6, near: 0.5, far: 20.0 });
                v.pieces = pieces(&f, k, Vec3::ZERO, 0.0, j);
                shapes.push(UiShape { picture: (insets.len() % 14) as u32 + 1, ..panel([255; 3], x, y, cw, ch) });
                insets.push(v);
            }
        }
        for (part, (s, i)) in shapes.chunks(28).zip(insets.chunks(14)).enumerate() {
            shoot(&mut r, format!("crew{page}_{part}.png"), s.to_vec(), i.to_vec())?;
        }
    }
    Ok(written)
}

/// Units that celebrate, six moments of each: as the garage shows them.
pub fn parties(size: (u32, u32), out: &str) -> Result<Vec<String>, String> {
    margins::plug_in();
    margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 1);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut app = App::from_scene(Scene::from_ron("(name: \"none\", spawn: [(components: { \"Transform\": (pos: (0, 1, 3)), \"Camera\": (target: (0, 90, 0), fov_y_deg: 20.0) })])")?)?;
    let view = View::from_world(&app.world);
    let (m, bot) = crate::stand::bot(margins::forge::SQUADS[0][1].1, &Paint::club(0, false), 18, 0.004);
    let k = r.add_model(&m).ok_or("no room")?;
    let (cw, ch) = (size.0 as f32 / 5.0, size.1 as f32 / 3.0);
    let mut written = Vec::new();
    for page in 0..3u32 {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for i in 0..12u32 {
            let kind = page * 12 + i + 1;
            if kind > margins::party::COUNT {
                break;
            }
            let (x, y) = ((i % 5) as f32 * cw, (i / 5) as f32 * ch);
            shapes.push(UiShape { picture: insets.len() as u32 + 1, ..UiShape::panel(x, y, cw, ch, 0.0, [255; 4]) });
            let v = View { eye: Vec3::new(14.0, 1.6, 0.0), target: Vec3::new(0.0, 1.15, 0.0), fov_y_deg: 10.4, near: 0.5, far: 30.0 };
            let mut pieces = Vec::new();
            for j in 0..3 {
                let t = margins::party::lasts(kind) * [0.24, 0.45, 0.72][j];
                let places = bot.unit.celebrates(kind, t, Vec3::new(0.0, 0.0, 1.25 - 1.25 * j as f32), Quat::from_rotation_y(0.35));
                pieces.extend(bot.unit.pieces(k, &places));
            }
            insets.push(crate::stand::lit([cw, ch], v, if i % 2 == 0 { [0x9a, 0xa2, 0xb4] } else { [0xb4, 0xb0, 0xa2] }, pieces));
        }
        r.shapes = shapes;
        r.insets = insets;
        r.render(&mut app.world, &view).ok_or("no picture came out")?;
        let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
        let path = std::path::Path::new(out).join(format!("parties{page}.png"));
        russet_render::write_png(&path, size.0, size.1, &px)?;
        written.push(path.display().to_string());
    }
    Ok(written)
}

/// The heads of units from near by, one of each kind and each from ahead, from the side and from behind, in the paint of
/// `club`: as the pages show them. (On the body of whoever has the number `body` there.)
pub fn heads(size: (u32, u32), out: &str, club: usize, body: Option<u32>) -> Result<Vec<String>, String> {
    use margins::forge::Spec;
    margins::plug_in();
    margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 1);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut app = App::from_scene(Scene::from_ron("(name: \"none\", spawn: [(components: { \"Transform\": (pos: (0, 1, 3)), \"Camera\": (target: (0, 90, 0), fov_y_deg: 20.0) })])")?)?;
    let view = View::from_world(&app.world);
    let (cw, ch) = (size.0 as f32 / 4.0, size.1 as f32 / 3.0);
    let mut written = Vec::new();
    let (number, on) = body.and_then(|n| margins::forge::SQUADS[club].iter().find(|x| x.0 == n)).copied().unwrap_or((18, Spec([0; 7])));
    // (As many small pictures as go into one at a time.)
    for page in 0..margins::forge::HEADS.len().div_ceil(4) as u8 {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for col in 0..4u8 {
            let (m, bot) = crate::stand::bot(Spec(std::array::from_fn(|i| if i == 0 { page * 4 + col } else { on.0[i] })), &Paint::club(club, false), number, 0.0018);
            let k = r.add_model(&m).ok_or("no room")?;
            let at = bot.stands(&margins::forge::SHOWN, 0.0, Vec3::ZERO, Quat::IDENTITY);
            for (row, yaw) in [28.0f32, 90.0, 205.0].into_iter().enumerate() {
                let (x, y) = (col as f32 * cw, row as f32 * ch);
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..UiShape::panel(x, y, cw, ch, 0.0, [255; 4]) });
                let mid = at[2].0 + Vec3::Y * 0.12;
                let way = Quat::from_rotation_y(yaw.to_radians()) * Vec3::new(3.0, 0.25, 0.0);
                let pieces = (0..15).map(|i| Piece { model: k, part: bot.unit.part[i], at: at[i].0 - at[i].1 * bot.unit.at[i], turn: at[i].1, ..Default::default() }).collect();
                insets.push(crate::stand::lit([cw, ch], View { eye: mid + way, target: mid, fov_y_deg: 13.0, near: 0.5, far: 20.0 }, [0x9a, 0xa2, 0xb4], pieces));
            }
        }
        r.shapes = shapes;
        r.insets = insets;
        r.render(&mut app.world, &view).ok_or("no picture came out")?;
        let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
        let path = std::path::Path::new(out).join(format!("heads{page}.png"));
        russet_render::write_png(&path, size.0, size.1, &px)?;
        written.push(path.display().to_string());
    }
    Ok(written)
}

/// Whole units, one of each make with each of the newest heads, from ahead, half from the side and from behind, in the
/// paint of `club` and as they stand or move.
pub fn sets(size: (u32, u32), out: &str, club: usize, pose: usize) -> Result<Vec<String>, String> {
    use margins::forge::Spec;
    margins::plug_in();
    margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 1);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut app = App::from_scene(Scene::from_ron("(name: \"none\", spawn: [(components: { \"Transform\": (pos: (0, 1, 3)), \"Camera\": (target: (0, 90, 0), fov_y_deg: 20.0) })])")?)?;
    let view = View::from_world(&app.world);
    let (cw, ch) = (size.0 as f32 / 5.0, size.1 as f32 / 2.0);
    let mut written = Vec::new();
    let (makes, heads) = (margins::forge::MAKES.len(), margins::forge::HEADS.len());
    let pose = [margins::forge::SHOWN, margins::forge::PROUD, margins::forge::HIP, margins::forge::POISE][pose % 4];
    // (As many small pictures as go into one at a time.)
    for page in 0..2u8 {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for col in 0..5u8 {
            let (m, bot) = crate::stand::bot(Spec::whole(page * 5 + col, { let m = (page * 5 + col) as usize; (if m < 4 { [7, 6, 4, 5][m] } else { heads - makes + m }) as u8 }), &Paint::club((club + col as usize) % 16, false), 18, 0.003);
            let k = r.add_model(&m).ok_or("no room")?;
            let at = bot.stands(&pose, 0.0, Vec3::ZERO, Quat::IDENTITY);
            for (row, yaw) in [28.0f32, 215.0].into_iter().enumerate() {
                let (x, y) = (col as f32 * cw, row as f32 * ch);
                shapes.push(UiShape { picture: insets.len() as u32 + 1, ..UiShape::panel(x, y, cw, ch, 0.0, [255; 4]) });
                let mid = Vec3::Y * 1.02;
                let way = Quat::from_rotation_y(yaw.to_radians()) * Vec3::new(9.0, 0.6, 0.0);
                let pieces = (0..15).map(|i| Piece { model: k, part: bot.unit.part[i], at: at[i].0 - at[i].1 * bot.unit.at[i], turn: at[i].1, ..Default::default() }).collect();
                insets.push(crate::stand::lit([cw, ch], View { eye: mid + way, target: mid, fov_y_deg: 14.5, near: 0.5, far: 30.0 }, [0x9a, 0xa2, 0xb4], pieces));
            }
        }
        r.shapes = shapes;
        r.insets = insets;
        r.render(&mut app.world, &view).ok_or("no picture came out")?;
        let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
        let path = std::path::Path::new(out).join(format!("sets{page}.png"));
        russet_render::write_png(&path, size.0, size.1, &px)?;
        written.push(path.display().to_string());
    }
    Ok(written)
}

/// The clubs of a new league side by side, twelve to a picture: a unit of each, its crest and what it is called.
pub fn teams(size: (u32, u32), out: &str, seed: u64) -> Result<Vec<String>, String> {
    margins::plug_in();
    margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
    margins::brand::deals(seed);
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 1);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut app = App::from_scene(Scene::from_ron("(name: \"none\", spawn: [(components: { \"Transform\": (pos: (0, 1, 3)), \"Camera\": (target: (0, 90, 0), fov_y_deg: 20.0) })])")?)?;
    let view = View::from_world(&app.world);
    let (cw, ch) = (size.0 as f32 / 6.0, size.1 as f32 / 2.0);
    let mut written = Vec::new();
    for page in 0..2 {
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        for i in 0..12 {
            let c = page * 12 + i;
            let (number, spec) = margins::forge::SQUADS[c][3 + c % 5];
            let (m, bot) = crate::stand::bot(spec, &Paint::club(c, false), number, 0.003);
            let k = r.add_model(&m).ok_or("no room")?;
            let at = bot.stands(&margins::forge::SHOWN, 0.0, Vec3::ZERO, Quat::IDENTITY);
            let (x, y) = ((i % 6) as f32 * cw, (i / 6) as f32 * ch);
            let club = &margins::stage::CLUBS[c];
            let hue = margins::brand::hues(c);
            shapes.push(UiShape::panel(x, y + ch - 70.0, cw, 70.0, 0.0, [hue[0][0], hue[0][1], hue[0][2], 255]));
            shapes.push(UiShape { picture: insets.len() as u32 + 1, ..UiShape::panel(x, y, cw, ch - 70.0, 0.0, [255; 4]) });
            crate::kit::logo(&mut shapes, c as u8, x + 60.0, y + 60.0, 100.0, 1.0);
            let ink = crate::kit::on(hue[0]);
            for (j, t) in [&club.town, &club.name].into_iter().enumerate() {
                let f = crate::kit::Face::Bold.at([13.0, 20.0][j]);
                crate::kit::mid(&mut shapes, crate::kit::fit(f, t, cw - 20.0), t, x + 12.0, y + ch - 50.0 + 26.0 * j as f32, crate::kit::see(ink, 1.0));
            }
            let way = Quat::from_rotation_y(24f32.to_radians()) * Vec3::new(9.0, 0.8, 0.0);
            let pieces = (0..15).map(|i| Piece { model: k, part: bot.unit.part[i], at: at[i].0 - at[i].1 * bot.unit.at[i], turn: at[i].1, ..Default::default() }).collect();
            insets.push(crate::stand::lit([cw, ch - 70.0], View { eye: Vec3::Y * 0.98 + way, target: Vec3::Y * 0.98, fov_y_deg: 14.5, near: 0.5, far: 30.0 }, [0x9a, 0xa2, 0xb4], pieces));
        }
        r.shapes = shapes;
        r.insets = insets;
        crate::kit::hand_over(&mut r, true);
        r.render(&mut app.world, &view).ok_or("no picture came out")?;
        let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
        let path = std::path::Path::new(out).join(format!("teams{page}.png"));
        russet_render::write_png(&path, size.0, size.1, &px)?;
        written.push(path.display().to_string());
    }
    Ok(written)
}
