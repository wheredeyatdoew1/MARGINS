//! The game in its window.

use crate::chime::Chime;
use crate::menu::{Act, Menu, Screen};
use crate::replay::Replay;
use crate::steps::Steps;
use crate::eye::Eye;
use crate::pads::{Ask, Controller, Hands, Keys};
use crate::ui::Ui;
use margins::play::{MATCH, Play};
use margins::{A, AGAIN, AUTO, Athlete, JUMP, Pad, SNAP};
use russet_audio::out::Player;
use russet_audio::{Listener, Out, Scape};
use russet_core::App;
use russet_core::components::Time;
use russet_core::scene::Scene;
use russet_ecs::Entity;
use russet_render::pace::Pacing;
use russet_render::swapchain::{Swapchain, required_extensions};
use russet_render::{Gpu, GpuOptions, Renderer, UiShape, View};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{CursorIcon, Fullscreen, Window, WindowId};

const LOUD: f32 = 0.8;

struct Game {
    app: App,
    seat: Entity,
    // (Before the window: it draws on it.)
    renderer: Option<Renderer>,
    window: Option<Window>,
    eye: Eye,
    ui: Ui,
    menu: Menu,
    /// What stands on the versus screen: it is made while the menu shows already.
    front: Option<App>,
    coming: Receiver<Result<App, String>>,
    /// The match before (what the graphics card was given stays until the next one's is there).
    old: Option<App>,
    scenes: PathBuf,
    seed: Option<u64>,
    keys: Keys,
    pad: Controller,
    sent: Pad,
    /// Pressed on the screen since the game last looked.
    clicked: u32,
    tick: u64,
    paused: bool,
    silent: bool,
    last: Instant,
    player: Player,
    scape: Scape,
    chime: Chime,
    steps: Steps,
    replay: Replay,
    /// What was pressed a frame ago.
    held: u32,
    /// How hard the person's player was hit, a frame ago.
    jolt: f32,
    error: Option<String>,
}

/// The scene: beside the program, below where it was started, or in the checkout it was built in.
fn field() -> Result<PathBuf, String> {
    let name = Path::new("scenes/field.ron");
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let mut places: Vec<PathBuf> = beside.iter().map(|b| b.join(name)).collect();
    places.push(name.into());
    places.push(Path::new("projects/MARGINS").join(name));
    // (target/release/margins, two folders below the engine.)
    places.extend(beside.iter().map(|b| b.join("../../projects/MARGINS").join(name)));
    places.push(Path::new(env!("CARGO_MANIFEST_DIR")).join(name));
    places.into_iter().find(|p| p.is_file()).ok_or("scenes/field.ron is missing: keep the `scenes` folder beside the program".into())
}

/// The game with these two clubs on the field, and where its [`Play`] is.
fn stage(scenes: &Path, clubs: [u32; 2], seed: u64, set: impl FnOnce(&mut Play)) -> Result<(App, Entity), String> {
    let mut scene = Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &margins::stage::field(scenes, clubs)?)?;
    scene.seed = seed;
    eprintln!("[margins] seed {seed}");
    let mut app = App::from_scene(scene)?;
    let (seat, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).ok_or("field.ron: nothing in it has a Play")?;
    p.clubs = clubs;
    set(&mut p);
    app.world.insert(seat, p);
    Ok((app, seat))
}

fn chance() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64 % 1_000_000)
}

/// Opens it: at the menu, or in a drill (`Some`: which, and on which side of the ball).
pub fn open(drill: Option<(u32, u32)>, seed: Option<u64>) -> Result<(), String> {
    margins::plug_in();
    let path = field()?;
    let scenes = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let (app, seat) = stage(&scenes, margins::stage::FIRST, seed.unwrap_or_else(chance), |p| match drill {
        Some((drill, side)) => (p.drill, p.side, p.opens) = (drill, side, 2),
        // (Behind the menu a match plays by itself.)
        None => (p.drill, p.auto) = (MATCH, 1),
    })?;
    let mut ui = Ui::new(scenes.join("crew"));
    ui.crew.bring(margins::stage::FIRST);
    let (to, coming) = channel();
    let versus = scenes.join("versus.ron");
    std::thread::spawn(move || to.send(Scene::load(&versus.to_string_lossy()).and_then(App::from_scene)));
    let mut g = Game {
        app,
        seat,
        renderer: None,
        window: None,
        eye: Eye::new(),
        ui,
        menu: Menu::new(if drill.is_some() { Screen::Field } else { Screen::Hub }),
        front: None,
        coming,
        old: None,
        scenes,
        seed,
        keys: Keys::default(),
        pad: Controller::new(),
        sent: Pad::default(),
        clicked: 0,
        tick: 0,
        paused: false,
        silent: false,
        last: Instant::now(),
        player: Player::start(Out::Headphones, LOUD),
        scape: Scape::new(path.parent().unwrap_or(Path::new("."))),
        chime: Chime::new(),
        steps: Steps::new(),
        replay: Replay::default(),
        held: 0,
        jolt: 0.0,
        error: None,
    };
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    el.set_control_flow(ControlFlow::Poll);
    el.run_app(&mut g).map_err(|e| e.to_string())?;
    g.error.map_or(Ok(()), Err)
}

impl Game {
    fn init(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let attrs = Window::default_attributes().with_title("MARGINS").with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        let dh = window.display_handle().map_err(|e| e.to_string())?.as_raw();
        let wh = window.window_handle().map_err(|e| e.to_string())?.as_raw();
        let pipelines = russet_core::cache::folder().map(|f| f.with_file_name("pipelines"));
        let gpu = Gpu::new(GpuOptions { surface_extensions: required_extensions(dh)?, validation: false, prefer: None, pipelines })?;
        let (size, pacing) = (window.inner_size(), Pacing::default());
        let sc = Swapchain::new(&gpu, dh, wh, size.width, size.height, pacing.vsync)?;
        let mut r = Renderer::windowed(gpu, sc, 4);
        r.set_pacing(pacing);
        r.pacer.refresh = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map(|r| Duration::from_secs_f64(1000.0 / r as f64));
        eprintln!("[margins] {} ({})", r.gpu.name, r.gpu.driver);
        (self.renderer, self.window, self.last) = (Some(r), Some(window), Instant::now());
        Ok(())
    }

    fn ask(&mut self, el: &ActiveEventLoop, a: Ask) {
        match a {
            // (Escape is the way back from the versus screen; the menu has nothing behind it.)
            Ask::Pause if self.menu.at != Screen::Field => self.does(Act::Back),
            Ask::Pause => {
                self.paused = !self.paused;
                if self.paused {
                    let mut b = self.scape.silence();
                    b.cmds.push((b.from, Chime::ring(&self.chime.tick, 0.25)));
                    self.player.play(b);
                } else {
                    self.scape.forget();
                }
            }
            Ask::Hints => self.ui.hints = !self.ui.hints,
            Ask::Sound => {
                self.silent = !self.silent;
                self.player.volume(if self.silent { 0.0 } else { LOUD });
            }
            Ask::Full => {
                if let Some(w) = &self.window {
                    w.set_fullscreen(w.fullscreen().is_none().then_some(Fullscreen::Borderless(None)));
                }
            }
            // (Only from the pause, so that no stray key ends a game: to the menu, and from there out.)
            Ask::Quit if self.menu.at == Screen::Hub => el.exit(),
            Ask::Quit if self.paused => self.leave(),
            Ask::Quit => {}
        }
    }

    /// Something chosen in a menu.
    fn does(&mut self, a: Act) {
        let begins = self.menu.act(a);
        self.click(if begins { 0.5 } else { 0.25 });
        if begins {
            if let Err(e) = self.kick_off() {
                eprintln!("[margins] {e}");
                self.menu.show(Screen::Hub);
            }
        }
    }

    fn click(&mut self, loud: f32) {
        let mut b = self.scape.silence();
        b.cmds.push((b.from, Chime::ring(&self.chime.tick, loud)));
        self.player.play(b);
    }

    /// A match between the chosen clubs.
    fn kick_off(&mut self) -> Result<(), String> {
        let clubs = self.menu.clubs();
        let (app, seat) = stage(&self.scenes, clubs, self.seed.unwrap_or_else(chance), |p| (p.drill, p.auto) = (MATCH, 0))?;
        self.old = Some(std::mem::replace(&mut self.app, app));
        self.seat = seat;
        self.begin();
        self.ui.crew.bring(clubs);
        Ok(())
    }

    /// Everything that remembers the match before starts over.
    fn begin(&mut self) {
        (self.eye, self.replay, self.steps) = (Eye::new(), Replay::default(), Steps::new());
        (self.sent, self.clicked, self.tick, self.jolt, self.paused) = (Pad::default(), 0, 0, 0.0, false);
        self.keys.seen();
        self.pad.seen();
        self.scape.forget();
    }

    /// Back to the menu; the match goes on behind it by itself.
    fn leave(&mut self) {
        if self.replay.on() {
            self.replay.end(&mut self.app.world);
        }
        if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
            self.app.world.insert(self.seat, Play { drill: MATCH, auto: 1, phase: if p.drill == MATCH { p.phase } else { margins::play::FRESH }, ..p });
        }
        self.begin();
        self.menu.show(Screen::Hub);
    }

    /// A frame of the menu or of the versus screen.
    fn front(&mut self, gone: Duration) {
        let dt = gone.as_secs_f32();
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        for a in self.menu.asks(hands) {
            self.does(a);
        }
        if self.front.is_none() {
            match self.coming.try_recv() {
                Ok(Ok(app)) => (self.front, self.menu.ready) = (Some(app), true),
                Ok(Err(e)) => eprintln!("[margins] {e}"),
                Err(_) => {}
            }
        }
        self.menu.step(dt);
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let hot = self.menu.under(self.ui.mouse);
        let shapes = self.menu.draw((size.width as f32, size.height as f32), hot, self.ui.keys, dt);
        self.ui.insets.clear();
        match (self.menu.at, &mut self.front) {
            (Screen::Versus, Some(front)) => {
                front.frame(gone.as_nanos() as u64);
                self.menu.stand(&mut front.world);
                let view = self.menu.view();
                self.draw(&view, shapes);
            }
            (Screen::Hub, _) => {
                self.app.frame(gone.as_nanos() as u64);
                let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
                self.eye.about(&self.app.world, &p, dt);
                let v = self.eye.view;
                let mut b = self.scape.hear(&self.app.world, Listener::looking(v.eye, v.target));
                let from = b.from;
                b.cmds.extend(self.chime.hear(&self.app.world, &p, dt).into_iter().map(|c| (from, c)));
                self.player.play(b);
                self.steps.look(&mut self.app.world);
                self.draw(&v, shapes);
            }
            _ => {}
        }
    }

    /// The hands' ways are the picture's; the game's are the field's.
    fn play_on(&mut self, h: Hands) {
        let to = |s: [f32; 2]| self.eye.on_field(s[0], s[1]);
        let pad = Pad { go: to(h.left), aim: to(h.right), run: h.run, buttons: h.buttons, ..Default::default() };
        if pad != self.sent {
            // (As an order, not by hand: tapes write it down.)
            let e = self.seat.to_bits();
            match self.app.apply(&serde_json::json!({"cmd": "set", "entity": e, "component": "Pad", "value": pad})) {
                Ok(_) => self.sent = pad,
                Err(e) => eprintln!("[margins] {e}"),
            }
        }
    }

    /// A catch once more, if it is time for it: the game stands still. False: there is none (any longer).
    fn again(&mut self, dt: f32) -> bool {
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return false };
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        let fresh = hands.buttons & !self.held;
        self.held = hands.buttons;
        if self.replay.begins(&self.app.world, &p) {
            let mut b = self.scape.silence();
            b.cmds.push((b.from, Chime::ring(&self.chime.tick, 0.25)));
            self.player.play(b);
        } else if !self.replay.on() {
            return false;
        }
        let Some(view) = self.replay.show(&mut self.app.world, dt, fresh & (A | SNAP | JUMP | AGAIN) != 0) else {
            // (What got on with it asks for nothing else.)
            self.keys.seen();
            self.pad.seen();
            self.scape.forget();
            return false;
        };
        self.keys.seen();
        self.pad.seen();
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else { return true };
        let shapes = self.ui.replay(&self.app.world, &p, &self.replay, (size.width as f32, size.height as f32), dt);
        self.draw(&view, shapes);
        true
    }

    /// The picture of a frame.
    fn draw(&mut self, view: &View, shapes: Vec<UiShape>) {
        let (Some(r), Some(size)) = (self.renderer.as_mut(), self.window.as_ref().map(|w| w.inner_size())) else { return };
        self.ui.crew.take(r, false);
        r.shapes = shapes;
        r.insets = std::mem::take(&mut self.ui.insets);
        let world = if self.menu.at == Screen::Versus && let Some(f) = &mut self.front { &mut f.world } else { &mut self.app.world };
        if r.render(world, view).is_none() {
            r.resize(size.width, size.height);
        }
        r.wait_turn();
    }

    fn tick(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let gone = (now - self.last).min(Duration::from_millis(100));
        self.last = now;
        let dt = gone.as_secs_f32();
        let mut asks = Vec::new();
        if self.pad.look(&mut asks) {
            self.ui.keys = false;
        }
        for a in asks {
            self.ask(el, a);
        }
        if self.menu.at != Screen::Field {
            return self.front(gone);
        }
        if !self.paused && self.again(dt) {
            return;
        }
        if !self.paused {
            let mut hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
            hands.buttons |= self.clicked;
            self.play_on(hands);
            self.app.frame(gone.as_nanos() as u64);
            // What was tapped stays down until a step of the game has read it.
            let tick = self.app.world.resource::<Time>().tick;
            if tick != self.tick {
                self.tick = tick;
                self.keys.seen();
                self.pad.seen();
                self.clicked = 0;
            }
        }
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        // The match is over, and its score has been seen.
        if p.drill == MATCH && p.over != 0 && p.clock > margins::play::after(&p) - 0.3 && !self.paused {
            return self.leave();
        }
        let still = if self.paused { 0.0 } else { dt };
        self.eye.follow(&self.app.world, &p, still);
        if !self.paused {
            self.replay.watch(&self.app.world, &p, dt);
            let steps = self.steps.look(&mut self.app.world);
            let v = &self.eye.view;
            let mut b = self.scape.hear(&self.app.world, Listener::looking(v.eye, v.target));
            let from = b.from;
            b.cmds.extend(self.chime.hear(&self.app.world, &p, dt).into_iter().map(|c| (from, c)));
            b.cmds.extend(self.chime.steps(&steps, p.human).into_iter().map(|c| (from, c)));
            self.player.play(b);
            let jolt = self.app.world.get::<Athlete>(Entity { index: p.human[0], generation: p.human[1] }).map_or(0.0, |a| a.jolt);
            if jolt > self.jolt + 0.6 {
                self.pad.knock((jolt / 5.0).min(1.0));
            }
            self.jolt = jolt;
        }
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else { return };
        if size.width == 0 || size.height == 0 {
            // Put away: nothing to draw on.
            std::thread::sleep(Duration::from_millis(30));
            return;
        }
        let shapes = self.ui.draw(&self.app.world, &p, &self.eye, (size.width as f32, size.height as f32), still, self.paused);
        let view = self.eye.view;
        self.draw(&view, shapes);
    }
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.init(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Focused(false) => {
                self.keys.let_go();
                if !self.paused && self.menu.at == Screen::Field {
                    self.ask(el, Ask::Pause);
                }
            }
            WindowEvent::Resized(s) => {
                if let Some(r) = self.renderer.as_mut().filter(|_| s.width > 0 && s.height > 0) {
                    r.resize(s.width, s.height);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.ui.mouse = Some([position.x as f32, position.y as f32]);
                if let Some(w) = &self.window {
                    let on = if self.menu.at == Screen::Field { self.ui.over() } else { self.menu.under(self.ui.mouse).is_some() };
                    w.set_cursor(if on { CursorIcon::Pointer } else { CursorIcon::Default });
                }
            }
            WindowEvent::CursorLeft { .. } => self.ui.mouse = None,
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.menu.at != Screen::Field => {
                if let Some(a) = self.menu.under(self.ui.mouse) {
                    self.does(a);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.ui.over() => self.clicked |= AUTO,
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    self.ui.keys |= down;
                    if let Some(a) = self.keys.key(k, down, event.repeat) {
                        self.ask(el, a);
                    }
                }
            }
            WindowEvent::RedrawRequested => self.tick(el),
            _ => {}
        }
    }
}
