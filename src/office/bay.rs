//! The garage behind a person's page: the scene for whoever is looked at, made beside the window's own thread, and from
//! where it is seen. Whoever the page is about just now stands in the middle of it, the pilot or the unit.

use glam::{Quat, Vec3};
use margins::garage::{self, PILOT, UNIT};
use margins::league::fixture::Dressed;
use russet_core::App;
use russet_core::components::{Name, Transform};
use russet_core::scene::Scene;
use russet_render::View;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

#[derive(Default)]
pub struct Bay {
    pub app: Option<App>,
    /// What stands in it, what is on its way, and for how long nothing else has been asked for.
    has: u64,
    coming: Option<(u64, Receiver<Result<App, String>>)>,
    asked: u64,
    waits: f32,
    /// The one before: what the graphics card was given stays until the next one's is there.
    old: Option<App>,
    /// How many pictures in a row everything of it has been there, and how much of a veil hangs before it until then.
    steady: u32,
    pub veil: f32,
    /// Since the last one came.
    pub since: f32,
    /// Somebody is made to look otherwise: the panels are those for that.
    pub shapes: bool,
    /// The page is about the unit (else the pilot), and how far the view has gone over to it.
    pub unit: bool,
    lean: f32,
    /// Which colour is chosen.
    pub slot: u8,
    /// How far each is turned round (radians): the pilot, the unit; and where that is going.
    turn: [f32; 2],
    goal: [f32; 2],
    clock: f32,
    /// The mouse holds them.
    pub drags: Option<f32>,
}

fn folder() -> PathBuf {
    // (In full: the scene lies somewhere else.)
    let f = russet_core::cache::folder().map_or_else(std::env::temp_dir, |f| f.with_file_name("margins-faces"));
    std::path::absolute(&f).unwrap_or(f)
}

/// The scene with somebody in it.
pub fn build(d: &Dressed, club: Option<u8>, scenes: &Path) -> Result<App, String> {
    let dir = folder();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let face = dir.join(format!("{:016x}.png", garage::key(&d.look)));
    if !face.is_file() {
        // (Only those looked at lately are kept.)
        let mut old: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "png")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
        old.sort();
        for (_, f) in old.iter().rev().skip(40) {
            let _ = std::fs::remove_file(f);
        }
        let (w, h, dots) = garage::sheet(&d.look);
        let new = face.with_extension("new");
        russet_render::write_png(&new, w, h, &dots)?;
        std::fs::rename(&new, &face).map_err(|e| e.to_string())?;
    }
    let text = garage::text(d, club, &face.to_string_lossy());
    App::from_scene(Scene::load_text(&scenes.join("garage.ron").to_string_lossy(), &text)?)
}

impl Bay {
    /// This one is to stand there.
    pub fn shows(&mut self, d: &Dressed, club: Option<u8>, scenes: &Path) {
        let key = format!("{:?}{:?}{:?}{:?}{}{}{:?}{}", d.spec, d.paint, d.look, d.suit, d.number, d.temper, club, d.uid).bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)).max(1);
        if key != self.asked {
            (self.asked, self.waits) = (key, 0.0);
        }
        if let Some((k, r)) = &self.coming {
            match r.try_recv() {
                Ok(Ok(app)) => {
                    // (Something newer may have been asked for by now; it is still nearer to that than what is there.)
                    self.old = self.app.replace(app);
                    (self.has, self.since, self.steady, self.veil) = (*k, 0.0, 0, 1.0);
                    self.coming = None;
                }
                Ok(Err(e)) => {
                    eprintln!("[margins] the garage: {e}");
                    self.has = *k;
                    self.coming = None;
                }
                Err(TryRecvError::Disconnected) => self.coming = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        // (Not for everything somebody only passes over.)
        if self.has != key && self.coming.is_none() && (self.waits > 0.08 || self.app.is_none()) {
            let (d, scenes) = (d.clone(), scenes.to_path_buf());
            let (to, r) = channel();
            std::thread::spawn(move || drop(to.send(build(&d, club, &scenes))));
            self.coming = Some((key, r));
        }
    }

    /// Whether what stands there is who is asked for.
    pub fn there(&self) -> bool {
        self.app.is_some() && self.has == self.asked
    }

    /// Whether all of it is on the graphics card (once a picture).
    pub fn settles(&mut self, all: bool) {
        self.steady = if all { self.steady + 1 } else { 0 };
    }
    pub fn settled(&self) -> bool {
        self.steady > 1
    }

    pub fn step(&mut self, dt: f32) {
        if self.settled() {
            self.veil = (self.veil - dt / 0.22).max(0.0);
        }
        self.clock += dt;
        self.since += dt;
        self.waits += dt;
        self.lean += ((self.unit as u32 as f32) - self.lean) * (1.0 - (-5.0 * dt).exp());
        for (t, g) in self.turn.iter_mut().zip(self.goal) {
            *t += (g - *t) * (1.0 - (-9.0 * dt).exp());
        }
    }

    /// Whoever is in the middle turns by so much (radians).
    pub fn turns(&mut self, by: f32) {
        self.goal[self.unit as usize] += by;
    }
    /// The mouse goes on to `x`, and holds them.
    pub fn dragged(&mut self, x: f32) {
        if let Some(was) = self.drags {
            self.turns((x - was) * 0.008);
            self.drags = Some(x);
        }
    }
    pub fn faces_front(&mut self) {
        self.goal = self.goal.map(|g| (g / std::f32::consts::TAU).round() * std::f32::consts::TAU);
    }

    /// Everybody where they belong.
    pub fn stand(&mut self) {
        let Some(app) = &mut self.app else { return };
        for (n, t) in app.world.query::<(&Name, &mut Transform)>() {
            match n.0.as_str() {
                "pilot" => t.rot = Quat::from_rotation_y(-0.10 + self.turn[0]),
                "unit" => t.rot = Quat::from_rotation_y(0.14 + 0.16 * self.lean + self.turn[1]),
                _ => {}
            }
        }
    }

    /// Where it is seen from. The panels are on the left, so whoever it is about stands right of the middle.
    pub fn view(&self, wide: f32) -> View {
        let u = self.lean * self.lean * (3.0 - 2.0 * self.lean);
        let (a, b) = ((self.clock * 0.33).sin() * 0.05, (self.clock * 0.24).cos() * 0.03);
        let fov = 27.0 + (25.0 - 27.0) * u;
        // (So far to the right of the middle, as a share of half the picture.)
        let place = |at: [f32; 3], far: f32, x: f32, eye: f32, high: f32, side: f32| {
            let half = far * (fov * 0.5f32).to_radians().tan() * wide;
            let z = at[2] + x * half;
            (Vec3::new(at[0] + far, eye, z + side), Vec3::new(at[0], high, z))
        };
        let (e0, t0) = place(PILOT, 4.25, if self.shapes { 0.36 } else { 0.42 }, 0.92, 1.00, 0.42);
        let (e1, t1) = place(UNIT, 6.3, if self.shapes { 0.46 } else { 0.56 }, 1.15, 1.24, -2.1);
        View { eye: e0.lerp(e1, u) + Vec3::new(0.0, b, a), target: t0.lerp(t1, u), fov_y_deg: fov, near: 0.1, far: 80.0 }
    }
}
