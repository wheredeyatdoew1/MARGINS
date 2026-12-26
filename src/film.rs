//! Pictures of a play without a window: `margins film`.

use crate::eye::Eye;
use crate::steps::Steps;
use crate::ui::Ui;
use margins::play::Play;
use russet_core::App;
use russet_render::{Gpu, GpuOptions, Renderer};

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

/// Runs `app` and draws the frames asked for as the window would show them.
pub fn film(app: &mut App, f: &Film, mut each: impl FnMut(&mut App, u64, &Eye)) -> Result<Vec<String>, String> {
    // (MARGINS_CHECK=1: with Vulkan's own checks, if they are installed.)
    let check = std::env::var_os("MARGINS_CHECK").is_some();
    let gpu = Gpu::new(GpuOptions { surface_extensions: &[], validation: check, prefer: None, pipelines: None })?;
    let mut r = Renderer::offscreen(gpu, f.size.0, f.size.1, 4);
    std::fs::create_dir_all(&f.out).map_err(|e| e.to_string())?;
    let (mut eye, mut ui) = (Eye::new(), Ui::new(f.crew.clone()));
    ui.crew.take(&mut r, true);
    let mut steps = Steps::new();
    let dt = app.cfg.frame_ns as f32 * 1e-9;
    let size = (f.size.0 as f32, f.size.1 as f32);
    let mut written = Vec::new();
    for n in 1..=f.frames {
        each(app, n, &eye);
        app.frame(app.cfg.frame_ns);
        steps.look(&mut app.world);
        let Some(p) = app.world.query_ref::<&Play>().next().copied() else { continue };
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
        r.shapes = shapes;
        r.insets.clone_from(&ui.insets);
        r.render(&mut app.world, &eye.view).ok_or("no picture came out")?;
        if let (_, Some(px)) = r.finish() {
            let path = std::path::Path::new(&f.out).join(format!("f{n:05}.png"));
            russet_render::write_png(&path, f.size.0, f.size.1, &px)?;
            written.push(path.display().to_string());
        }
    }
    if check {
        eprintln!("[margins] validation errors: {}", russet_render::VALIDATION_ERRORS.load(std::sync::atomic::Ordering::Relaxed));
    }
    Ok(written)
}
