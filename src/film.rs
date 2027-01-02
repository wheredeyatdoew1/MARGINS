//! Pictures of a play without a window: `margins film`.

use crate::eye::Eye;
use crate::kit::Wipe;
use crate::replay::Replay;
use crate::steps::Steps;
use crate::ui::Ui;
use margins::play::Play;
use russet_core::App;
use crate::office::{Do, Event, Office, Page};
use russet_render::{Gpu, GpuOptions, Inset, Renderer, UiShape, View};

pub struct Film {
    pub frames: u64,
    /// Which frames are written.
    pub shots: Vec<u64>,
    pub size: (u32, u32),
    pub out: String,
    /// Seen from the sideline, without the interface.
    pub beside: bool,
    /// Only this one (slot), from there.
    pub on: Option<u32>,
    /// With the menu open; or this page of the settings.
    pub menu: bool,
    pub sets: Option<usize>,
    pub bench: bool,
    /// Which camera the game and its replays are seen from; and the replay as a theater, flown by itself.
    pub cam: usize,
    pub theater: bool,
}

/// How long each part of a picture takes to draw, the middle one of so many.
fn times(r: &mut Renderer, app: &mut App, view: &View) {
    let mut all: std::collections::BTreeMap<&'static str, Vec<u64>> = Default::default();
    let began = std::time::Instant::now();
    for _ in 0..13 {
        r.render(&mut app.world, view);
        let mut one: std::collections::BTreeMap<&'static str, u64> = Default::default();
        r.pass_times().iter().for_each(|(k, t)| *one.entry(*k).or_default() += t);
        one.insert("all", r.pass_times().iter().map(|x| x.1).sum());
        one.into_iter().for_each(|(k, t)| all.entry(k).or_default().push(t));
    }
    eprintln!("[margins] ms a picture, by the clock: {:.1}", began.elapsed().as_secs_f64() * 1000.0 / 13.0);
    let mut all: Vec<_> = all.into_iter().map(|(k, mut t)| { t.sort(); (t[t.len() / 2] as f64 * 1e-6, k) }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    eprintln!("[margins] ms: {}", all.iter().take(16).map(|(t, k)| format!("{k} {t:.1}")).collect::<Vec<_>>().join(", "));
}

#[allow(clippy::too_many_arguments)]
fn shot(r: &mut Renderer, app: &mut App, f: &Film, n: u64, view: &View, mut shapes: Vec<UiShape>, insets: &[Inset], inside: Option<margins::Id>, more: Vec<russet_render::Board>) -> Result<String, String> {
    crate::kit::plain(&mut shapes);
    r.shapes = shapes;
    // (MARGINS_HOURS: each picture at the next of these times.)
    if let Ok(t) = std::env::var("MARGINS_HOURS") {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let all: Vec<f32> = t.split(',').filter_map(|x| x.parse().ok()).collect();
        crate::light::falls(&mut app.world, all[NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % all.len().max(1)]);
    }
    crate::kit::hand_over(r, false);
    r.insets = insets.to_vec();
    // (MARGINS_EYE=x,y,z,to x,to y,to z,degrees: from there, whatever the camera does. x,y,z,degrees: so far from the ball.)
    let own = std::env::var("MARGINS_EYE").ok().map(|t| t.split(',').filter_map(|x| x.trim().parse().ok()).collect::<Vec<f32>>()).and_then(|v| match v[..] {
        [x, y, z, fov] => crate::lens::ball(&app.world).map(|b| vec![b.x + x, b.y + y, b.z + z, b.x, b.y, b.z, fov]),
        _ => (v.len() == 7).then_some(v),
    });
    // (MARGINS_NEAR=k,degrees: the head of the one in slot k from two metres away, so far round from ahead.)
    // (k,degrees,metres: all of them from so far.)
    let near = std::env::var("MARGINS_NEAR").ok().and_then(|t| { let v: Vec<f32> = t.split(',').filter_map(|x| x.trim().parse().ok()).collect(); Some((*v.first()? as u32, *v.get(1)?, v.get(2).copied())) });
    let own = near.and_then(|(k, yaw, far)| crate::lens::face(&app.world, k).map(|(at, ahead)| {
        if let Some(far) = far {
            let way = glam::Quat::from_rotation_y(yaw.to_radians()) * glam::Vec3::X * far;
            return vec![at.x + way.x, 1.5, at.z + way.z, at.x, 0.75, at.z, 30.0];
        }
        let way = glam::Quat::from_rotation_y(yaw.to_radians()) * glam::Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(glam::Vec3::X) * 2.4;
        vec![at.x + way.x, at.y + 0.2, at.z + way.z, at.x, at.y, at.z, 16.0]
    })).or(own);
    let own = own.map(|v| View { eye: glam::Vec3::new(v[0], v[1], v[2]), target: glam::Vec3::new(v[3], v[4], v[5]), fov_y_deg: v[6], ..*view });
    let view = own.as_ref().unwrap_or(view);
    crate::lens::sun(&mut app.world);
    // (MARGINS_GLASS: what a lens does to it; `shot`: as in a replay.)
    if let Ok(t) = std::env::var("MARGINS_GLASS") {
        r.track(true);
        r.lens = crate::lens::glass(view, if t == "shot" { crate::lens::Taken::Shot } else { crate::lens::Taken::Play }, 1.0 / 60.0);
    }
    let mut screens = crate::screens::Screens::default();
    // (Each has its turn first, so that none is dark.)
    r.boards = screens.show(&app.world, 0.02);
    if !r.boards.is_empty() {
        r.boards.extend(more);
        r.renew_boards();
    }
    crate::kit::hand_over(r, false);
    // (With a shutter the frame before is what it was a moment ago.)
    for _ in 0..if r.boards.is_empty() || r.lens.is_some_and(|l| l.shutter > 0.0) { 0 } else { r.boards.iter().filter(|b| b.view.is_some()).count() } {
        r.render(&mut app.world, view);
    }
    if std::env::var_os("MARGINS_TIMES").is_some() {
        times(r, app, view);
    }
    crate::lens::clear(r, &mut app.world, inside, view.eye, |r, w| r.render(w, view)).ok_or("no picture came out")?;
    let path = std::path::Path::new(&f.out).join(format!("f{n:05}.png"));
    let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
    russet_render::write_png(&path, f.size.0, f.size.1, &px)?;
    Ok(path.display().to_string())
}

/// Runs `app` and draws the frames asked for as the window would show them.
pub fn film(app: &mut App, f: &Film, mut each: impl FnMut(&mut App, u64, &Eye)) -> Result<Vec<String>, String> {
    // (MARGINS_CHECK=1: with Vulkan's own checks, if they are installed.)
    let check = std::env::var_os("MARGINS_CHECK").is_some();
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: check, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, f.size.0, f.size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(&f.out).map_err(|e| e.to_string())?;
    let clubs = app.world.query_ref::<&Play>().next().map_or(margins::stage::FIRST, |p| p.clubs);
    let t = std::time::Instant::now();
    // (MARGINS_BARE: a field and nothing round it, drawn as it once was.)
    let bare = std::env::var_os("MARGINS_BARE").is_some();
    if !bare {
        crate::bowl::rise(app, clubs);
        margins::unit::reads(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"));
        crate::sideline::come(&mut app.world, None);
    }
    eprintln!("[margins] the stadium: {:?}", t.elapsed());
    if !bare {
        // (MARGINS_HOUR: 1 day, 2 dusk, 3 night.)
        crate::light::falls(&mut app.world, crate::light::Hour::of(0).begins());
    }
    let (mut eye, mut ui) = (Eye::new(), Ui::new());
    ui.crew.bring(app.world.query_ref::<&Play>().next().map_or(margins::stage::FIRST, |p| p.clubs));
    ui.crew.take(&mut r, true);
    eye.swap(crate::eye::Cam::ALL[f.cam % 4]);
    let mut steps = Steps::new();
    let mut cockpit = crate::cockpit::Cockpit::default();
    // (MARGINS_QUIET: nothing is shown again.)
    let quiet = std::env::var_os("MARGINS_QUIET").is_some();
    let mut replay = Replay::default();
    replay.takes = if quiet { margins::league::closet::NONE } else { 0 };
    eye.quiet = quiet;
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    let size = (f.size.0 as f32, f.size.1 as f32);
    let mut written = Vec::new();
    let mut opened = 0;
    for n in 1..=f.frames {
        let p = app.world.query_ref::<&Play>().next().copied().unwrap_or_default();
        let mut again = None;
        if !f.beside && (replay.on() || replay.begins(&app.world, &p)) {
            if f.theater && replay.clock > 0.4 && replay.theater.is_none() {
                replay.theater = Some(crate::theater::Theater::new(&replay.seen_from));
            }
            if let Some(mut t) = replay.theater.take() {
                // Up to whoever is nearest, and then through what there is to see.
                opened += 1;
                let every = opened % 90 == 0;
                let fly = crate::pads::Fly { go: [0.0, 0.0, t.hook.is_none() as u32 as f32], view: every && t.hook.is_some(), drop: opened == 540, pace: -((opened == 200) as i32), ..Default::default() };
                let mut turn = [0.0; 2];
                if t.hook.is_none() && opened < 540 {
                    let b = crate::replay::faces(&app.world, replay.who).map_or(glam::Vec3::Y, |x| x.0);
                    let (to, v) = ((b - t.view.eye).normalize(), (t.view.target - t.view.eye).normalize());
                    turn = [crate::lens::around(crate::lens::yaw_of(v), crate::lens::yaw_of(to)) * 0.2, (to.y.asin() - v.y.asin()) * 0.2];
                }
                t.time(&mut replay, &fly, dt);
                replay.lay(&mut app.world);
                let view = t.fly(&app.world, &replay, &fly, turn, dt);
                let shapes = t.draw(&app.world, &p, &replay, size, true);
                replay.theater = Some(t);
                if f.shots.contains(&n) {
                    r.up = replay.up();
                    written.push(shot(&mut r, app, f, n, &view, shapes, &[], replay.inside(), Vec::new())?);
                }
                continue;
            }
            again = replay.show(&mut app.world, dt, false);
        }
        if let Some(view) = again {
            let shapes = ui.replay(&app.world, &p, &replay, size, dt);
            if f.shots.contains(&n) {
                r.up = replay.up();
                ui.crew.take(&mut r, true);
                written.push(shot(&mut r, app, f, n, &view, shapes, &ui.insets, replay.inside(), ui.crew.outlook.boards())?);
            }
            continue;
        }
        each(app, n, &eye);
        app.frame(app.cfg.frame_ns);
        crate::fans::step(&mut app.world, dt);
        crate::sideline::step(&mut app.world, dt, Some(eye.view.eye), false);
        steps.look(&mut app.world);
        let knocks = steps.knocks(&app.world);
        steps.flies(&mut app.world, &knocks);
        let Some(p) = app.world.query_ref::<&Play>().next().copied() else { continue };
        replay.watch(&app.world, &p);
        let shapes = if f.beside {
            eye.beside(&app.world, &p, f.on, dt);
            Vec::new()
        } else {
            // (MARGINS_READS=1: with the play art asked for before every snap; 2: both sides' of it.)
            let reads = std::env::var("MARGINS_READS").unwrap_or_default();
            // (MARGINS_HUDDLE=4: somebody calls their own plays, and takes so long (s) over the first one, on first down.)
            let talks = std::env::var("MARGINS_HUDDLE").ok().and_then(|s| s.parse::<f32>().ok());
            if talks.is_some() && p.chooses == 0 {
                let (e, mut p) = crate::game(app);
                let y = margins::seven::YARD;
                (p.auto, p.chooses, p.mine, p.then_kick, p.then_down, p.then_spot, p.then_first, p.phase) = (0, 1, p.then_club, 0, 1, -25.0 * y, -15.0 * y, margins::play::FRESH);
                app.world.insert(e, p);
            }
            // (MARGINS_CALL=12: the offense goes to this one of its book.)
            if let Some(k) = std::env::var("MARGINS_CALL").ok().and_then(|k| k.parse::<u32>().ok()).filter(|k| p.phase == margins::play::SET && talks.is_none_or(|t| p.clock > t && p.talks != 0) && p.call != margins::books::nth(&p, *k)) {
                let (e, mut p) = crate::game(app);
                p.asks = margins::seven::asks(k, false, false);
                app.world.insert(e, p);
            }
            eye.reads = !reads.is_empty() && p.phase == margins::play::SET;
            ui.watches |= reads == "2";
            eye.follow(&app.world, &p, dt);
            ui.draw(&app.world, &p, &eye, size, dt, f.menu)
        };
        if let Some(who) = eye.inside().filter(|_| !f.beside) {
            cockpit.step(&app.world, &p, &ui.crew, who, &eye.view, dt);
        }
        if !f.shots.contains(&n) {
            continue;
        }
        let mut shapes = shapes;
        if eye.inside().is_some() && !f.beside {
            // (Twice: what was asked for a moment ago is there now.)
            cockpit.take(&mut r, true);
            cockpit.take(&mut r, true);
            if let Some(i) = cockpit.picture(size) {
                crate::stand::behind(&mut shapes, &mut ui.insets, i);
            }
        }
        if f.menu {
            let mut s = crate::pause::Pause::default();
            let g = crate::pause::Game { p: &p, camera: eye.cam.name(), watches: false, league: false, live: false, others: &[] };
            // (MARGINS_SIMS: the list of where to go.)
            if std::env::var_os("MARGINS_SIMS").is_some() {
                s.takes(crate::pause::Does::Sims);
            }
            for dt in [0.0, 3.0] {
                let from = shapes.len();
                s.draw(&mut shapes, &g, size, None, true, dt);
                if dt == 0.0 {
                    shapes.truncate(from);
                }
            }
        }
        if f.bench {
            let mut b = crate::bench::Bench::default();
            b.show();
            b.draw(&mut shapes, &app.world, &p, size, None, true, 0.0);
            b.act(crate::bench::Does::Row(2), &app.world, &p);
            shapes.clear();
            b.draw(&mut shapes, &app.world, &p, size, None, true, 2.0);
            shapes.clear();
            b.draw(&mut shapes, &app.world, &p, size, None, true, 2.0);
            ui.insets.clear();
        }
        if f.sets == Some(17) || f.sets == Some(18) {
            // (MARGINS_BOOK=N: out of this book; MARGINS_TAB=N: by player, and which of them.)
            let at = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok());
            let p = Play { side: (f.sets == Some(18)) as u32, phase: margins::play::SET, kick: at("MARGINS_KICK").unwrap_or(0), then_kick: at("MARGINS_KICK").unwrap_or(0) / 3 * 3, books: [at("MARGINS_BOOK").unwrap_or(0); 2], ..p };
            let mut c = crate::calls::Calls::default();
            c.names = ui.called(&app.world);
            c.turn(&p, Default::default());
            if let Some(t) = at("MARGINS_TAB") {
                c.act(crate::calls::Does::Who, &p);
                c.act(crate::calls::Does::Tab(t as usize), &p);
            }
            c.step(&p, Default::default(), 3.0);
            c.draw(&mut shapes, &p, size, None, true);
        } else if let Some(tab) = f.sets {
            let mut s = crate::settings::Settings::default();
            s.show(true, Default::default());
            s.act(crate::settings::Does::Tab(tab));
            s.act(crate::settings::Does::Row(1));
            shapes.clear();
            s.draw(&mut shapes, size, None, true, 0.0);
            shapes.clear();
            s.draw(&mut shapes, size, None, true, 3.0);
            ui.insets.clear();
        }
        r.up = if f.beside { glam::Vec3::Y } else { eye.up() };
        ui.crew.take(&mut r, true);
        written.push(shot(&mut r, app, f, n, &eye.view, shapes, &ui.insets, if f.beside { None } else { eye.inside() }, ui.crew.outlook.boards())?);
    }
    if check {
        eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    }
    Ok(written)
}

/// `plays` plays of a match, and then pictures of all that is shown between the quarters: each page after so many
/// hundredths of a second (`f.shots`).
pub fn shows(app: &mut App, f: &Film, plays: u32) -> Result<Vec<String>, String> {
    use crate::show::{self, Facts, Kind, Show, Sting, Wants};
    use margins::league::book::Book;
    let check = std::env::var_os("MARGINS_CHECK").is_some();
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: check, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, f.size.0, f.size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(&f.out).map_err(|e| e.to_string())?;
    let clubs = app.world.query_ref::<&Play>().next().map_or(margins::stage::FIRST, |p| p.clubs);
    crate::bowl::rise(app, clubs);
    crate::light::falls(&mut app.world, crate::light::Hour::of(0).begins());
    let mut ui = Ui::new();
    ui.crew.bring(clubs);
    ui.crew.take(&mut r, true);
    let who: [Vec<margins::league::people::Uid>; 2] = [1u32, 2].map(|c| (0..64).map(|k| 1000 * c + k).collect());
    let (mut book, mut replay, mut highs, mut last) = (Book::new(), Replay::default(), Vec::new(), 0);
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    let of = |app: &App| app.world.query_ref::<&Play>().next().copied().unwrap_or_default();
    while of(app).count <= plays {
        app.frame(app.cfg.frame_ns);
        let p = of(app);
        book.look(&app.world, &p, &who);
        replay.watch(&app.world, &p);
        if p.phase == margins::play::OVER && last != p.count && let Some(tape) = replay.kept() {
            last = p.count;
            if let Some(h) = show::high(app, &ui.crew, &p, &book.snaps, &who, tape) {
                println!("{}: {} ({}, {} kB)", h.weight, h.what, h.when, h.snap.size() / 1024);
                show::keeps(&mut highs, h);
            }
        }
    }
    let p = of(app);
    // (Everybody, limb by limb. What is only seen may have moved on.)
    let now = |app: &App| app.world.query_ref::<(russet_ecs::Entity, &russet_core::doll::Limb, &russet_core::components::Transform)>().map(|(e, _, t)| (e, t.pos, t.rot)).collect::<Vec<_>>();
    let before = now(app);
    let size = (f.size.0 as f32, f.size.1 as f32);
    let (mut written, mut n) = (Vec::new(), 0);
    for kind in [Kind::Opening, Kind::Quarter(1), Kind::Half, Kind::Final] {
        let mut s = Show::new(kind, Facts::of(&p, &book.snaps, &who, "WEEK 4".into(), |side, k| show::named(&app.world, &ui.crew, &p, side, k)), &highs, true, false);
        s.begins(app, &highs);
        loop {
            let (mut t, mut done) = (0.0, false);
            while !done && t < 30.0 {
                done = s.step(&ui.crew, dt, Wants::Nothing);
                let view = s.view(app, dt);
                t += dt;
                if f.shots.iter().any(|x| (t - *x as f32 * 0.01).abs() < 0.5 * dt) {
                    n += 1;
                    crate::fans::step(&mut app.world, dt);
                    let (shapes, insets) = s.draw(&ui.crew, &highs, size, true);
                    written.push(shot(&mut r, app, f, n, &view, shapes, &insets, None, Vec::new())?);
                    println!("{n}: {kind:?} {:?} at {t:.2}", s.page());
                }
            }
            if !s.turns(app, &highs) {
                break;
            }
        }
        s.home(app);
        if now(app) != before || of(app) != p {
            return Err(format!("{kind:?} left something behind"));
        }
    }
    // Whoever is asked, with what they did beside them (each of all there are).
    let pane = r.add_model(&show::glass()).ok_or("no model")?;
    let mut all: Vec<String> = Facts::of(&p, &book.snaps, &who, String::new(), |side, k| show::named(&app.world, &ui.crew, &p, side, k)).stars.into_iter().map(|s| s.robot).collect();
    all.dedup();
    for robot in all {
        let mut s = Show::new(Kind::Bay, Facts::of(&p, &book.snaps, &who, String::new(), |_, _| None), &highs, true, true);
        s.about(&highs, &margins::stage::who(&robot));
        let mut t = 0.0;
        while t < 30.0 {
            let began = std::time::Instant::now();
            s.clips(app, &highs, true, dt);
            let took = began.elapsed().as_secs_f32() * 1e3;
            if took > 4.0 {
                println!("{robot} at {t:.2}: {took:.1} ms to bring in another play");
            }
            t += dt;
            let Some(view) = s.seen() else { break };
            if f.shots.iter().any(|x| (t - *x as f32 * 0.01).abs() < 0.5 * dt) {
                n += 1;
                let (mut shapes, insets) = (Vec::new(), vec![show::through(pane, 0, size)]);
                crate::kit::rect(&mut shapes, 0.0, 0.0, size.0, size.1, [96, 104, 120, 255]);
                s.draw_small(&highs, size, 1, &mut shapes);
                let [_, _, w, h] = Show::small_at(size);
                r.boards = vec![russet_render::Board { size: [w as u32, h as u32], view: Some(view), shapes: Vec::new() }];
                r.only = Some(0);
                crate::kit::plain(&mut shapes);
                crate::kit::hand_over(&mut r, true);
                (r.shapes, r.insets) = (shapes, insets);
                crate::lens::sun(&mut app.world);
                (0..3).for_each(|_| { r.render(&mut app.world, &view); });
                let to = format!("{}/f{n:05}.png", f.out);
                r.render(&mut app.world, &view).ok_or("no picture")?;
                let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
                russet_render::write_png(std::path::Path::new(&to), f.size.0, f.size.1, &px)?;
                r.only = None;
                println!("{n}: {robot} at {t:.2}");
                written.push(to);
            }
        }
        s.home(app);
        if now(app) != before || of(app) != p {
            return Err(format!("{robot} left something behind"));
        }
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    // And what crosses the picture.
    let mut sting = Sting::new(Some((clubs[0], [margins::brand::hues(clubs[0] as usize)[0], margins::brand::hues(clubs[0] as usize)[1]])));
    for k in 0..44 {
        sting.step(dt);
        if k % 6 == 5 {
            n += 1;
            let mut out = Vec::new();
            sting.draw(&mut out, size, crate::ui::scale(size));
            let view = Eye::new().view;
            written.push(shot(&mut r, app, f, n, &view, out, &[], None, Vec::new())?);
        }
    }
    Ok(written)
}

/// Pictures of the menu and of the versus screen: into the one at 4 s, another club on each side at 6 and 8; at 10 s on
/// to a match, whose loading screen goes by.
pub fn front(shots: &[u64], size: (u32, u32), out: &str) -> Result<Vec<String>, String> {
    use crate::menu::{Act, Menu, Screen};
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let load = |n: &str| russet_core::scene::Scene::load(&scenes.join(n).to_string_lossy()).and_then(App::from_scene);
    let t = std::time::Instant::now();
    let mut field = load("field.ron")?;
    margins::unit::reads(&scenes);
    let mut duel = crate::duel::Duel::default();
    eprintln!("[margins] the scene: {:?}", t.elapsed());
    let (e, p) = field.world.query_ref::<(russet_ecs::Entity, &Play)>().next().map(|(e, p)| (e, *p)).ok_or("no Play")?;
    field.world.insert(e, Play { auto: 1, drill: margins::play::MATCH, ..p });
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let (mut menu, mut aura, mut written) = (Menu::new(Screen::Hub), crate::aura::Aura::new(3), Vec::new());
    menu.ready = true;
    let (mut wipe, mut load) = (Wipe::default(), None::<crate::load::Load>);
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let dt = field.cfg.frame_ns as f32 * 1e-9;
    let stays = shots.iter().any(|n| *n > 1200);
    let on = std::env::var("MARGINS_ON").ok().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
    for n in 1..=shots.iter().copied().max().unwrap_or(1) {
        match n {
            // (Many pictures: only the menu, for all its shots.)
            _ if stays => {}
            240 | 600 => wipe = Wipe::over(menu.leads(Act::Go).unwrap_or("")),
            120 => drop(menu.act(Act::Row(1))),
            150 => drop(menu.act(Act::Tile(0))),
            // (MARGINS_ON: so many clubs further, on either side.)
            360 => (0..on).for_each(|_| { menu.act(Act::Club(0, 1)); }),
            480 => (0..on).for_each(|_| { menu.act(Act::Club(1, 1)); }),
            _ => {}
        }
        if wipe.step(dt) && menu.act(Act::Go) {
            load = Some(crate::load::Load::new(Some(menu.clubs()), 1.2, 4));
        }
        menu.step(dt);
        let on = (size.0 as f32, size.1 as f32);
        let mut shapes = menu.draw(on, None, true);
        let mut insets = Vec::new();
        if menu.at == Screen::Versus {
            let t = std::time::Instant::now();
            duel.ask(&menu);
            let new = !duel.there(&menu);
            duel.take(&mut r, true);
            duel.step(&menu, dt);
            if new {
                eprintln!("[margins] two clubs for the versus screen: {:?}", t.elapsed());
            }
            duel.draw(on, n as f32 * dt, crate::ui::scale(on), &mut shapes, &mut insets);
        }
        if let Some(l) = &mut load {
            // (As if there were less and less to wait for.)
            l.got = n > 640;
            l.look(700u64.saturating_sub(n) as usize, false, dt);
            l.goes(dt);
            l.draw(&mut shapes, on);
        }
        wipe.draw(&mut shapes, on, crate::ui::scale(on));
        let hub = menu.at == Screen::Hub;
        let app = &mut field;
        let view = if hub {
            aura.step(dt);
            aura.take(&mut r, true);
            let mut all = Vec::new();
            aura.draw(on, &mut all, &mut insets);
            all.append(&mut shapes);
            shapes = all;
            View { eye: glam::Vec3::new(0.0, 30.0, 0.0), target: glam::Vec3::new(1.0, 90.0, 0.0), fov_y_deg: 20.0, near: 0.2, far: 100.0 }
        } else {
            View { eye: glam::Vec3::new(0.0, 30.0, 0.0), target: glam::Vec3::new(1.0, 90.0, 0.0), fov_y_deg: 20.0, near: 0.2, far: 100.0 }
        };
        if shots.contains(&n) {
            written.push(shot(&mut r, app, &f, n, &view, shapes, &insets, None, Vec::new())?);
        }
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}

/// Pictures of the pages of franchise mode: a league, some weeks into a season, each page one after the other.
pub fn pages(weeks: u32, seed: u64, size: (u32, u32), out: &str, only: &[u64]) -> Result<Vec<String>, String> {
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let load = |n: &str| russet_core::scene::Scene::load(&scenes.join(n).to_string_lossy()).and_then(App::from_scene);
    let mut field = load("field.ron")?;
    margins::unit::reads(&scenes);
    // (MARGINS_SHAPE: which of the shapes to start from it is.)
    let shape = std::env::var("MARGINS_SHAPE").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
    let mut l = margins::league::League::with(seed, margins::league::shape::shaped(shape), false);
    if std::env::var_os("MARGINS_DEAL").is_some() {
        l.deals_clubs();
    }
    while (l.year - 1) * 100 + l.week_no() < weeks {
        l.advance();
    }
    (0..if l.week <= margins::league::FINAL { 5 } else if l.week == margins::league::DRAFT { 0 } else { 3 }).for_each(|_| drop(l.advance()));
    l.you = Some(1);
    let star = l.people.iter().filter(|q| q.club.is_some()).max_by_key(|q| q.season.pass).map_or(1, |q| q.uid);
    let foot = l.people.iter().max_by_key(|q| q.season.goals[0]).map_or(1, |q| q.uid);
    let battered: Vec<u32> = l.club(3).men[..4].to_vec();
    for (u, worn) in battered.iter().zip([[0.2, 0.3, 0.1, 0.25, 0.2, 0.1], [0.1, 0.62, 1.0, 0.4, 0.5, 0.2], [0.75, 0.5, 0.2, 0.9, 0.3, 1.0], [0.6, 0.8, 0.3, 1.0, 1.0, 1.0]]) {
        if weeks > 0 { l.p_mut(*u).worn = worn; }
    }
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let played = l.games.iter().rev().find(|g| g.played.is_some()).map_or(0, |g| g.id);
    let coming = l.games.iter().find(|g| g.played.is_none()).map_or(0, |g| g.id);
    let after = l.games.iter().filter(|g| g.played.is_none()).max_by_key(|g| (g.week, g.day)).map_or(0, |g| g.id);
    let own = l.club(1).men[0];
    let mut o = Office::new();
    if weeks == 0 { o.opens() } else { o.l = Some(l) }
    let tab = |k| vec![Do::Open(Page::Tab(k))];
    let on = |p: Page, k: u8| vec![Do::Open(p), Do::Sub(k)];
    let mut all: Vec<Vec<Do>> = (0..13).map(tab).collect();
    all.extend((0..6).map(|k| on(Page::Team(1), k)));
    all.extend((0..4).map(|k| on(Page::Game(played), k)));
    all.push(on(Page::Game(coming), 0));
    all.extend((0..7).map(|k| on(Page::Person(star), k)));
    all.push(vec![Do::Open(Page::Person(own)), Do::Sub(0), Do::Shop(own)]);
    all.push(vec![Do::Project(own), Do::Sub(1), Do::Rest]);
    all.push(vec![Do::Rest, Do::Sub(0)]);
    all.push(vec![Do::Shape]);
    all.push(vec![Do::Who(true)]);
    all.extend((1..3).map(|k| vec![Do::Sub(k)]));
    all.push(vec![Do::Who(false), Do::Sub(1)]);
    all.extend((2..6).map(|k| vec![Do::Sub(k)]));
    all.push(vec![Do::Open(Page::Kit(1))]);
    all.push(vec![Do::Slot(0), Do::Tint(33), Do::Part(32, 6), Do::Next(1)]);
    all.push(vec![Do::Who(false)]);
    all.push(vec![Do::Back, Do::Open(crate::office::MEDIA), Do::Sub(1)]);
    all.extend((2..6).map(|k| on(crate::office::MEDIA, k)));
    all.extend((1..9).map(|k| on(Page::Tab(4), k)));
    all.push(on(Page::Tab(5), 1));
    all.push(on(Page::Tab(1), 1));
    all.push(on(Page::Tab(6), 2));
    // (Whoever has the best foot, and what they have done with it.)
    (0..7).for_each(|k| all.push(on(Page::Person(foot), k)));
    // (A game that goes by, some of the way.)
    all.push(vec![Do::Open(Page::Tab(0)), Do::Sim(coming)]);
    all.push(vec![Do::Skip]);
    // (Who a club is; then another one as somebody has changed it, on every page it is on.)
    all.extend((0..6).map(|k| on(Page::About(1), k)));
    all.push(on(Page::Tab(5), 2));
    all.push(vec![Do::Open(Page::About(5)), Do::Sub(1), Do::Logo(1), Do::Shield(1, 1), Do::Shield(0, 1)]);
    all.push(vec![Do::Logo(2)]);
    all.push(vec![Do::Sub(0)]);
    all.push(vec![Do::Open(Page::Team(5)), Do::Sub(0)]);
    all.push(vec![Do::Open(Page::Kit(5))]);
    all.push(vec![Do::Back, Do::Open(Page::Tab(7))]);
    // (Whoever has been hit the most, with their unit in the middle; the last of them has nothing left to stand on.)
    all.extend((2..6).map(|k| on(Page::Person(battered[k - 2]), 2)));
    // (A club with colours of its own for its pages.)
    all.push(vec![Do::Open(Page::About(1)), Do::Sub(1), Do::Slot(0), Do::Tint(12), Do::Slot(1), Do::Tint(43)]);
    all.push(vec![Do::Open(Page::Team(1)), Do::Sub(0)]);
    all.push(vec![Do::Open(Page::Tab(0))]);
    all.push(vec![Do::Open(Page::Before(after))]);
    let next = o.l.as_ref().and_then(|l| l.game(after)).map_or(0, |g| g.home);
    all.extend([vec![Do::Sub(1)], vec![Do::Wear(1, 0), Do::Wear(0, 3)], vec![Do::Sub(2)], vec![Do::Sub(3)]]);
    all.extend([vec![Do::Sub(0), Do::Take(next), Do::Open(Page::Before(after))], vec![Do::Sub(2), Do::Rule(0, 8)], vec![Do::Rule(3, 2)]]);
    // (After the season: what is asked about a round and about a game, and the round once it is played.)
    if o.l.as_ref().is_some_and(|l| (margins::league::OPENING..=margins::league::FINAL).contains(&l.week)) {
        all.extend([vec![Do::Open(crate::office::PICTURE), Do::Sub(0), Do::Round], vec![Do::NotYet, Do::Tie(after)], vec![Do::Round, Do::Rounds], vec![Do::Sub(1)]]);
    }
    // (At last the card before somebody who is still on their way.)
    all.push(vec![Do::Open(Page::Person(star))]);
    if weeks == 0 {
        // (Before there is a league: where they are kept, a new one, and how it is built from nothing.)
        let someone = 30;
        all = vec![
            vec![], vec![Do::New(1)], vec![Do::Build(true), Do::Shaped(shape.max(1) as u8), Do::Dial(4, 1), Do::Dial(7, 1), Do::Dial(9, 1)], vec![Do::Dial(9, 1), Do::Begin], vec![Do::Open(Page::Tab(10))],
            vec![Do::Open(Page::Person(someone)), Do::Sub(1), Do::Trait(3, 1)], vec![Do::Back, Do::Open(Page::Tab(7))], vec![Do::Open(Page::Team(2))], vec![Do::Sub(1)], vec![Do::Sub(2)], vec![Do::Open(Page::Tab(6))], vec![Do::Open(Page::Tab(3))], vec![Do::Open(Page::Tab(4))], vec![Do::Open(crate::office::PICTURE)], vec![Do::Open(crate::office::MEDIA)], vec![Do::Open(Page::Tab(1)), Do::Sub(1)],
            vec![Do::Open(Page::Tab(0)), Do::ToHirings], vec![Do::Open(Page::Hirings)], vec![], vec![], vec![Do::HandOut], vec![Do::Open(Page::Tab(9)), Do::After, Do::After], vec![Do::All], vec![Do::Open(Page::Tab(0))], vec![Do::Open(Page::Tab(6))], vec![Do::Open(Page::Tab(2))], vec![Do::Open(Page::Tab(3))],
            vec![Do::Back, Do::Back],
        ];
    }
    if o.l.as_ref().is_some_and(|l| l.week == margins::league::DRAFT) {
        // (The draft, live: the room, a few shots of it, and the small window over other pages.)
        if let Some(l) = &mut o.l {
            l.you = l.draft.order.get(4).map(|p| p.owner);
        }
        let someone = o.l.as_ref().and_then(|l| l.candidates().next().map(|q| q.uid)).unwrap_or(1);
        all = vec![
            vec![], vec![Do::Open(Page::Tab(9))], vec![Do::After], vec![Do::Cut], vec![Do::Cut], vec![Do::Cut], vec![Do::Cut], vec![Do::Open(Page::Tab(0))], vec![Do::Cut, Do::Open(Page::Tab(3))], vec![Do::Open(Page::Person(someone))], vec![Do::Room, Do::See], vec![Do::Speed(2)],
            vec![Do::Speed(0), Do::Mine], vec![Do::Open(Page::Tab(2))], vec![Do::Room, Do::Choose(someone)], vec![Do::Choose(someone)], vec![Do::Cut, Do::Cut, Do::Cut], vec![Do::All], vec![],
        ];
    }
    if std::env::var_os("MARGINS_LOOKS").is_some() {
        // (Only what can be changed about how somebody looks: the pilot, the unit, and the studio.)
        let subs = |a: u8, b: u8| (a..b).map(|k| vec![Do::Sub(k)]).collect::<Vec<_>>();
        all = vec![vec![Do::Open(Page::Person(own)), Do::Shape, Do::Sub(1)]];
        for (tab, groups) in [(2, 3), (3, 1), (4, 1), (5, 1), (6, 4)] {
            all.extend((0..groups).map(|g| vec![Do::Sub(tab), Do::Slot(16 + g)]));
        }
        all.extend((0..5).map(|k| vec![Do::Sub(7), Do::Slot(8 + k)]));
        all.push(vec![Do::Sub(8)]);
        all.push(vec![Do::Who(true), Do::Sub(0)]);
        all.extend(subs(1, 9));
        // (17 on: the studio.)
        all.extend([
            vec![Do::Open(Page::Kit(1))], vec![Do::Who(false)], vec![Do::Back, Do::Who(true)], vec![Do::Sub(1)], vec![Do::Sub(2)], vec![Do::Limb(1), Do::Sub(0)],
            vec![Do::Slot(0), Do::Tint(10), Do::Slot(3), Do::Tint(17), Do::Part(32, 16), Do::Part(35, 2), Do::Wheel], vec![Do::Idle, Do::Back, Do::Sub(1)],
            vec![Do::Limb(0), Do::Part(32, 20)], vec![Do::Limb(7), Do::Sub(2), Do::Part(35, 4)], vec![Do::Limb(9), Do::Part(35, 2), Do::Sub(0), Do::Tint(30)], vec![Do::Limb(5), Do::Part(35, 3), Do::Sub(2)], vec![Do::Limb(3), Do::Sub(1), Do::Part(32, 17)],
            vec![Do::Back], vec![Do::Back, Do::Side(3)], vec![Do::Side(0)], vec![Do::Open(Page::About(1)), Do::Sub(1), Do::Slot(0), Do::Wheel], vec![Do::Idle, Do::Back, Do::Open(Page::Person(own)), Do::Sub(0)], vec![],
        ]);
    }
    // (MARGINS_PAGE: only this one.)
    match std::env::var("MARGINS_PAGE").unwrap_or_default().as_str() {
        "about" => all = vec![vec![Do::Open(Page::About(1)), Do::Sub(1)], vec![Do::Sub(0)]],
        // (What a unit can be made of.)
        "parts" => all = vec![vec![Do::Open(Page::Person(own)), Do::Shape, Do::Who(true), Do::Sub(0)], vec![Do::Sub(2)], vec![Do::Sub(5)]],
        // (The day the jobs are handed out: 0 to 8, some seconds apart.)
        "hirings" => {
            let mut l = margins::league::League::with(seed, margins::league::shape::shaped(0), true);
            l.deals_clubs();
            l.to_the_hirings();
            o.l = Some(l);
            all = vec![vec![Do::Open(Page::Hirings)]];
            all.extend((0..8).map(|_| vec![Do::Idle]));
        }
        "coach" => {
            all = vec![vec![Do::Open(Page::Tab(8))]];
            all.extend((0..4).map(|k| vec![Do::Open(Page::Coach(1, k + 1)), Do::Sub(k)]));
            all.push(vec![Do::Open(Page::Coach(1, 0)), Do::Sub(0)]);
            all.push(vec![Do::Shape]);
            all.extend([0u8, 2, 6, 7, 8, 9].map(|k| vec![Do::Sub(k)]));
        }
        "stadium" => {
            use crate::office::grounds::{Lay, ZONES};
            let lay = |k: Lay| Do::Lay(k);
            all = vec![
                vec![Do::Open(Page::Stadium(1))], vec![Do::Sub(1), lay(Lay::Style(2))], vec![Do::Sub(2), lay(Lay::Large(2))], vec![Do::Sub(3), lay(Lay::Fill(2)), lay(Lay::Logos(true))], vec![Do::Sub(4), Do::Slot(0), Do::Tint(20)],
                vec![Do::Sub(0), lay(Lay::Real(true)), lay(Lay::Cut(6)), lay(Lay::Hour(3))], vec![Do::Sub(3), lay(Lay::Says(4)), lay(Lay::Hour(1))], vec![lay(Lay::Says(5)), Do::Open(Page::Maker(ZONES + 1))], vec![Do::Make(crate::office::Make::Shape(3)), Do::Make(crate::office::Make::Done)], vec![Do::Sub(2), lay(Lay::Mid(3))],
            ];
        }
        "kit" => all = vec![vec![Do::Open(Page::About(1)), Do::Sub(1)], vec![Do::Vector(0)], vec![Do::Open(Page::Kit(1))], vec![Do::Side(1)], vec![Do::Who(true)], vec![Do::Slot(0), Do::Tint(33)], vec![Do::Back, Do::Back, Do::Open(Page::Kit(1))]],
        // (Somebody's page before their club's colours are changed, and after.)
        "colors" => {
            // (MARGINS_TINT: into which.)
            let u = o.l.as_ref().map_or(1, |l| l.club(1).men[0]);
            let to = std::env::var("MARGINS_TINT").ok().and_then(|v| v.parse().ok()).unwrap_or(33);
            all = vec![vec![Do::Open(Page::Person(u))], vec![Do::Back, Do::Open(Page::Kit(1))], vec![Do::Who(true)], vec![Do::Slot(0), Do::Tint(to)], vec![Do::Back, Do::Back, Do::Open(Page::Person(u))], vec![Do::Sub(0)]];
        }
        "crest" => {
            let on = |k: i8| Do::Part(36, k);
            all = vec![vec![Do::Open(Page::Kit(1)), Do::Who(true), Do::Sub(3)], vec![on(1), on(4), on(7), on(8)], vec![on(1), on(2), on(3), on(6)], vec![Do::Limb(1)], vec![on(1), Do::Part(37, 5), Do::Part(37, 1)], vec![Do::Back, Do::Limb(3)], vec![on(2), Do::Part(37, 0), Do::Part(37, 2)], vec![Do::Back, Do::Limb(0)], vec![on(3)]];
        }
        "maker" => {
            use crate::office::Make;
            let make = |l: &[Make]| l.iter().map(|m| Do::Make(*m)).collect::<Vec<_>>();
            all = vec![vec![Do::Open(Page::Team(1)), Do::Open(Page::Maker(1))], make(&[Make::Shape(36), Make::Tab(1)]), make(&[Make::Tab(2), Make::Kind(2)]), make(&[Make::Tab(3)]), make(&[Make::Kind(2), Make::Tab(0), Make::Halo]), make(&[Make::Shape(44), Make::Step(0, 30), Make::Shape(40), Make::Step(0, -30), Make::Step(5, 4), Make::All(true), Make::Group, Make::Tab(3), Make::Near(1)])];
        }
        // (The channels: all of them, then everything about one of them: MARGINS_CHANNEL.)
        "channels" => {
            use crate::office::channels::{Chan, MAKES};
            if let Some(l) = &mut o.l {
                l.you = Some(1);
                while l.new_channel() {}
                // (As many weeks as there have to be for one to have shows.)
                (0..3).for_each(|_| drop(l.advance_week()));
            }
            let k = std::env::var("MARGINS_CHANNEL").ok().and_then(|k| k.parse().ok()).unwrap_or(1u8);
            all = vec![vec![Do::Open(crate::office::MEDIA), Do::Sub(crate::office::CHANNELS)], vec![Do::Open(Page::Channel(k)), Do::Sub(0)], vec![Do::Sub(1)], vec![Do::Chan(Chan::Turn(1, 1))], vec![Do::Chan(Chan::Turn(1, 1)), Do::Chan(Chan::Turn(0, 1)), Do::Chan(Chan::Turn(4, 1))], vec![Do::Sub(2)], vec![Do::Sub(3)], vec![Do::Sub(4)], vec![Do::Open(Page::Maker(MAKES + k))]];
        }
        // (Every channel's scoreboard, and then its look.)
        "boards" => {
            if let Some(l) = &mut o.l {
                while l.new_channel() {}
            }
            all = (0..8).map(|k| vec![Do::Open(Page::Channel(k)), Do::Sub(1)]).collect();
        }
        "trades" => {
            use crate::office::trades::{Barter, Thing};
            if let Some(l) = &mut o.l {
                l.you = Some(1);
            }
            let (own, star, pick) = o.l.as_ref().map_or((1, 1, None), |l| (l.club(1).sheet[3], l.club(4).sheet[1], l.picks_of(1).first().copied()));
            let b = Do::Barter;
            all = vec![vec![Do::Open(Page::Person(star)), b(Barter::About(star))], vec![b(Barter::Put(0, Thing::Man(own)))], vec![b(Barter::Evens)], pick.into_iter().flat_map(|p| [b(Barter::Put(0, Thing::Pick(p))), b(Barter::Group(0, 4)), b(Barter::Group(1, 2))]).collect(), vec![b(Barter::Proposes)], vec![Do::Sub(2)], vec![Do::Side(5)], vec![Do::Sub(3)], vec![Do::Sub(4)], vec![Do::Sub(1)]];
        }
        // (A day without games, and what somebody is asked who wants to go on to a game of another day.)
        "none" => {
            let mut l = margins::league::League::found(seed);
            l.you = Some(1);
            while l.games.iter().any(|g| g.week == l.week && g.day == l.day) {
                l.advance();
            }
            let next = l.next_of(1).map_or(0, |g| g.id);
            o.l = Some(l);
            all = vec![vec![Do::Open(crate::office::HOME)], vec![Do::Sim(next)]];
        }
        // (A league with a clock of its own, with games on.)
        "live" => {
            let l = on_air(seed, shape);
            let on = l.live.air[1].game;
            let next = l.games.iter().filter(|g| g.week == l.week && g.played.is_none() && l.on_air(g.id).is_none()).map(|g| g.id).max().unwrap_or(on);
            o.l = Some(l);
            all = vec![vec![Do::Open(crate::office::HOME)], vec![Do::Open(Page::Game(on)), Do::Sub(0)], vec![Do::Sub(1)], vec![Do::Open(Page::Tab(1))], vec![Do::Open(Page::Tab(2))], vec![Do::Open(Page::Game(next))], vec![Do::Watch(next)], vec![Do::Watch(next)], vec![Do::Hold, Do::Open(crate::office::HOME)]];
        }
        // (A play that was only worked out, to be seen.)
        "again" => {
            let k = o.l.as_ref().and_then(|l| l.game(played)).and_then(|g| g.played.as_ref()).and_then(|g| g.snaps.iter().position(margins::ahead::big)).unwrap_or(3) as u16;
            all = vec![vec![Do::Open(Page::Game(played)), Do::Sub(1)], vec![Do::Again(played, k)], vec![Do::Idle], vec![Do::Idle], vec![Do::Again(played, k + 1)], vec![Do::Back]];
        }
        "media" => all = vec![vec![Do::Open(crate::office::HOME)], vec![Do::Open(crate::office::MEDIA), Do::Sub(crate::office::CHANNELS)], vec![Do::Sub(2)], vec![Do::Sub(3)], vec![Do::Open(Page::Team(4))]],
        "clubs" => all = vec![vec![Do::Open(Page::Tab(0))], vec![Do::Open(Page::Team(4))], vec![Do::Open(Page::Kit(4))]],
        _ => {}
    }
    let end = if weeks == 0 { usize::MAX } else { all.len() - 1 };
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let mut crew = crate::pilot::Crew::new();
    let mut eye = Eye::new();
    let mut written = Vec::new();
    let px = (size.0 as f32, size.1 as f32);
    for (n, list) in all.into_iter().enumerate() {
        if list == [Do::Speed(2)] {
            // (Until picks wait for the show.)
            (0..4000).any(|_| { o.step(0.1); o.waiting() > 1 });
        }
        for d in list {
            if let Event::Quit = o.act(d) {
                o.opens();
            }
        }
        if !only.is_empty() && !only.contains(&(n as u64)) {
            continue;
        }
        // (MARGINS_LOGO: somebody has just chosen that picture.)
        if let Some(f) = std::env::var_os("MARGINS_LOGO") {
            o.imports(std::path::Path::new(&f));
        }
        // (Until everything has come in.)
        let mut shapes = Vec::new();
        let mut insets = Vec::new();
        let mut drawn = 0.0f32;
        // (MARGINS_REAL: as in the window, where nothing is waited for: how long until it is all there.)
        if std::env::var_os("MARGINS_REAL").is_some() {
            let t = std::time::Instant::now();
            for i in 0..6000 {
                o.step(1.0 / 60.0);
                o.stage(&mut r, false);
                let mut s = o.draw(px, true);
                drop(o.portraits(&mut s, &mut crew, px, 1.0 / 60.0));
                crew.take(&mut r, false);
                if i > 2 && o.loaded() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(14));
            }
            eprintln!("[margins] page {n} is there after {:?}", t.elapsed());
        }
        for i in 0..400 {
            o.step(1.0 / 60.0);
            let t = std::time::Instant::now();
            o.stage(&mut r, true);
            if i < 2 {
                eprintln!("[margins] page {n}, picture {i}: {:?}", t.elapsed());
            }
            let t = std::time::Instant::now();
            crate::kit::listens(true);
            shapes = o.draw(px, true);
            if i > 0 {
                drawn = drawn.max(t.elapsed().as_secs_f32());
            } else {
                eprintln!("[margins] page {n} worked out in {:?}", t.elapsed());
            }
            insets = o.portraits(&mut shapes, &mut crew, px, 1.0 / 60.0);
            crew.take(&mut r, true);
            if i > if n == end { 5 } else { 190 } {
                eprintln!("[margins] page {n} drawn in {:.2} ms at the most", drawn * 1000.0);
                break;
            }
        }
        let p = field.world.query_ref::<&Play>().next().copied().unwrap_or_default();
        eye.about(&field.world, &p, 1.0 / 60.0);
        r.covered = std::env::var_os("MARGINS_SCENE").is_none();
        // (MARGINS_FITS: what doesn't fit on it.)
        if std::env::var_os("MARGINS_FITS").is_some() {
            crate::kit::clashes(px).iter().for_each(|c| println!("FITS {n} {c}"));
        }
        // (The stadium that is changed, behind its page.)
        if o.yard.runs() {
            let panel = o.panel_of(px);
            r.covered = false;
            let mut y = std::mem::take(&mut o.yard);
            let got = y.draw(&mut r, px.0 / px.1, panel, |r, app, view| shot(r, app, &f, n as u64, view, shapes, &insets, None, Vec::new()));
            written.extend(got.transpose()?);
            o.yard = y;
            continue;
        }
        written.push(shot(&mut r, &mut field, &f, n as u64, &eye.view, shapes, &insets, None, Vec::new())?);
    }
    Ok(written)
}

/// A league with a clock of its own in its third week, with a few games on.
fn on_air(seed: u64, shape: usize) -> margins::league::League {
    let mut l = margins::league::League::with(seed, margins::league::shape::Rules { live: 2, ..margins::league::shape::shaped(shape) }, false);
    let long = std::time::Duration::from_secs(1000);
    let mut now = 1_000_000_000u64;
    l.goes_on(now, long);
    while l.week < 3 || l.live.air.len() < 3 || l.live.air.iter().any(|a| a.done() < 40) {
        now += if l.live.air.is_empty() { 60_000 } else { 9_000 };
        l.goes_on(now, long);
    }
    l.live.seen = margins::league::live::clock();
    l
}

/// Pictures of a game of a league as the window shows it, what people write meanwhile included.
pub fn night(seed: u64, size: (u32, u32), out: &str, shots: &[u64]) -> Result<Vec<String>, String> {
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut l = margins::league::League::found(seed);
    if std::env::var_os("MARGINS_DEAL").is_some() {
        l.deals_clubs();
    }
    (0..4).for_each(|_| drop(l.advance_week()));
    let id = l.games.iter().find(|g| g.week == l.week).map_or(0, |g| g.id);
    l.lines_up(id);
    // (MARGINS_BRAND: both clubs have changed their logo, to a crest and to the first picture there is.)
    if std::env::var_os("MARGINS_BRAND").is_some() {
        use margins::brand::{Brand, Sign};
        let [a, b] = l.game(id).map_or([0; 2], |g| g.clubs()).map(|c| c as usize);
        l.clubs[a].brand = Brand { name: "ZEPPELINS".into(), short: "ZPL".into(), sign: Sign::Crest(8), ..Default::default() };
        l.clubs[b].brand.sign = margins::brand::pictures().first().map_or(Sign::Crest(3), |p| Sign::Picture(p.clone()));
    }
    // (MARGINS_COATS: the home side has every part painted by itself.)
    let coats = std::env::var("MARGINS_COATS").unwrap_or_default();
    if coats == "crest" {
        // (Both have crests all over, moved a little.)
        for c in l.game(id).map_or([0; 2], |g| g.clubs()) {
            let mut kit = l.wears(c, 0);
            for (k, s) in [(1, [true, false]), (2, [true, false]), (3, [true, false]), (5, [true; 2]), (7, [true; 2]), (9, [false, true]), (0, [false, true])] {
                kit.paint.parts[k] = kit.paint.parts[k].crested(k, s);
            }
            kit.paint.parts[1].moved = [0, 1, 2];
            l.sews(c, 0, kit);
        }
    } else if !coats.is_empty() {
        let c = l.game(id).map_or(0, |g| g.home);
        let mut kit = l.wears(c, 0);
        for (k, o) in kit.paint.parts.iter_mut().enumerate() {
            let ink = crate::palette::FIRST;
            *o = margins::coats::Coat { base: Some(ink[(k * 7 + 9) % 48]), second: Some(ink[(k * 11 + 3) % 48]), third: None, ink: Some(ink[(k * 5) % 48]), pattern: Some(16 + (k % 10) as u8), text: [2, 3, 0, 2, 3, 4, 1, 4, 1, 3, 0][k], moved: [0; 3] };
        }
        l.sews(c, 0, kit);
    }
    margins::brand::wears(&l);
    margins::unit::reads(&scenes);
    let f = margins::league::fixture::Fixture::new(&l, id).ok_or("no such game")?;
    let mut scene = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &f.text(&scenes)?)?;
    scene.seed = seed;
    let mut app = App::from_scene(scene)?;
    let (e, p) = app.world.query_ref::<(russet_ecs::Entity, &Play)>().next().map(|(e, p)| (e, *p)).ok_or("no Play")?;
    app.world.insert(e, Play { auto: 1, drill: margins::play::MATCH, clubs: f.clubs, eleven: 1, ..p });
    app.world.insert(e, f.cast);
    crate::bowl::rise(&mut app, f.clubs);
    crate::sideline::come(&mut app.world, Some(&f));
    crate::light::falls(&mut app.world, crate::light::Hour::by(0, id).begins());
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let (mut eye, mut ui) = (Eye::new(), Ui::new());
    eye.swap(crate::eye::Cam::Broadcast);
    let mut n = crate::night::Night::new(f.clone());
    ui.crew.seat(f.who.iter().flatten().map(crate::pilot::Sitter::of).collect());
    (ui.crew.names, ui.crew.full) = (n.names(), n.full());
    ui.crew.take(&mut r, true);
    ui.watches = true;
    (ui.channel, ui.records) = crate::window::shown_by(&l, id);
    // (MARGINS_CHANNEL: this one shows it.)
    if let Some(k) = std::env::var("MARGINS_CHANNEL").ok().and_then(|k| k.parse::<usize>().ok()) {
        ui.channel = Some(margins::league::channels::Channel::came(k, 1));
    }
    let film = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    let px = (size.0 as f32, size.1 as f32);
    let mut written = Vec::new();
    let last = shots.iter().copied().max().unwrap_or(1);
    // (MARGINS_TICKER: it is one of several that are on; 2: and something has just happened in another one.)
    let tick = std::env::var("MARGINS_TICKER").ok();
    let others = tick.is_some().then(|| on_air(seed, 2));
    for i in 1..=last {
        if let Some(o) = &others {
            let a = &o.live.air[1];
            if tick.as_deref() == Some("2") && i == last.saturating_sub(40).max(1) && let Some(s) = a.told().iter().rev().find(|s| margins::ahead::big(s)) {
                ui.ticker.hears(o, a.game, s);
            }
            ui.ticker.look(o, o.live.air[0].game, dt);
        }
        app.frame(app.cfg.frame_ns);
        let Some(p) = app.world.query_ref::<&Play>().next().copied() else { continue };
        n.look(&app.world, &p, Some(&l));
        eye.follow(&app.world, &p, dt);
        let mut shapes = ui.draw(&app.world, &p, &eye, px, dt, false);
        n.phones.step(dt);
        n.phones.draw(&mut shapes, px.0, ui.posts, crate::ui::scale(px));
        if shots.contains(&i) {
            eprintln!("{i}: {} has the ball, play {}, at {:.0}", margins::stage::CLUBS[p.clubs[p.club as usize & 1] as usize].name, p.count, p.line);
            written.push(shot(&mut r, &mut app, &film, i, &eye.view, shapes, &ui.insets, None, ui.crew.outlook.boards())?);
        }
    }
    Ok(written)
}

/// Pictures of the night of a draft: of those picks (counted from 0) every shot, at three moments each. `first`: the draft
/// a league is built with.
pub fn draft(seed: u64, first: bool, size: (u32, u32), out: &str, picks: &[u64]) -> Result<Vec<String>, String> {
    use margins::league::speech;
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut field = russet_core::scene::Scene::load(&scenes.join("field.ron").to_string_lossy()).and_then(App::from_scene)?;
    margins::unit::reads(&scenes);
    let mut l = margins::league::League::with(seed, margins::league::shape::shaped(0), first);
    if first { (0..2).for_each(|_| l.founds()) } else { while l.week < margins::league::DRAFT { l.advance(); } }
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let (mut d, mut eye, mut written) = (crate::draft::Draft::default(), Eye::new(), Vec::new());
    let px = (size.0 as f32, size.1 as f32);
    let k = crate::ui::scale(px);
    let mut n = 0u64;
    while let Some((pick, u)) = l.draft_pick(None) {
        if picks.contains(&n) {
            let night = speech::night(&l, u, pick, n as u32 + 1);
            eprintln!("[margins] pick {n}: {:?}, home {}, {} with them, {}", night.feel, night.home, night.friends.len(), l.p(u).name());
            d.shows(crate::draft::Who::of(&l, night), true);
            for at in 0..d.many() {
                for (j, u) in [0.12f32, 0.45, 0.85].into_iter().enumerate() {
                    d.jump(at, u);
                    let t = std::time::Instant::now();
                    d.take(&mut r, true, px.0 / px.1);
                    if at < 2 && j < 2 {
                        eprintln!("[margins] taken in {:?}", t.elapsed());
                    }
                    let (mut shapes, mut insets) = (Vec::new(), Vec::new());
                    d.over_it(px, k, &mut shapes);
                    if let Some(i) = d.picture(px) {
                        crate::stand::behind(&mut shapes, &mut insets, i);
                    }
                    let p = field.world.query_ref::<&Play>().next().copied().unwrap_or_default();
                    eye.about(&field.world, &p, 1.0 / 60.0);
                    written.push(shot(&mut r, &mut field, &f, n * 1000 + at as u64 * 10 + j as u64, &eye.view, shapes, &insets, None, Vec::new())?);
                }
            }
        }
        n += 1;
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}

/// Pictures of the playbooks: the books, a play that is drawn by hand from nothing (the ball snapped to the runner, who runs
/// it or tosses it to the passer), and how it goes when it is tried.
pub fn studio(seed: u64, size: (u32, u32), out: &str) -> Result<Vec<String>, String> {
    use crate::studio::{Do, Event, Part, Studio, Tool};
    margins::plug_in();
    let place = std::env::temp_dir().join(format!("margins-books-{}.json", std::process::id()));
    *margins::books::PLACE.write().map_err(|e| e.to_string())? = Some(place.clone());
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut field = russet_core::scene::Scene::load(&scenes.join("field.ron").to_string_lossy()).and_then(App::from_scene)?;
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let px = (size.0 as f32, size.1 as f32);
    let view = View { eye: glam::Vec3::new(0.0, 30.0, 0.0), target: glam::Vec3::new(1.0, 90.0, 0.0), fov_y_deg: 20.0, near: 0.2, far: 100.0 };
    let (mut s, mut written) = (Studio::default(), Vec::new());
    let mut take = |s: &mut Studio, n: u64| -> Result<(), String> {
        s.step(None, 0.4);
        s.draw(px);
        let shapes = s.draw(px);
        written.push(shot(&mut r, &mut field, &f, n, &view, shapes, &[], None, Vec::new())?);
        Ok(())
    };
    s.opens(None);
    s.act(Do::Book(2));
    take(&mut s, 1)?;
    s.act(Do::New);
    take(&mut s, 2)?;
    s.act(Do::More(true));
    take(&mut s, 3)?;
    s.act(Do::Draw);
    take(&mut s, 4)?;
    let under = margins::design::NAMES.iter().position(|n| *n == "RB UNDER CENTER").unwrap_or(0);
    for d in [Do::From(under), Do::Step(0, Part::Who), Do::Man(4), Do::Gives] {
        s.act(d);
    }
    take(&mut s, 5)?;
    for d in [Do::Man(0), Do::Step(0, Part::Runs), Do::Step(0, Part::Tosses), Do::Step(0, Part::Late)] {
        s.act(d);
    }
    // (By hand: press somebody, pull, let go.)
    for (k, way) in [(1, vec![[11.0, 0.0], [18.0, 6.0]]), (2, vec![[9.0, 0.0], [7.5, -1.5]]), (3, vec![[6.0, -1.0], [9.0, -12.0]]), (4, vec![[-3.4, 3.4], [2.5, 5.0]])] {
        s.draws(k, &way);
    }
    s.act(Do::Man(2));
    s.act(Do::First);
    s.act(Do::Tool(Tool::Motion));
    take(&mut s, 6)?;
    s.act(Do::Save);
    take(&mut s, 7)?;
    if let Event::Try(d) = s.act(Do::Try) {
        let (to, coming) = std::sync::mpsc::channel();
        let mut app = crate::alone(seed, crate::ELEVEN, [0; 2], margins::stage::FIRST)?;
        let t = std::time::Instant::now();
        let trace = crate::trying::watch(&mut app, d);
        eprintln!("[margins] tried in {:?}: {:?}", t.elapsed(), trace.as_ref().map(|t| (t.long(), t.snap, t.end.clone())));
        drop(to.send(trace));
        s.waits(coming);
        for n in 0..6 {
            s.step(None, 0.9);
            take(&mut s, 10 + n)?;
        }
    }
    s.act(Do::Back);
    s.act(Do::Back);
    take(&mut s, 20)?;
    let _ = std::fs::remove_file(place);
    Ok(written)
}

/// Pictures of somebody at their desk: `1000 + club * 10 + role`, the day they sign; below that `office * 100 + pose`.
pub fn desks(seed: u64, size: (u32, u32), out: &str, ats: &[u64]) -> Result<Vec<String>, String> {
    use crate::desk::{Desk, Sitter};
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut field = russet_core::scene::Scene::load(&scenes.join("field.ron").to_string_lossy()).and_then(App::from_scene)?;
    margins::unit::reads(&scenes);
    let mut l = margins::league::League::found(seed);
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let (mut d, mut eye, mut written) = (Desk::default(), Eye::new(), Vec::new());
    let px = (size.0 as f32, size.1 as f32);
    for &n in ats {
        let moments: Vec<(usize, f32)> = if n >= 1000 {
            d.shows(Sitter::of(&l, ((n - 1000) / 10) as u8, (n % 10) as usize), false, true);
            vec![(0, 0.05), (0, 0.45), (0, 0.8), (1, 0.6), (2, 0.6)]
        } else {
            let (c, k) = ((n % l.clubs.len() as u64) as u8, (n % 5) as usize);
            let s = &mut l.clubs[c as usize].staff[k];
            (s.office, s.pose) = ((n / 100) as u8 + 1, (n % 100) as u8 + 1);
            d.about(Sitter::of(&l, c, k));
            vec![(0, 0.0)]
        };
        for (j, (at, u)) in moments.into_iter().enumerate() {
            if n >= 1000 { d.jump(at, u) }
            (0..3).for_each(|_| d.step(0.3));
            if n >= 1000 { d.jump(at, u) }
            let t = std::time::Instant::now();
            d.take(&mut r, true, px.0 / px.1);
            eprintln!("[margins] {n} {j} taken in {:?}", t.elapsed());
            let (mut shapes, mut insets) = (Vec::new(), Vec::new());
            d.over_it(px, crate::ui::scale(px), &mut shapes);
            if let Some(i) = d.picture(px) {
                crate::stand::behind(&mut shapes, &mut insets, i);
            }
            let p = field.world.query_ref::<&Play>().next().copied().unwrap_or_default();
            eye.about(&field.world, &p, 1.0 / 60.0);
            written.push(shot(&mut r, &mut field, &f, n * 10 + j as u64, &eye.view, shapes, &insets, None, Vec::new())?);
        }
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}

/// Pictures of the bay: at each of these moments (which shot, and how far through it: 1050 is half of the second one).
pub fn bay(seed: u64, size: (u32, u32), out: &str, ats: &[u64]) -> Result<Vec<String>, String> {
    use crate::bay::{Bay, Shot, Visit};
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut field = russet_core::scene::Scene::load(&scenes.join("field.ron").to_string_lossy()).and_then(App::from_scene)?;
    margins::unit::reads(&scenes);
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let n = margins::stage::CLUBS.len() as u64;
    let clubs = [(seed % n) as u32, ((seed + 1 + seed / n) % n) as u32];
    let squads: Vec<_> = clubs.iter().flat_map(|c| crate::pilot::Sitter::regulars(*c as usize)).collect();
    let k = &margins::stage::CLUBS[clubs[0] as usize];
    let topic = margins::talk::Topic { quarter: 2, ahead: 4, line: Some(("112".into(), "RECEIVING YARDS".into())), worn: 0.6, said: vec![], part: "LEFT ARM".into(), other: margins::stage::CLUBS[clubs[1] as usize].name.clone(), temper: seed as u32 % 4, seed };
    let visit = Visit {
        star: squads.get(seed as usize % 5).cloned(), name: "B. MARLOWE".into(), what: format!("RECEIVER, {}", k.name.to_uppercase()), words: margins::talk::talks(&topic, true),
        clubs, squads, paints: Some(clubs.map(|c| margins::forge::Paint::club(c as usize, false))), round: None,
    };
    crate::bowl::rise(&mut field, clubs);
    crate::light::falls(&mut field.world, crate::light::Hour::of(0).begins());
    let p = field.world.query_ref::<&Play>().next().copied().unwrap_or_default();
    (0..3).for_each(|_| { field.frame(field.cfg.frame_ns); });
    let round = crate::outlook::Round::of(&field.world, &p, None, 0);
    let visit = Visit { round: round.clone(), ..visit };
    let mut b = Bay::default();
    let t = std::time::Instant::now();
    b.begins(visit, &[(Shot::Rows, 5.0), (Shot::Leaves, 5.8), (Shot::Close(true), 4.6), (Shot::Close(false), 4.6)]);
    let mut eye = Eye::new();
    let px = (size.0 as f32, size.1 as f32);
    let mut written = Vec::new();
    b.has_seen();
    for at in ats {
        b.jump((at / 1000) as usize, (at % 1000) as f32 / 100.0);
        b.take(&mut r, true, Some(px.0 / px.1));
        if written.is_empty() {
            eprintln!("[margins] everybody made in {:?}, {} shots", t.elapsed(), b.many());
        }
        let t = std::time::Instant::now();
        b.take(&mut r, true, Some(px.0 / px.1));
        eprintln!("[margins] taken in {:?}", t.elapsed());
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        b.over_it(px, crate::ui::scale(px), &mut shapes);
        if let Some(i) = b.picture(px) {
            crate::stand::behind(&mut shapes, &mut insets, i);
        }
        let p = field.world.query_ref::<&Play>().next().copied().unwrap_or_default();
        eye.about(&field.world, &p, 1.0 / 60.0);
        written.push(shot(&mut r, &mut field, &f, *at, &eye.view, shapes, &insets, None, round.as_ref().map_or(Vec::new(), |r| r.boards()))?);
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}

/// How somebody takes a ball ([`crate::catches`]): a row of moments for each of these, from two sides, without the stadium.
pub fn catches(ns: &[u64], size: (u32, u32), out: &str) -> Result<Vec<String>, String> {
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: false, prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut written = Vec::new();
    for n in ns {
        let c = crate::catches::case(*n);
        let mut left: Vec<f32> = if std::env::var_os("MARGINS_ON").is_some() { vec![0.10, -0.08, -0.20, -0.34, -0.50, -0.70] } else { vec![0.42, 0.25, 0.12, 0.02, -0.08, -0.35] };
        let mut bad = None;
        let v = crate::catches::one(&c, |app, me, t| {
            if left.first().is_none_or(|x| t > *x) || bad.is_some() {
                return;
            }
            let k = 6 - left.len() as u64;
            left.remove(0);
            crate::light::falls(&mut app.world, crate::light::Hour::of(0).begins());
            let at = |k: usize| app.world.query_ref::<(&russet_core::doll::Limb, &russet_core::components::Transform)>().find(|(l, _)| l.of == me && l.limb == k as u32).map_or(glam::Vec3::ZERO, |x| x.1.pos);
            let hips = at(margins::body::PELVIS);
            let way = glam::Quat::from_rotation_y(-c.way.to_radians()) * glam::Vec3::X;
            for (j, from) in [glam::Vec3::new(-way.z, 0.16, way.x) * 3.4, way * 3.4 + glam::Vec3::Y * 0.5].into_iter().enumerate() {
                let to = hips.with_y(1.1);
                let view = View { eye: to + from, target: to, fov_y_deg: 42.0, near: 0.12, far: 900.0 };
                let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: true, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
                match shot(&mut r, app, &f, n * 100 + k * 2 + j as u64, &view, Vec::new(), &[], None, Vec::new()) {
                    Ok(p) => written.push(p),
                    Err(e) => bad = Some(e),
                }
            }
        })?;
        if let Some(e) = bad {
            return Err(e);
        }
        eprintln!("{v}");
    }
    Ok(written)
}

/// A play of a league that was only worked out, as it is shown again ([`crate::recap`]): the `k`th of the large ones of a
/// game, at so many hundredths of a second.
pub fn recap(seed: u64, k: usize, size: (u32, u32), out: &str, ats: &[u64]) -> Result<Vec<String>, String> {
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    margins::unit::reads(&scenes);
    let mut l = margins::league::League::found(seed);
    (0..3).for_each(|_| drop(l.advance_week()));
    let id = l.games.iter().find(|g| g.week == l.week).map_or(0, |g| g.id);
    l.simulate(id, None);
    let snaps = l.game(id).and_then(|g| g.played.as_ref()).map_or(Vec::new(), |p| p.snaps.clone());
    let n = (0..snaps.len()).filter(|i| margins::ahead::big(&snaps[*i])).nth(k).ok_or("no such play")?;
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let mut c = crate::recap::Recap::default();
    let says = crate::office::tells(&l, &snaps[n]);
    println!("{says}");
    let t = std::time::Instant::now();
    c.asks(crate::recap::Ask::of(&l, id, n, says).ok_or("nothing to see")?, scenes, true);
    c.take(&mut r, true);
    eprintln!("[margins] there after {:?}, {}", t.elapsed(), if c.fails { "it never came to that" } else { "found" });
    c.begins();
    eprintln!("[margins] {:.1} s long", c.long());
    let px = (size.0 as f32, size.1 as f32);
    let mut written = Vec::new();
    for at in ats {
        c.jump(*at as f32 / 100.0);
        let mut shapes = Vec::new();
        c.over_it(px, crate::ui::scale(px), false, &mut shapes);
        written.extend(c.draw(&mut r, 1.0 / 60.0, |r, app, view| shot(r, app, &f, *at, view, shapes, &[], None, Vec::new())).ok_or("nothing to see")?);
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}

/// A channel's show ([`crate::newsroom`]), the `k`th channel's about the last week it had one: these parts of it (of those
/// with a place of their own each, or all), some way into each.
pub fn newsroom(seed: u64, k: usize, size: (u32, u32), out: &str, ats: &[u64]) -> Result<Vec<String>, String> {
    margins::plug_in();
    let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
    let mut field = russet_core::scene::Scene::load(&scenes.join("field.ron").to_string_lossy()).and_then(App::from_scene)?;
    margins::unit::reads(&scenes);
    let mut l = margins::league::League::found(seed);
    while l.new_channel() {}
    l.channels[k].often = 3;
    (0..3).for_each(|_| drop(l.advance_week()));
    margins::brand::wears(&l);
    let week = *l.shows_of(k).first().ok_or("no show")?;
    let s = margins::league::report::show(&l, k, week).ok_or("no show")?;
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: std::env::var_os("MARGINS_CHECK").is_some(), prefer: None, pipelines: None, nvidia: None })?;
    let mut r = Renderer::offscreen(gpu, size.0, size.1, 4);
    crate::kit::hand_over(&mut r, true);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let f = Film { frames: 0, shots: Vec::new(), size, out: out.into(), beside: false, on: None, menu: false, bench: false, sets: None, cam: 0, theater: false };
    let (eye, px) = (Eye::new(), (size.0 as f32, size.1 as f32));
    let mut written = Vec::new();
    for (i, p) in s.items.iter().enumerate() {
        println!("{i}: {:?} [{}] {}: {}", p.scene, p.part, p.who, p.text);
    }
    let mut n = crate::newsroom::Newsroom::default();
    n.begins(&l, &s, scenes);
    // (998: all of it as it goes, without pictures: when each part comes, and how long anything was waited for.)
    if ats.contains(&998) {
        // (As in a window.)
        r.background = true;
        let (t, mut was, mut waited) = (std::time::Instant::now(), usize::MAX, 0.0f32);
        let mut before = std::time::Instant::now();
        let mut slow = 0.0f32;
        while !n.over {
            let dt = before.elapsed().as_secs_f32();
            before = std::time::Instant::now();
            n.step(dt.min(0.1));
            n.take(&mut r, false, px.0 / px.1);
            slow = slow.max(before.elapsed().as_secs_f32());
            // (A picture has to be drawn, however small, for the card to let go of what is old.)
            r.insets = n.picture((64.0, 36.0)).into_iter().collect();
            if n.field().filter(|c| c.runs).and_then(|c| c.draw(&mut r, dt.min(0.1), |r, app, view| r.render(&mut app.world, view))).is_none() {
                r.render(&mut field.world, &eye.view);
            }
            waited = waited.max(n.waited());
            let (at, _) = n.stands();
            if at != was && (n.picture(px).is_some() || n.field().is_some_and(|c| c.runs)) {
                println!("{:6.1} s: part {at} ({:?}), waited {waited:.1} s, slowest step {:.0} ms", t.elapsed().as_secs_f32(), s.items.get(at).map(|i| &i.scene), slow * 1e3);
                (was, waited, slow) = (at, 0.0, 0.0);
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
        return Ok(Vec::new());
    }
    // (999: the card before it.)
    for at in ats {
        if *at != 999 {
            // (Hundreds: how far into it, in tenths.)
            n.jump((*at % 100) as usize, if *at >= 100 { (*at / 100) as f32 * 0.1 } else { 0.7 });
            n.take(&mut r, true, px.0 / px.1);
        }
        let (mut shapes, mut insets) = (Vec::new(), Vec::new());
        n.over_it(px, crate::ui::scale(px), 46.0 * crate::ui::scale(px), &mut shapes);
        if let Some(i) = n.picture(px) {
            crate::stand::behind(&mut shapes, &mut insets, i);
        }
        if let Some(c) = n.field().filter(|c| c.runs) {
            written.extend(c.draw(&mut r, 1.0 / 60.0, |r, app, view| shot(r, app, &f, *at, view, shapes, &[], None, Vec::new())).ok_or("nothing to see")?);
            continue;
        }
        written.push(shot(&mut r, &mut field, &f, *at, &eye.view, shapes, &insets, None, Vec::new())?);
    }
    eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    Ok(written)
}
