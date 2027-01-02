//! The stadium of a club on the page where somebody changes it ([`crate::office`]): the real one, empty, with a camera that
//! goes to whatever is changed and can be turned round it. What is new is painted on a thread of its own and then laid at once.

use crate::bowl;
use glam::Vec3;
use margins::ground::{self, Ground, Laid};
use margins::play::Play;
use margins::seats::IN;
use russet_core::App;
use russet_core::fx::Tuft;
use russet_ecs::Entity;
use russet_render::{Kept, Renderer, View};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

/// An empty field.
pub struct Empty {
    pub app: App,
    pub seat: Entity,
}
type Paint = (Arc<Laid>, Arc<Vec<Tuft>>);

/// Where the camera is: what it looks at, from which side (0: from where television sits), from how high up, and how far away.
#[derive(Clone, Copy, Debug)]
struct At {
    to: Vec3,
    yaw: f32,
    pitch: f32,
    far: f32,
}
const DEG: f32 = std::f32::consts::PI / 180.0;
/// Of the field, the numbers, the middle, an end zone and the stadium.
fn views(k: usize) -> At {
    let at = |x: f32, y: f32, z: f32, yaw: f32, pitch: f32, far: f32| At { to: Vec3::new(x, y, z), yaw: yaw * DEG, pitch: pitch * DEG, far };
    match k {
        0 => at(0.0, 0.0, 2.0, 24.0, 34.0, 66.0),
        1 => at(-18.3, 0.0, 15.0, 0.0, 38.0, 17.0),
        2 => at(0.0, 0.0, 0.0, 0.0, 46.0, 24.0),
        3 => at(-50.3, 0.0, 0.0, 90.0, 30.0, 36.0),
        _ => at(0.0, 9.0, -30.0, 18.0, 6.0, 66.0),
    }
}

#[derive(Default)]
pub struct Yard {
    club: Option<u8>,
    coming: Option<Receiver<Option<Box<Empty>>>>,
    pub empty: Option<Box<Empty>>,
    pub kept: Option<Kept>,
    left: Option<usize>,
    /// How it is to look, how it looks now, and the paint that is on its way.
    want: Option<Ground>,
    has: Option<Ground>,
    paint: Option<Receiver<Paint>>,
    /// (Whose lawn it is stays known as long as this is there.)
    lawn: Option<Paint>,
    hour: f32,
    lit: f32,
    now: Option<At>,
    goal: Option<At>,
    view: usize,
    pub drags: Option<[f32; 2]>,
    /// Since it was asked for, and since it could be seen (s).
    waits: f32,
    t: f32,
}

impl Yard {
    /// The stadium of this club, with this ground.
    pub fn shows(&mut self, club: u8, g: Ground, scenes: &PathBuf) {
        if self.club != Some(club) {
            self.leaves();
            self.club = Some(club);
            let (to, coming) = channel();
            let (scenes, first) = (scenes.clone(), g.clone());
            std::thread::spawn(move || {
                let _ = to.send(build(&scenes, club, first));
            });
            (self.coming, self.has, self.hour) = (Some(coming), Some(g.clone()), 13.0);
        }
        self.want = Some(g);
    }
    pub fn leaves(&mut self) {
        if let Some(e) = self.empty.take() {
            std::thread::spawn(move || drop(e));
        }
        *self = Yard::default();
    }
    pub fn runs(&self) -> bool {
        self.left == Some(0) && self.empty.is_some()
    }
    /// There is none to be had (and the page has to do without).
    pub fn fails(&self) -> bool {
        self.club.is_some() && self.coming.is_none() && self.empty.is_none()
    }
    #[cfg(test)]
    pub fn nowhere() -> Yard {
        Yard { club: Some(0), ..Yard::default() }
    }
    /// How much of it is done (0 to 1), and how long it has been there (s).
    pub fn done(&self) -> f32 {
        match (&self.empty, self.left) {
            (Some(_), Some(n)) => 0.70 + 0.30 / (1.0 + n as f32 / 40.0),
            (Some(_), None) => 0.70,
            _ => 0.70 * (1.0 - (-self.waits / 2.5).exp()),
        }
    }
    pub fn since(&self) -> f32 {
        self.t
    }
    /// What time it is there (hours).
    pub fn hour(&self) -> f32 {
        self.hour
    }
    pub fn dawns(&mut self, hour: f32) {
        self.hour = hour;
    }

    /// Looks at that (0: the field, ..).
    pub fn looks(&mut self, k: usize) {
        if self.view != k || self.goal.is_none() {
            (self.view, self.goal) = (k, Some(views(k)));
        }
    }
    pub fn dragged(&mut self, m: [f32; 2]) {
        let (Some(was), Some(g)) = (self.drags.replace(m), &mut self.goal) else { return };
        g.yaw -= (m[0] - was[0]) * 0.0045;
        g.pitch = (g.pitch + (m[1] - was[1]) * 0.0035).clamp(3.0 * DEG, 88.0 * DEG);
    }
    pub fn nears(&mut self, by: i32) {
        if let Some(g) = &mut self.goal {
            g.far = (g.far * 1.10f32.powi(by)).clamp(6.0, 80.0);
        }
    }
    pub fn turns(&mut self, by: f32) {
        if let Some(g) = &mut self.goal {
            g.yaw += by;
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.waits += dt;
        if self.runs() {
            self.t += dt;
        }
        let (Some(g), Some(n)) = (self.goal, &mut self.now) else {
            self.now = self.goal;
            return;
        };
        let u = 1.0 - (-dt * if self.drags.is_some() { 18.0 } else { 4.5 }).exp();
        n.to = n.to.lerp(g.to, u);
        n.yaw += (g.yaw - n.yaw) * u;
        n.pitch += (g.pitch - n.pitch) * u;
        n.far += (g.far - n.far) * u;
    }

    /// Takes in what is there by now, and has the renderer make the rest beside what is on the screen (`all`: waits for it).
    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        if let Some(c) = &self.coming {
            match if all { c.recv().map_err(|_| TryRecvError::Disconnected) } else { c.try_recv() } {
                Ok(e) => (self.coming, self.empty) = (None, e),
                Err(TryRecvError::Disconnected) => self.coming = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        let (Some(e), Some(club)) = (&mut self.empty, self.club) else { return };
        // What is new about it: one after the other, and only the last one counts.
        if self.paint.is_none() && self.want != self.has && let Some(g) = self.want.clone() {
            let (to, coming) = channel();
            self.has = Some(g.clone());
            std::thread::spawn(move || {
                let on = ground::lays(club as usize, g);
                let lawn = bowl::lawn(&on);
                let _ = to.send((on, lawn));
            });
            self.paint = Some(coming);
        }
        if let Some(c) = &self.paint {
            match if all { c.recv().map_err(|_| TryRecvError::Disconnected) } else { c.try_recv() } {
                Ok(p) => {
                    bowl::lays(&mut e.app.world, &p.0);
                    (self.paint, self.lawn) = (None, Some(p));
                }
                Err(TryRecvError::Disconnected) => self.paint = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.lit != self.hour {
            self.lit = self.hour;
            crate::light::falls(&mut e.app.world, self.hour);
        }
        if self.left == Some(0) {
            return;
        }
        let k = self.kept.get_or_insert_with(|| r.keep());
        let room = r.memory().limit / 5;
        if all {
            r.prepare_all(k, &e.app.world, room);
        }
        self.left = Some(r.prepare(k, &e.app.world, room));
    }

    /// What is seen of it, beside a panel that covers so much of the window on the left (0 to 1).
    pub fn sees(&self, shape: f32, panel: f32) -> View {
        let a = self.now.unwrap_or(views(0));
        let fov = 46.0f32;
        let out = Vec3::new(a.yaw.sin() * a.pitch.cos(), a.pitch.sin(), a.yaw.cos() * a.pitch.cos());
        // (Whatever it is about is in the middle of what is left of the window.)
        let right = Vec3::new(a.yaw.cos(), 0.0, -a.yaw.sin());
        let aside = right * (-(panel * shape) * a.far * (fov * 0.5 * DEG).tan());
        let mut eye = a.to + out * a.far;
        // (Neither in the stands nor in the ground.)
        let up = ((eye.y - 2.0) / 12.0).clamp(0.0, 1.0) * 15.0 - 1.5;
        let most = [IN[0] + up, IN[1] + up];
        eye = Vec3::new(eye.x.clamp(-most[0], most[0]), eye.y.max(0.6), eye.z.clamp(-most[1], most[1]));
        View { eye: eye + aside, target: a.to + aside, fov_y_deg: fov, near: 0.12, far: crate::lens::FAR }
    }
    /// A picture of it, with a renderer that has this field on it.
    pub fn draw<T>(&mut self, r: &mut Renderer, shape: f32, panel: f32, draws: impl FnOnce(&mut Renderer, &mut App, &View) -> T) -> Option<T> {
        let view = self.sees(shape, panel);
        let (e, k) = (self.empty.as_mut()?, self.kept.as_mut()?);
        r.trade(k);
        let out = draws(r, &mut e.app, &view);
        r.trade(k);
        Some(out)
    }
}

/// The field of `scenes/field.ron` with nobody on it, in the stadium of this club.
fn build(scenes: &std::path::Path, club: u8, g: Ground) -> Option<Box<Empty>> {
    let text = margins::stage::field_of(scenes, "", "").ok()?;
    let mut scene = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &text).ok()?;
    scene.seed = 1;
    let mut app = App::from_scene(scene).ok()?;
    let clubs = [club as u32, if club == 0 { 1 } else { 0 }];
    let (seat, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p))?;
    (p.clubs, p.drill, p.eleven, p.quarter, p.left) = (clubs, margins::play::MATCH, 1, 1, 900.0);
    app.world.insert(seat, p);
    margins::unit::reads(scenes);
    bowl::rise(&mut app, clubs);
    bowl::lays(&mut app.world, &ground::lays(club as usize, g));
    Some(Box::new(Empty { app, seat }))
}
