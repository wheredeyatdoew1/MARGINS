//! Pictures of a play without a window: `margins film`.

use crate::eye::Eye;
use crate::replay::Replay;
use crate::steps::Steps;
use crate::ui::Ui;
use margins::play::Play;
use russet_core::App;
use russet_render::{Gpu, GpuOptions, Inset, Renderer, UiShape, View};

pub struct Film {
    pub frames: u64,
    /// Which frames are written.
    pub shots: Vec<u64>,
    pub size: (u32, u32),
    pub out: String,
    /// Seen from the sideline, without the interface.
    pub beside: bool,
    /// With the menu open.
    pub menu: bool,
    /// Where the pilots are.
    pub crew: std::path::PathBuf,
}

fn shot(r: &mut Renderer, app: &mut App, f: &Film, n: u64, view: &View, shapes: Vec<UiShape>, insets: &[Inset]) -> Result<String, String> {
    r.shapes = shapes;
    r.insets = insets.to_vec();
    r.render(&mut app.world, view).ok_or("no picture came out")?;
    let path = std::path::Path::new(&f.out).join(format!("f{n:05}.png"));
    let (_, Some(px)) = r.finish() else { return Err("no picture came out".into()) };
    russet_render::write_png(&path, f.size.0, f.size.1, &px)?;
    Ok(path.display().to_string())
}

/// Runs `app` and draws the frames asked for as the window would show them.
pub fn film(app: &mut App, f: &Film, mut each: impl FnMut(&mut App, u64, &Eye)) -> Result<Vec<String>, String> {
    // (MARGINS_CHECK=1: with Vulkan's own checks, if they are installed.)
    let check = std::env::var_os("MARGINS_CHECK").is_some();
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: check, prefer: None, pipelines: None })?;
    let mut r = Renderer::offscreen(gpu, f.size.0, f.size.1, 4);
    std::fs::create_dir_all(&f.out).map_err(|e| e.to_string())?;
    let (mut eye, mut ui) = (Eye::new(), Ui::new(f.crew.clone()));
    ui.crew.bring(app.world.query_ref::<&Play>().next().map_or(margins::stage::FIRST, |p| p.clubs));
    ui.crew.take(&mut r, true);
    let mut steps = Steps::new();
    let mut replay = Replay::default();
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    let size = (f.size.0 as f32, f.size.1 as f32);
    let mut written = Vec::new();
    for n in 1..=f.frames {
        let p = app.world.query_ref::<&Play>().next().copied().unwrap_or_default();
        let mut again = None;
        if !f.beside && (replay.on() || replay.begins(&app.world, &p)) {
            again = replay.show(&mut app.world, dt, false);
        }
        if let Some(view) = again {
            let shapes = ui.replay(&app.world, &p, &replay, size, dt);
            if f.shots.contains(&n) {
                written.push(shot(&mut r, app, f, n, &view, shapes, &ui.insets)?);
            }
            continue;
        }
        each(app, n, &eye);
        app.frame(app.cfg.frame_ns);
        steps.look(&mut app.world);
        let Some(p) = app.world.query_ref::<&Play>().next().copied() else { continue };
        replay.watch(&app.world, &p, dt);
        let shapes = if f.beside {
            eye.beside(&app.world, &p, dt);
            Vec::new()
        } else {
            eye.follow(&app.world, &p, dt);
            ui.draw(&app.world, &p, &eye, size, dt, f.menu)
        };
        if !f.shots.contains(&n) {
            continue;
        }
        written.push(shot(&mut r, app, f, n, &eye.view, shapes, &ui.insets)?);
    }
    if check {
        eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    }
    Ok(written)
}
