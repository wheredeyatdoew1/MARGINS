//! The game in its window.

use crate::light::Hour;
use crate::screens::Screens;
use crate::bench::{Bench, Does};
use crate::lens::Taken;
use crate::sounds::{Sounds, Where};
use crate::aura::Aura;
use crate::duel::Duel;
use crate::menu::{Act, Menu, Screen};
use crate::settings::{self, Is, Settings};
use crate::night::Night;
use crate::office::{Do, Event, Hand, Office};
use crate::pause::{self, Pause};
use crate::pilot::Sitter;
use crate::replay::Replay;
use crate::bay::{Bay, Shot, Told, Visit};
use crate::cockpit::Cockpit;
use crate::show::{Facts, High, Kind, Next, Page, Show, Sting, Wants};
use crate::steps::Steps;
use crate::eye::{Cam, Eye};
use crate::kit::{self, Out as Shapes, Wipe};
use crate::load::Load;
use crate::logbook::{self, At, Teller};
use crate::pads::{Ask, Controller, Hands, Keys};
use crate::theater::Theater;
use crate::ui::Ui;
use margins::league::book::Book;
use margins::league::closet;
use margins::league::record::End;
use margins::league::people::Uid;
use margins::play::{MATCH, Play};
use margins::{A, AGAIN, AUTO, Athlete, BOOM, LOW, Pad, SNAP, Y};
use glam::Vec3;
use russet_audio::out::Player;
use russet_audio::{Listener, Out};
use russet_core::App;
use russet_core::app::LoopConfig;
use russet_core::components::Time;
use russet_core::scene::Scene;
use russet_ecs::Entity;
use russet_render::swapchain::{Swapchain, required_extensions};
use russet_render::{GpuOptions, Renderer, View};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{CursorGrabMode, CursorIcon, Fullscreen, Window, WindowId};

/// How far the view turns for a step of the mouse (radians), and how much quicker each notch makes it.
const TURNS: f32 = 0.0021;
const NOTCH: f32 = 1.16;

/// A scene on its way, made beside the window's own thread.
type Coming = Receiver<Result<App, String>>;

/// What happens once nothing of the old screen is seen any longer.
#[derive(Clone, Copy)]
enum Then {
    Does(Act),
    /// Something in the franchise.
    Office(Do),
    Leaves,
    /// Out of this game and into another one that is on.
    Switch(u32),
    /// Out of the playbooks.
    Shelves,
}

/// From where there is only sky: quick to draw, for screens that hide the field.
const SKY: View = View { eye: Vec3::new(0.0, 30.0, 0.0), target: Vec3::new(1.0, 90.0, 0.0), fov_y_deg: 20.0, near: 0.2, far: 100.0 };

struct Game {
    app: App,
    seat: Entity,
    // (Before the window: it draws on it.)
    renderer: Option<Renderer>,
    window: Option<Window>,
    eye: Eye,
    ui: Ui,
    menu: Menu,
    /// A play of another game, for a cutaway: when it was asked for, and how long it has been on.
    cut: crate::recap::Recap,
    /// The picture is of another field than the game's ([`Self::elsewhere`]).
    away: bool,
    /// (And one where nobody plays.)
    quiet: bool,
    cut_at: Option<Instant>,
    cut_for: f32,
    office: Office,
    studio: crate::studio::Studio,
    /// For which club the playbooks are open, if it is one of the franchise's.
    books_of: Option<u8>,
    /// CTRL is held.
    ctrl: bool,
    /// The game of a league that is on the field.
    night: Option<Night>,
    /// How many of its plays the league knows of.
    reported: usize,
    /// The picture of the mouse where it turns something.
    turner: Option<Option<winit::window::CustomCursor>>,
    kept_at: Instant,
    /// What is behind the menu.
    aura: Aura,
    /// What a small picture of the field shows through ([`crate::show::glass`]).
    pane: Option<u32>,
    bench: Bench,
    calls: crate::calls::Calls,
    /// What was held when a play was picked: the game hears of it once it has been let go.
    mute: u32,
    /// The way from one screen to the next, and what is on the other side of it.
    wipe: Wipe,
    then: Option<Then>,
    /// What stands on the versus screen: it is made while the menu shows already.
    duel: Duel,
    standing: f32,
    /// The next match, on its way.
    next: Option<Coming>,
    /// What waits until everything is there.
    load: Option<Load>,
    loads: usize,
    /// The match before (what the graphics card was given stays until the next one's is there).
    old: Option<App>,
    /// What the stadium's own screens show.
    screens: Screens,
    frame: Instant,
    scenes: PathBuf,
    seed: Option<u64>,
    keys: Keys,
    pad: Controller,
    sent: Pad,
    /// Pressed on the screen since the game last looked.
    clicked: u32,
    tick: u64,
    /// The mouse is the camera's: how far it has moved since the last frame, and how quickly that turns it.
    holds: bool,
    moved: [f32; 2],
    /// Their page, and which change of them is seen to already ([`settings::turn`]).
    settings: Settings,
    fits: Option<u32>,
    rate: settings::Rate,
    focused: bool,
    paused: bool,
    /// What there is to press meanwhile, and what time of day it is in this match.
    pause: Pause,
    /// What time it is over the field, and when the game kicked off (hours).
    hour: Option<[f32; 2]>,
    /// The person holds down what shows the play art.
    reads: bool,
    last: Instant,
    player: Player,
    sounds: Sounds,
    steps: Steps,
    replay: Replay,
    /// What stands there between the plays, and which of it has been.
    show: Option<Show>,
    /// Where the pilots sit; the play after which that was last thought about, and the one after which it was last seen.
    bay: Bay,
    /// What stands before whoever looks out of a head.
    cockpit: Cockpit,
    visited: [u32; 2],
    /// Who was asked in this match, and all that was said there: nobody hears the same twice.
    heard: (Vec<String>, Vec<String>),
    opened: bool,
    closed: bool,
    quarter: u32,
    /// The best plays so far, and the last one that was looked at for that.
    highs: Vec<High>,
    kept: u32,
    haste: u32,
    /// What crosses the picture, and what is behind it then.
    sting: Sting,
    cuts: Option<Next>,
    /// A match that no league writes down, and who is who in it.
    book: Book,
    strangers: [Vec<Uid>; 2],
    /// Which plays it shows, the camera of whoever plays and of whoever watches, and which of the two sits here now.
    takes: u8,
    cams: [Cam; 2],
    seated: Option<bool>,
    /// What was pressed a frame ago.
    held: u32,
    /// ENTER is down ([`Game::forward`]).
    enter: bool,
    /// How hard the person's player was hit, a frame ago.
    jolt: f32,
    error: Option<String>,
    /// What is written down, and the page of the evening before if that one ended badly.
    log: Teller,
    fell: Option<PathBuf>,
    /// What is to go wrong, to try the log, counted from when.
    fault: (u32, Instant),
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
fn stage(scenes: &Path, clubs: [u32; 2], eleven: bool, seed: u64, hour: Option<f32>, set: impl FnOnce(&mut Play)) -> Result<App, String> {
    stage_of(scenes, &margins::stage::field(scenes, clubs)?, clubs, eleven, seed, hour.unwrap_or_else(|| Hour::of(seed as u32).begins()), set).map(|mut app| {
        // (Their numbers and signs: the first match may be here before those are read.)
        margins::unit::reads(scenes);
        crate::sideline::come(&mut app.world, None);
        app
    })
}

/// The same with whoever stands in this text, in their stadium.
fn stage_of(scenes: &Path, text: &str, clubs: [u32; 2], eleven: bool, seed: u64, hour: f32, set: impl FnOnce(&mut Play)) -> Result<App, String> {
    let mut scene = Scene::load_text(&scenes.join("field.ron").to_string_lossy(), text)?;
    scene.seed = seed;
    eprintln!("[margins] seed {seed}");
    let mut app = App::from_scene(scene)?;
    let (seat, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)).ok_or("field.ron: nothing in it has a Play")?;
    (p.clubs, p.eleven) = (clubs, eleven as u32);
    set(&mut p);
    app.world.insert(seat, p);
    crate::bowl::rise(&mut app, clubs);
    // (Whoever practises does so by day.)
    crate::light::falls(&mut app.world, if p.drill == MATCH { hour } else { Hour::Day.begins() });
    Ok(app)
}

/// [`stage`], while something else is on the screen.
fn staged(scenes: &Path, clubs: [u32; 2], eleven: bool, seed: u64, hour: Option<f32>, set: impl FnOnce(&mut Play) + Send + 'static) -> Coming {
    let (to, coming) = channel();
    let scenes = scenes.to_path_buf();
    std::thread::spawn(move || drop(to.send(stage(&scenes, clubs, eleven, seed, hour, set))));
    coming
}

fn chance() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64 % 1_000_000)
}

/// Opens it: at the menu, or in a drill (`Some`: which, and on which side of the ball).
pub fn open(drill: Option<(u32, u32)>, seed: Option<u64>, fault: u32) -> Result<(), String> {
    margins::plug_in();
    settings::load();
    // (Whoever plays without a league gets clubs nobody has seen before.)
    margins::brand::deals(chance());
    let own = margins::books::load();
    margins::books::takes(&own);
    let fell = logbook::open();
    let path = field()?;
    let scenes = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let next = staged(&scenes, margins::stage::FIRST, false, seed.unwrap_or_else(chance), None, move |p| match drill {
        Some((drill, side)) => (p.drill, p.side, p.opens) = (drill, side, 2),
        // (Behind the menu a match plays by itself.)
        None => (p.drill, p.auto) = (MATCH, 1),
    });
    let mut ui = Ui::new();
    ui.crew.bring(margins::stage::FIRST);
    // (The figures on the units, once for all of them.)
    let tex = scenes.clone();
    std::thread::spawn(move || margins::unit::reads(&tex));
    std::thread::spawn(crate::bowl::ready);
    let mut g = Game {
        app: App::new(LoopConfig::from_hz(120, 60, 8)),
        seat: Entity { index: 0, generation: u32::MAX },
        renderer: None,
        window: None,
        eye: Eye::new(),
        ui,
        bench: Bench::default(),
        calls: Default::default(),
        mute: 0,
        wipe: Wipe::default(),
        then: None,
        menu: Menu::new(if drill.is_some() { Screen::Field } else { Screen::Hub }),
        duel: Duel::default(),
        standing: 0.0,
        away: false, quiet: false,
        cut: Default::default(), cut_at: None, cut_for: 0.0,
        office: { let mut o = Office::new(); o.scenes = scenes.clone(); o },
        studio: Default::default(),
        books_of: None,
        ctrl: false,
        night: None,
        reported: 0,
        turner: None,
        kept_at: Instant::now(),
        aura: Aura::new(chance() as usize % 100_003),
        pane: None,
        next: Some(next),
        load: Some(Load::new(None, 0.9, chance() as usize)),
        loads: chance() as usize,
        old: None,
        screens: Screens::default(),
        frame: Instant::now(),
        scenes,
        seed,
        keys: Keys::default(),
        pad: Controller::new(),
        sent: Pad::default(),
        clicked: 0,
        tick: 0,
        holds: false,
        moved: [0.0; 2],
        settings: Settings::default(),
        fits: None,
        rate: settings::Rate::default(),
        focused: true,
        paused: false,
        pause: Pause::default(),
        hour: None,
        reads: false,
        last: Instant::now(),
        player: Player::start(Out::Headphones, settings::part(Is::Loud)),
        sounds: Sounds::new(),
        steps: Steps::new(),
        replay: Replay::default(),
        show: None,
        bay: Bay::default(),
        cockpit: Cockpit::default(),
        visited: [0; 2],
        heard: Default::default(),
        opened: false,
        closed: false,
        quarter: 1,
        highs: Vec::new(),
        kept: 0,
        haste: std::env::var("MARGINS_HASTE").ok().and_then(|s| s.parse().ok()).unwrap_or(0),
        sting: Sting::default(),
        cuts: None,
        book: Book::new(),
        strangers: [1u32, 2].map(|c| (0..64).map(|k| 1000 * c + k).collect()),
        takes: 0,
        cams: [Is::Plays, Is::Watches].map(|i| Cam::ALL[settings::of(i) as usize & 3]),
        seated: None,
        held: 0,
        enter: false,
        jolt: 0.0,
        error: None,
        log: Teller::default(),
        fell: None,
        fault: (fault, Instant::now()),
    };
    g.menu.book = own.quick;
    // (What isn't there yet has a loading screen, so a choice in the menu goes through at once.)
    g.menu.scene = seed.unwrap_or_else(chance);
    g.menu.ready = true;
    if let Some(f) = fell.and_then(|p| logbook::report(Some(&p))) {
        g.menu.news = Some(("THE GAME CRASHED LAST TIME", "OPEN THE BUG REPORT"));
        g.fell = Some(f);
    }
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    el.set_control_flow(ControlFlow::Poll);
    el.run_app(&mut g).map_err(|e| e.to_string())?;
    crate::dlss::over();
    if let Some(e) = &g.error {
        logbook::note(format!("stopped: {e}"));
    }
    g.office.save();
    g.office.done();
    logbook::close();
    g.error.take().map_or(Ok(()), Err)
}

impl Game {
    fn init(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let attrs = Window::default_attributes().with_title("MARGINS").with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let window = el.create_window(attrs).map_err(|e| e.to_string())?;
        let dh = window.display_handle().map_err(|e| e.to_string())?.as_raw();
        let wh = window.window_handle().map_err(|e| e.to_string())?.as_raw();
        let pipelines = russet_core::cache::folder().map(|f| f.with_file_name("pipelines"));
        let gpu = crate::dlss::gpu(GpuOptions { surface_extensions: required_extensions(dh)?, validation: false, prefer: None, pipelines, nvidia: None })?;
        let (size, pacing) = (window.inner_size(), settings::pacing());
        let sc = Swapchain::new(&gpu, dh, wh, size.width, size.height, pacing.vsync)?;
        let mut r = Renderer::windowed(gpu, sc, 4);
        r.set_pacing(pacing);
        // (Before anything is compiled, so that it is compiled once.)
        kit::hand_over(&mut r, true);
        r.pacer.refresh = window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).filter(|r| *r > 0).map(|r| Duration::from_secs_f64(1000.0 / r as f64));
        eprintln!("[margins] {} ({})", r.gpu.name, r.gpu.driver);
        logbook::note(format!("{} ({}), {} x {}, {} Hz", r.gpu.name, r.gpu.driver, size.width, size.height, r.pacer.refresh.map_or(0.0, |t| 1.0 / t.as_secs_f64()).round()));
        (self.renderer, self.window, self.last) = (Some(r), Some(window), Instant::now());
        Ok(())
    }

    fn ask(&mut self, el: &ActiveEventLoop, a: Ask) {
        if !matches!(a, Ask::Look(_) | Ask::Log) {
            crate::sounds::click();
        }
        if self.settings.open {
            match a {
                Ask::Pause | Ask::Quit | Ask::Set => return self.settings.shut(),
                Ask::Sound | Ask::Full | Ask::Look(_) | Ask::Log => {}
                _ => return,
            }
        }
        match a {
            // (In front of the menu, or of a game that waits.)
            Ask::Set => {
                if self.then.is_none() && self.load.as_ref().is_none_or(|l| l.over()) && (self.menu.at == Screen::Hub || self.menu.at == Screen::Field && self.paused && !self.bench.open) {
                    let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
                    self.sets(hands);
                }
            }
            // (Escape is the way back from the versus screen; the menu has nothing behind it.)
            Ask::Pause if self.load.as_ref().is_some_and(|l| !l.over()) => {}
            // (Out of the theater, on with the game.)
            Ask::Pause if self.replay.theater.is_some() => {
                self.replay.end(&mut self.app.world);
                self.wipe = Wipe::opens();
            }
            Ask::Pause if self.menu.at == Screen::Office => self.officed(Do::Back),
            Ask::Pause if self.menu.at == Screen::Books => self.booked(crate::studio::Do::Back),
            Ask::Pause if self.menu.at != Screen::Field => self.does(Act::Back),
            Ask::Pause | Ask::Bench if self.bench.open => {
                self.bench.shut();
                self.wipe = Wipe::opens();
                self.keys.seen();
                self.pad.seen();
            }
            Ask::Pause if self.calls.open && !self.paused => self.called(crate::calls::Does::Leave),
            Ask::Calls => {
                if self.menu.at == Screen::Field && !self.paused && !self.bench.open && !self.replay.on() && let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
                    let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
                    self.calls.names = self.ui.called(&self.app.world);
                    self.calls.turn(&p, hands);
                }
            }
            // (Not over a replay, and only where there is a club to look after.)
            Ask::Bench if self.menu.at == Screen::Field && !self.paused && !self.replay.on() && self.app.world.get::<Play>(self.seat).is_some_and(|p| p.drill == MATCH) => {
                self.bench.show();
                self.keys.seen();
                self.pad.seen();
            }
            Ask::Bench => {}
            Ask::Pause => {
                self.paused = !self.paused;
                logbook::note(if self.paused { "paused" } else { "goes on" });
                // (What was pressed meanwhile was not meant for the game.)
                self.keys.seen();
                self.pad.seen();
                self.pause = Pause::shows(if self.ui.keys { self.keys.hands() } else { self.pad.hands() });
            }
            Ask::Hints if self.replay.theater.is_some() => self.replay.theater.iter_mut().for_each(|t| t.bare = !t.bare),
            Ask::Hints => settings::choose(Is::Hints, 1 - settings::of(Is::Hints)),
            Ask::Sound => {
                settings::choose(Is::Sound, 1 - settings::of(Is::Sound));
                self.ui.say(if settings::on(Is::Sound) { "SOUND ON" } else { "SOUND OFF" });
            }
            Ask::Full => settings::choose(Is::Full, 1 - settings::of(Is::Full)),
            // (Only from the pause, so that no stray key ends a game: to the menu, and from there out.)
            // (In a replay C and V belong to it.)
            Ask::View if self.menu.at == Screen::Field && !self.paused => {
                if self.replay.on() {
                    self.replay.swap();
                } else {
                    self.looks_on();
                    self.ui.say(self.eye.cam.name());
                }
            }
            Ask::Theater if self.replay.on() && self.replay.theater.is_none() => self.curtain(),
            Ask::View | Ask::Theater => {}
            Ask::Look(by) => {
                settings::choose(Is::Mouse, settings::of(Is::Mouse) + by);
                self.ui.say(format!("MOUSE {:+}", settings::of(Is::Mouse)));
            }
            Ask::Log => self.report(),
            Ask::Quit if self.menu.at == Screen::Hub => el.exit(),
            Ask::Quit if self.paused => self.home(),
            Ask::Quit => {}
        }
    }

    /// The settings, over whatever is there: about the time of day it is, if it is a match.
    fn sets(&mut self, hands: Hands) {
        let over = self.menu.at == Screen::Field;
        if let Some(h) = self.hour.filter(|_| over) {
            settings::at_hour(Hour::at(h[0]) as usize);
        }
        self.settings.show(over, hands);
    }

    /// Something chosen while it waits.
    fn paused(&mut self, el: &ActiveEventLoop, d: pause::Does) {
        crate::sounds::click();
        if !self.pause.takes(d) {
            return;
        }
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        match d {
            pause::Does::Row(_) => {}
            pause::Does::Resume => self.ask(el, Ask::Pause),
            pause::Does::Players => self.bench.show(),
            pause::Does::Camera(by) => (0..if by < 0 { Cam::ALL.len() - 1 } else { 1 }).for_each(|_| self.looks_on()),
            pause::Does::Auto => {
                if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
                    self.orders(Play { auto: 1 - p.auto.min(1), button: 0, held: 0.0, ..p });
                }
            }
            pause::Does::TimeOut => {
                self.ask(el, Ask::Pause);
                self.clicked |= margins::TIME_OUT;
            }
            pause::Does::Settings => self.sets(hands),
            pause::Does::Keys => {
                self.sets(hands);
                self.settings.keys();
            }
            pause::Does::Sims | pause::Does::Back => {}
            pause::Does::Sim(to) => {
                self.ask(el, Ask::Pause);
                self.far(to);
            }
            pause::Does::Report => self.report(),
            pause::Does::Others => {}
            pause::Does::Switch(id) => {
                if self.then.is_none() {
                    (self.wipe, self.then) = (Wipe::over("LIVE"), Some(Then::Switch(id)));
                }
            }
            pause::Does::Leave => self.home(),
        }
    }

    /// Another camera, for whoever sits here now, and for the next game.
    fn looks_on(&mut self) {
        let cam = self.eye.cam.next();
        self.eye.swap(cam);
        if let Some(auto) = self.seated {
            self.cams[auto as usize] = cam;
            // (It is the one the next game begins from, too.)
            settings::choose(if auto { Is::Watches } else { Is::Plays }, cam as i32);
        }
        logbook::note(format!("camera: {}", cam.name()));
    }

    /// The log as one file to send: of the evening before if that one ended badly and this is still the menu, else of
    /// this one, marked where it is now.
    fn report(&mut self) {
        let old = self.fell.take().filter(|_| self.menu.at != Screen::Field);
        self.menu.news = Some(("BUG REPORT SAVED", "SAVE ANOTHER ONE"));
        if old.is_none() {
            logbook::note("MARKED by whoever plays");
        }
        // (In the middle of a play nothing gets in front of it. Beside the game: a long match takes a moment.)
        let shows = self.menu.at != Screen::Field || self.paused;
        std::thread::spawn(move || {
            if let Some(f) = old.or_else(|| logbook::report(None)).filter(|_| shows) {
                logbook::show(&f);
            }
        });
        self.ui.say("BUG REPORT SAVED");
    }

    /// The game goes on by what has gone by.
    fn run(&mut self, gone: Duration) {
        if self.fault.0 != 0 && self.fault.1.elapsed().as_secs() >= 10 {
            logbook::fault(std::mem::take(&mut self.fault.0));
        }
        let ns = gone.as_nanos() as u64;
        logbook::at(At::Game);
        self.log.goes(&self.app, ns);
        self.app.frame(ns);
        // (MARGINS_HASTE: so many more moments for each picture, to see all of a match soon.)
        for _ in 0..self.haste {
            self.app.frame(ns);
            if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
                self.replay.watch(&self.app.world, &p);
                self.book.look(&self.app.world, &p, &self.strangers);
                if self.replay.ready(&self.app.world, &p) || p.phase == margins::play::OVER && p.clock > 3.0 {
                    break;
                }
            }
        }
        if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
            self.log.look(&self.app, &p);
            if let Some(n) = &mut self.night {
                n.look(&self.app.world, &p, self.office.l.as_ref());
            } else {
                self.book.look(&self.app.world, &p, &self.strangers);
            }
        }
        logbook::at(At::Camera);
    }

    /// Something chosen in a menu. What leads to another screen waits until this one is covered.
    fn does(&mut self, a: Act) {
        if self.then.is_some() {
            return;
        }
        crate::sounds::click();
        if let Some(word) = self.menu.leads(a) {
            (self.wipe, self.then) = (Wipe::over(word), Some(Then::Does(a)));
            return;
        }
        if self.menu.sets(a) {
            let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
            self.settings.show(false, hands);
        } else {
            self.menu.act(a);
        }
    }

    /// Sees to everything that has been set since the last time.
    fn fit(&mut self) {
        let now = settings::turn();
        if self.fits == Some(now) {
            return;
        }
        let Some(r) = self.renderer.as_mut() else { return };
        self.fits = Some(now);
        settings::fit(r);
        if r.pacer.want != settings::pacing() {
            r.set_pacing(settings::pacing());
        }
        if let Some(w) = &self.window && w.fullscreen().is_some() != settings::on(Is::Full) {
            w.set_fullscreen(settings::on(Is::Full).then_some(Fullscreen::Borderless(None)));
        }
        self.loud();
        self.player.out(if settings::on(Is::Ears) { Out::Headphones } else { Out::Speakers });
        (self.sounds.air_by, self.sounds.steps_by) = (settings::part(Is::Air), settings::part(Is::Steps));
        (self.sounds.hits_by, self.sounds.room_by, self.sounds.clicks_by) = (settings::part(Is::Hits), settings::part(Is::Rooms), settings::part(Is::Clicks));
        // The camera whoever sits there has now, if it is another one.
        let cams = [Is::Plays, Is::Watches].map(|i| Cam::ALL[settings::of(i) as usize & 3]);
        if cams != self.cams {
            self.cams = cams;
            if let Some(auto) = self.seated.filter(|a| cams[*a as usize] != self.eye.cam) {
                self.eye.swap(cams[auto as usize]);
            }
        }
        // (While the settings are about another time of day, that is what there is to see.)
        if let Some(h) = self.hour {
            let own = Hour::ALL[settings::hour()];
            let sees = if self.settings.open && self.settings.over && own != Hour::at(h[0]) { own.begins() } else { h[0] };
            crate::light::falls(&mut self.app.world, sees);
        }
    }

    /// The sun and the moon go on with the clock: that of a live league, or how much of this game has been played.
    fn sun_moves(&mut self, dt: f32) {
        let Some([is, kicked]) = self.hour.filter(|_| self.menu.at == Screen::Field && !self.settings.open) else { return };
        let Some(p) = self.app.world.get::<Play>(self.seat).copied().filter(|p| p.drill == MATCH) else { return };
        let real = self.night.as_ref().and_then(|n| {
            let l = self.office.l.as_ref().filter(|l| l.is_live() && l.rule.time == 0)?;
            l.on_air(n.f.game).map(|_| (l.live.now / 3600.0) as f32)
        });
        let goal = real.unwrap_or_else(|| crate::light::during(kicked, p.quarter, p.left, p.long));
        // (Plays that are skipped are gone at once; anything less is caught up with unseen.)
        let to = if (goal - is).abs() > 0.2 { goal } else { is + (goal - is) * (0.5 * dt).min(1.0) };
        if (to - is).abs() > 1e-5 {
            self.hour = Some([to, kicked]);
            crate::light::falls(&mut self.app.world, to);
        }
    }

    fn loud(&self) {
        let heard = settings::on(Is::Sound) && (self.focused || settings::on(Is::Behind));
        self.player.volume(if heard { settings::part(Is::Loud) } else { 0.0 });
    }

    /// What the hands do on the page of the settings; and what it looks like.
    fn set(&mut self, size: (f32, f32), dt: f32) -> Shapes {
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        self.moved = [0.0; 2];
        for d in self.settings.asks(hands) {
            crate::sounds::click();
            self.settings.act(d);
        }
        let mut out = Vec::new();
        let hot = self.settings.under(self.ui.mouse);
        self.settings.draw(&mut out, size, hot, self.ui.keys, dt);
        out
    }

    /// The settings over a game that waits: whatever is changed shows beside them.
    fn show_settings(&mut self, dt: f32) {
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let shapes = self.set((size.width as f32, size.height as f32), dt);
        self.ui.insets.clear();
        if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
            self.eye.follow(&self.app.world, &p, 0.0);
        }
        let view = self.eye.view;
        self.draw(&view, shapes);
    }

    // ---- Franchise mode ----
    /// Something chosen in the franchise. What leads to another screen waits until this one is covered.
    fn officed(&mut self, d: Do) {
        if self.then.is_some() {
            return;
        }
        crate::sounds::click();
        if let Some(word) = self.office.leads(d) {
            (self.wipe, self.then) = (Wipe::over(word), Some(Then::Office(d)));
            return;
        }
        self.office_does(d);
    }

    fn office_does(&mut self, d: Do) {
        match self.office.act(d) {
            Event::Nothing => {}
            Event::Quit => self.menu.show(Screen::Hub),
            Event::Match { game, plays, from } => self.league_night(game, plays, from),
            Event::Books(c) => {
                let Some(l) = &self.office.l else { return };
                let now = margins::books::book(l.book(c)).name.to_string();
                self.studio.opens(Some((margins::stage::CLUBS[c as usize % margins::stage::CLUBS.len()].name.to_uppercase(), now)));
                self.books_of = Some(c);
                self.menu.show(Screen::Books);
            }
        }
    }

    /// A game of the league, on the field: with those who play for the clubs now, in their own units.
    fn league_night(&mut self, game: u32, plays: Option<u32>, from: Option<(margins::league::sim::From, Vec<margins::league::record::Snap>)>) {
        let Some(f) = self.office.l.as_ref().and_then(|l| margins::league::fixture::Fixture::new(l, game)) else {
            self.office.say("ONE OF THE TEAMS DOESN'T HAVE ENOUGH PLAYERS");
            return;
        };
        // (By which rules: whether a person plays from the start, and what the coaches do for them.)
        let rule = self.office.l.as_ref().map_or_else(Default::default, |l| l.rule);
        let auto = plays.is_none() || rule.hands != closet::PLAYS;
        let coached = if rule.subs == closet::COACHES { margins::play::SUBS } else { 0 } | if rule.outs == closet::COACHES { margins::play::TIMES } else { 0 };
        logbook::note(format!("a game of the league: {game}, {}, {rule:?}", if plays.is_some() { "played" } else { "watched" }));
        let hour = self.office.l.as_ref().map_or(Hour::of(game).begins(), |l| crate::light::kickoff(l, game));
        let long = f.long;
        let mut night = Night::new(f.clone());
        // (With another clock the same minutes are worth more or fewer plays than where nobody watches.)
        let usual = self.office.l.as_ref().map_or(300.0, |l| l.rules.minutes as f32 * 60.0);
        let begins = from.map(|(f, snaps)| {
            let n = snaps.len() as u32;
            let f = margins::league::sim::From { left: f.left * long / usual.max(1.0), ..f };
            night.joins(snaps, f.quarter);
            (f, n)
        });
        self.takes = rule.replays;
        self.cams = [Cam::Behind, Cam::Broadcast];
        if let Some(c) = (rule.view as usize).checked_sub(1).and_then(|k| Cam::ALL.get(k)) {
            self.cams[auto as usize] = *c;
        }
        self.ui.crew.seat(f.who.iter().flatten().map(Sitter::of).collect());
        (self.ui.crew.names, self.ui.crew.full) = (night.names(), night.full());
        self.ui.watches = plays.is_none();
        (self.ui.channel, self.ui.records) = self.office.l.as_ref().map_or_else(Default::default, |l| shown_by(l, game));
        self.reported = night.book.snaps.len();
        self.night = Some(night);
        let (clubs, books) = (f.clubs, f.books);
        let (seed, scenes) = (self.seed.unwrap_or_else(chance), self.scenes.clone());
        let (to, coming) = channel();
        std::thread::spawn(move || {
            let made = f.text(&scenes).and_then(|t| stage_of(&scenes, &t, clubs, true, seed, hour, |p| {
                (p.drill, p.auto, p.mine, p.long, p.coached) = (MATCH, auto as u32, plays.unwrap_or(0), long, coached);
                p.books = books;
                p.winds(rule.pace as u32, 0.0);
                if let Some((f, n)) = begins {
                    margins::ahead::stands(p, &f, n, seed as u32 ^ (game << 12) ^ n);
                }
            })).map(|mut app| {
                let seat = app.world.query_ref::<(Entity, &Play)>().next().map(|x| x.0);
                if let Some(e) = seat {
                    app.world.insert(e, f.cast);
                }
                margins::unit::reads(&scenes);
                crate::sideline::come(&mut app.world, Some(&f));
                app
            });
            drop(to.send(made));
        });
        self.next = Some(coming);
        self.menu.show(Screen::Field);
        self.wait(Some(clubs), 1.2);
    }

    /// A frame of the franchise; behind somebody's own page stands the garage.
    fn show_office(&mut self, gone: Duration) {
        let dt = gone.as_secs_f32();
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        for d in self.office.asks(hands, dt) {
            self.officed(d);
        }
        if self.menu.at != Screen::Office {
            return;
        }
        self.office.step(dt);
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let size = (size.width as f32, size.height as f32);
        if let Some(r) = &mut self.renderer {
            self.office.stage(r, false);
        }
        let mut shapes = self.office.draw(size, self.ui.keys);
        self.ui.insets = self.office.portraits(&mut shapes, &mut self.ui.crew, size, dt);
        self.lift(&mut shapes, size, dt);
        // (A play on a field of its own, behind its page.)
        if let Some(c) = self.office.on_field().filter(|c| c.runs) {
            let mut c = std::mem::take(c);
            self.elsewhere(&mut c, dt, shapes);
            self.office.on_field().into_iter().for_each(|x| std::mem::swap(x, &mut c));
            return;
        }
        // (Or the stadium that is changed there.)
        if self.office.yard.runs() {
            let (view, mut y) = (self.office.yard.sees(size.0 / size.1.max(1.0), self.office.panel_of(size)), std::mem::take(&mut self.office.yard));
            if let (Some(e), Some(k)) = (y.empty.as_mut(), y.kept.as_mut()) {
                self.lends(e, k);
                (self.away, self.quiet) = (true, true);
                self.draw(&view, std::mem::take(&mut shapes));
                (self.away, self.quiet) = (false, false);
                self.lends(e, k);
            }
            self.office.yard = y;
            return;
        }
        self.draw(&SKY, shapes);
    }
    /// The field on the screen and another one change places.
    fn lends(&mut self, e: &mut crate::yard::Empty, k: &mut russet_render::Kept) {
        std::mem::swap(&mut self.app, &mut e.app);
        std::mem::swap(&mut self.seat, &mut e.seat);
        if let Some(r) = &mut self.renderer {
            r.trade(k);
        }
    }

    /// A frame of the playbooks.
    fn show_books(&mut self, gone: Duration) {
        let dt = gone.as_secs_f32();
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        for d in self.studio.asks(hands) {
            self.booked(d);
        }
        self.studio.step(self.ui.mouse, dt);
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let size = (size.width as f32, size.height as f32);
        let mut shapes = self.studio.draw(size);
        self.ui.insets.clear();
        self.lift(&mut shapes, size, dt);
        self.draw(&SKY, shapes);
    }

    /// Something chosen there.
    fn booked(&mut self, d: crate::studio::Do) {
        if self.then.is_some() {
            return;
        }
        crate::sounds::click();
        match self.studio.act(d) {
            crate::studio::Event::Nothing => {}
            crate::studio::Event::Leave => {
                let word = if self.books_of.is_some() { "FRANCHISE" } else { "MARGINS" };
                (self.wipe, self.then) = (Wipe::over(word), Some(Then::Shelves));
            }
            crate::studio::Event::Club(name) => {
                if let Some((c, l)) = self.books_of.zip(self.office.l.as_mut()) {
                    if let Some(k) = l.clubs.iter_mut().find(|k| k.id == c) {
                        k.book = Some(name);
                    }
                    self.office.save();
                }
            }
            crate::studio::Event::Try(d) => {
                let (to, coming) = channel();
                let (scenes, seed) = (self.scenes.clone(), 1000 + self.studio.tries() * 7 + chance() % 1000);
                std::thread::spawn(move || {
                    let made = stage(&scenes, margins::stage::FIRST, true, seed, None, |p| (p.drill, p.auto) = (MATCH, 1));
                    drop(to.send(made.ok().and_then(|mut app| crate::trying::watch(&mut app, d))));
                });
                self.studio.waits(coming);
            }
        }
    }

    /// Nothing of the old screen is seen any longer: on to the next one.
    fn turns_over(&mut self) {
        match self.then.take() {
            Some(Then::Does(a)) => {
                if self.menu.act(a) {
                    self.kick_off();
                }
                if self.menu.at == Screen::Office {
                    self.office.opens();
                }
                if self.menu.at == Screen::Books {
                    self.books_of = None;
                    self.studio.opens(None);
                }
            }
            Some(Then::Office(d)) => self.office_does(d),
            Some(Then::Leaves) => self.leave(),
            Some(Then::Switch(id)) => {
                self.leave();
                if let Some(Event::Match { game, plays, from }) = self.office.switches(id) {
                    self.league_night(game, plays, from);
                }
            }
            Some(Then::Shelves) => {
                self.menu.book = self.studio.kept.quick.clone();
                self.menu.show(if self.books_of.take().is_some() { Screen::Office } else { Screen::Hub });
            }
            None => {}
        }
    }

    /// What is written down of the match, and who is who in it.
    fn written(&self) -> (&[margins::league::record::Snap], &[Vec<margins::league::people::Uid>; 2]) {
        match &self.night {
            Some(n) => (&n.book.snaps, n.who()),
            None => (&self.book.snaps, &self.strangers),
        }
    }

    /// A game of a league with a clock of its own: the others go on, and the league knows how this one stands.
    fn lives(&mut self, dt: f32) {
        // (MARGINS_CUT: a large play out of a league of its own comes into any match, to see it soon.)
        if self.night.is_none() && self.cut_at.is_none() && self.menu.at == Screen::Field && std::env::var_os("MARGINS_CUT").is_some() {
            let mut l = margins::league::League::found(7);
            (0..3).for_each(|_| drop(l.advance_week()));
            let id = l.games.iter().find(|g| g.week == l.week).map_or(0, |g| g.id);
            l.simulate(id, None);
            let all = l.game(id).and_then(|g| g.played.as_ref()).map_or(Vec::new(), |p| p.snaps.clone());
            if let Some((k, a)) = all.iter().enumerate().filter(|(_, s)| s.weight() >= 3).find_map(|(k, s)| Some((k, crate::recap::Ask::of(&l, id, k, crate::office::tells(&l, s))?))) {
                logbook::note(format!("play {k} of game {id} is played again for a cutaway"));
                (self.cut_at, self.cut_for) = (Some(Instant::now()), 0.0);
                self.cut.asks(a, self.scenes.clone(), false);
            }
        }
        if self.night.is_none() && self.cut.ask.is_some() && !self.cut.runs {
            self.cut.step(dt);
        }
        let Some(n) = &self.night else { return };
        let game = n.f.game;
        if self.office.l.as_ref().is_none_or(|l| l.on_air(game).is_none()) {
            return;
        }
        let many = n.book.snaps.len();
        if many != self.reported {
            if let (Some(p), Some(l)) = (self.app.world.get::<Play>(self.seat), self.office.l.as_mut()) {
                let usual = l.rules.minutes as f32 * 60.0;
                if let Some(f) = margins::ahead::from(p) {
                    l.reports(game, &n.book.snaps, margins::league::sim::From { left: f.left * usual / n.f.long.max(1.0), ..f });
                    self.reported = many;
                }
            }
            // (Once in a while it is kept, should anything happen to the game.)
            if self.kept_at.elapsed() > Duration::from_secs(120) {
                self.kept_at = Instant::now();
                self.office.save();
            }
        }
        for s in self.office.fresh(game) {
            if let Some(l) = &self.office.l {
                self.ui.ticker.hears(l, s.game, &s.snap);
            }
            self.cuts_to(s.game, &s.snap);
        }
        if let Some(l) = &self.office.l {
            self.ui.ticker.look(l, game, dt);
        }
        // (Old news, or nothing that could be played again: the next one may come.)
        if !self.cut.runs {
            self.cut.step(dt);
            if self.cut.ask.is_some() && (self.cut.fails || self.cut.waited() > 240.0) {
                self.cut.ends();
            }
        }
    }

    /// Somebody of a club by their number: which robot that is, and what they are called.
    fn named(&self, p: &Play, side: usize, k: usize) -> Option<(String, String)> {
        crate::show::named(&self.app.world, &self.ui.crew, p, side, k)
    }

    fn facts(&self, p: &Play) -> Facts {
        let (snaps, who) = self.written();
        let over = match self.night.as_ref().and_then(|n| self.office.l.as_ref().and_then(|l| l.game(n.f.game).map(|g| (l, g)))) {
            Some((_, g)) => margins::league::week_name(g.week),
            None => if p.eleven != 0 { "11 ON 11" } else { "7 ON 7" }.into(),
        };
        Facts::of(p, snaps, who, over, |side, k| self.named(p, side, k))
    }

    /// Who is looked at in the bay, and what is said there. False: nobody is to be seen.
    fn visits(&mut self, kind: Kind, p: &Play, f: &Facts) -> bool {
        self.visited = [p.count; 2];
        // (The best of them; each time somebody was asked, the next is a likelier choice.)
        let asked = self.heard.0.clone();
        let fresh = |s: &crate::show::Star| s.worth * 0.5f32.powi(3 * asked.iter().filter(|a| **a == s.robot).count() as i32);
        let best = || f.stars.iter().max_by(|a, b| fresh(a).total_cmp(&fresh(b))).map(|s| Told { robot: s.robot.clone(), name: s.name.clone(), side: s.side, line: s.lines.first().map(|l| (l.0.clone(), l.1.to_string())) });
        let (told, long, first): (Option<Told>, Option<bool>, &[(Shot, f32)]) = match kind {
            Kind::Opening => return false,
            Kind::Quarter(1) => (best(), None, &[(Shot::Rows, 4.6)]),
            Kind::Quarter(_) => (best(), Some(false), &[(Shot::Rows, 3.0)]),
            Kind::Half => (best(), Some(true), &[(Shot::Rows, 4.4), (Shot::Leaves, 5.6)]),
            Kind::Final => {
                // (Whoever decided it.)
                let won = (p.score[1] > p.score[0]) as usize;
                let one = f.stars.iter().filter(|s| s.side == won || p.score[0] == p.score[1]).max_by(|a, b| a.worth.total_cmp(&b.worth));
                (one.map(|s| Told { robot: s.robot.clone(), name: s.name.clone(), side: s.side, line: s.lines.first().map(|l| (l.0.clone(), l.1.to_string())) }).or_else(best), Some(true), &[])
            }
            Kind::Bay => {
                let (snaps, who) = self.written();
                let last = snaps.last().copied();
                let of = |u: Uid| (0..2).find_map(|c| who[c].iter().position(|x| *x == u && u != 0).map(|k| (c, k)));
                // (Those who did it, or those it was done to.)
                let hit = last.filter(|s| s.weight() >= 3).and_then(|s| { let turned = matches!(s.end, End::Picked | End::PickSix | End::Lost); let good = p.count % 3 != 0; let u = match (turned, good) { (true, true) => s.other, (true, false) => if s.end == End::Lost { s.ball } else { s.passer }, _ => s.ball }; of(u).map(|x| (x, good || !turned)) });
                match hit.and_then(|((c, k), good)| self.named(p, c, k).map(|(robot, name)| (Told { robot, name, side: c, line: None }, good))) {
                    Some((t, good)) => (Some(t), None, if good { &[(Shot::Close(true), 4.6)] } else { &[(Shot::Close(false), 4.8)] }),
                    None => (best(), Some(false), &[]),
                }
            }
        };
        if told.is_none() && first.is_empty() {
            return false;
        }
        let robot = told.as_ref().map(|t| t.robot.clone());
        let v = Visit::of(&self.app.world, &self.ui.crew, p, told, long, &self.heard.1);
        if v.star.is_none() && (kind == Kind::Bay || v.words.is_empty() && first.is_empty()) {
            return false;
        }
        if !v.words.is_empty() {
            self.heard.0.extend(robot);
            self.heard.1.extend(v.words.iter().map(|w| w.text.clone()));
        }
        self.bay.begins(v, first);
        !self.bay.over
    }

    /// Whether the pilots are shown before the next play: after something great, or once in a while, when there is time.
    fn drops_in(&mut self, p: &Play) -> bool {
        if p.drill != MATCH || p.over != 0 || p.phase != margins::play::OVER || p.pace() == margins::pace::FAST || self.visited[0] == p.count || !self.bay.made() {
            return false;
        }
        self.visited[0] = p.count;
        let own = p.auto == 0;
        let since = p.count.saturating_sub(self.visited[1]);
        let great = self.written().0.last().is_some_and(|s| s.weight() >= 3);
        let time = !margins::pace::hurries(p) && (p.pace() != margins::pace::FULL || p.runs == 0 || p.waits() - self.replay.clock > 26.0);
        let due = if great { since >= if own { 6 } else { 4 } } else { since >= if own { 16 } else { 9 } };
        time && due && p.left > 20.0
    }

    /// What is to come instead of the next play, if anything is.
    fn due(&self, p: &Play) -> Option<Kind> {
        if p.drill != MATCH {
            return None;
        }
        if !self.opened && p.phase == margins::play::SET && p.count <= 1 {
            return Some(Kind::Opening);
        }
        // (Not before everybody has seen how the last play ended, and has seen it once more.)
        let seen = p.phase == margins::play::SET || p.phase == margins::play::OVER && !self.replay.due(p) && !self.replay.on();
        if !seen {
            None
        } else if p.over != 0 {
            (!self.closed).then_some(Kind::Final)
        } else if p.quarter > self.quarter {
            Some(if p.quarter == 3 { Kind::Half } else { Kind::Quarter(p.quarter - 1) })
        } else {
            None
        }
    }

    /// Whose colours cross the picture.
    fn stings(&mut self, p: &Play, club: Option<u32>, next: Next) {
        let club = club.map(|c| (p.clubs[c.min(1) as usize], margins::brand::hues(p.clubs[c.min(1) as usize] as usize))).map(|(c, h)| (c, [h[0], h[1]]));
        (self.sting, self.cuts) = (Sting::new(club), Some(next));
    }

    /// Changes something about the match, as an order that the log writes down.
    fn orders(&mut self, p: Play) {
        let cmd = serde_json::json!({"cmd": "set", "entity": self.seat.to_bits(), "component": "Play", "value": p});
        match self.app.apply(&cmd) {
            Ok(_) => self.log.tell(&cmd),
            Err(e) => eprintln!("[margins] {e}"),
        }
    }

    /// On with the game, at the next play: nobody has to watch everybody get up a second time. `took`: how long whatever
    /// was shown instead has taken.
    fn goes_on(&mut self, took: f32) {
        let Some(mut p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        if p.over != 0 || p.phase != margins::play::OVER {
            return;
        }
        let gone = if p.pace() == margins::pace::FULL { took.min((p.waits() - 14.0).max(0.0)) } else { 0.0 };
        margins::pace::passes(&mut p, gone);
        if p.left > 0.0 || p.runs == 0 {
            p.clock = margins::play::after(&p) + 5.0;
        }
        self.orders(p);
    }

    /// All the plays from here to there, in a moment: how many they were and what the last one came to is said.
    fn far(&mut self, to: margins::ahead::To) {
        let all = margins::ahead::far(&self.app.world, &self.written().1, to);
        let Some((p, _)) = all.last().cloned() else { return };
        self.calls.shut();
        self.orders(p);
        self.replay.skip();
        let who = self.written().1.clone();
        let of = |u: Uid| (0..2).find_map(|c| who[c].iter().position(|x| *x == u && u != 0).and_then(|k| self.named(&p, c, k))).map(|x| x.1);
        let plays: Vec<_> = all.into_iter().filter_map(|(p, s)| Some((p, s?))).collect();
        let last = plays.last().map(|x| crate::show::told(&x.1, of)).unwrap_or_default();
        logbook::note(format!("{} plays forward ({to:?}): {last}", plays.len()));
        self.ui.say(match plays.len() { 0 => last, 1 => last, n => format!("{n} PLAYS LATER: {last}") });
        for (p, s) in plays {
            match &mut self.night {
                Some(n) => n.adds(s, &p, self.office.l.as_ref()),
                None => self.book.adds(s),
            }
        }
    }

    /// One play forward, in a moment: what it came to is said, and they line up for the one after it.
    fn forward(&mut self) {
        let looks = self.calls.looks();
        let Some((p, snap)) = margins::ahead::plays(&self.app.world, self.written().1, looks) else { return };
        self.calls.shut();
        self.orders(p);
        self.replay.skip();
        let Some(s) = snap else { return };
        let who = self.written().1.clone();
        let of = |u: Uid| (0..2).find_map(|c| who[c].iter().position(|x| *x == u && u != 0).and_then(|k| self.named(&p, c, k))).map(|x| x.1);
        let line = crate::show::told(&s, of);
        logbook::note(format!("one play forward: {line}"));
        self.ui.say(line);
        match &mut self.night {
            Some(n) => n.adds(s, &p, self.office.l.as_ref()),
            None => self.book.adds(s),
        }
    }

    /// The picture is covered: what was asked for is behind it.
    fn turns(&mut self, next: Next) {
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        match next {
            Next::Replay => {
                if self.replay.starts(&self.app.world, &p) {
                    logbook::note("the replay begins");
                } else {
                    // (Whatever keeps it from being shown will be the same in a moment: no second try.)
                    logbook::note("there is nothing to show again");
                    self.replay.skip();
                }
            }
            Next::Game => {
                if self.replay.on() {
                    self.replay.end(&mut self.app.world);
                    logbook::note("the replay is over");
                }
                let took = std::mem::take(&mut self.replay.clock);
                self.goes_on(took);
                self.keys.seen();
                self.pad.seen();
            }
            Next::Show(kind) => {
                if self.replay.on() {
                    self.replay.end(&mut self.app.world);
                }
                let facts = self.facts(&p);
                let bay = self.visits(kind, &p, &facts);
                let mut s = Show::new(kind, facts, &self.highs, self.takes != closet::NONE, bay);
                if let Some(robot) = self.bay.asked().filter(|_| bay && self.takes != closet::NONE) {
                    s.about(&self.highs, robot);
                    logbook::note(format!("{robot} is asked, with {} of {} plays (glass {:?})", s.plays(), self.highs.len(), self.pane));
                }
                logbook::note(format!("{kind:?}"));
                (self.opened, self.quarter) = (true, p.quarter);
                self.closed |= kind == Kind::Final;
                s.begins(&mut self.app, &self.highs);
                self.show = Some(s);
            }
            Next::Cut => {
                if self.replay.on() {
                    self.replay.end(&mut self.app.world);
                }
                logbook::note("a cutaway to another game");
                self.cut.begins();
            }
            Next::Back => {
                // (What it took counts as time between two plays.)
                self.replay.clock += self.cut_for;
                self.cut.ends();
                self.turns(Next::Game);
            }
            Next::Page => {
                let Some(mut s) = self.show.take() else { return };
                if s.turns(&mut self.app, &self.highs) {
                    self.show = Some(s);
                } else {
                    if s.kind == Kind::Bay {
                        self.replay.clock += s.lasted();
                    }
                    self.turns(Next::Game);
                }
            }
        }
    }

    /// A picture of whatever is shown between two plays.
    fn shows(&mut self, dt: f32, fresh: u32) {
        let wants = if self.cuts.is_some() { Wants::Nothing } else if fresh & AGAIN != 0 { Wants::Out } else if fresh & (A | SNAP) != 0 { Wants::Next } else { Wants::Nothing };
        let Some(mut s) = self.show.take() else { return };
        let bay = s.page() == Page::Bay;
        if bay {
            self.bay.step(dt);
            if wants == Wants::Next && self.bay.shows() {
                self.bay.cut();
            }
        }
        let on = s.step(&self.ui.crew, dt, wants) || bay && self.bay.over;
        if bay {
            s.clips(&mut self.app, &self.highs, self.bay.talks(), dt);
        }
        let view = s.view(&mut self.app, dt);
        let kind = s.kind;
        if let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) {
            let on = (size.width as f32, size.height as f32);
            if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
                self.ui.crew.outlook.looks(&self.app.world, &p);
            }
            let (mut shapes, mut insets) = s.draw(&self.ui.crew, &self.highs, on, self.ui.keys);
            if bay {
                self.bay.over_it(on, crate::ui::scale(on), &mut shapes);
                if let Some(i) = self.bay.picture(on) {
                    crate::stand::behind(&mut shapes, &mut insets, i);
                }
                if let (Some(pane), Some(_)) = (self.pane, s.seen()) {
                    insets.push(crate::show::through(pane, 0, on));
                    s.draw_small(&self.highs, on, insets.len() as u32, &mut shapes);
                }
            }
            self.ui.insets = insets;
            self.show = Some(s);
            self.draw(&view, shapes);
        } else {
            self.show = Some(s);
        }
        if on && self.cuts.is_none() && self.then.is_none() {
            if kind == Kind::Final && self.show.as_ref().is_some_and(Show::last) {
                // (Straight back to where they came from.)
                return self.home();
            }
            let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
            self.stings(&p, None, Next::Page);
        }
    }

    /// Back to the menu, the way screens change.
    fn home(&mut self) {
        if self.then.is_none() {
            let over = self.app.world.get::<Play>(self.seat).is_some_and(|p| p.over != 0);
            let word = if self.night.is_none() { "MARGINS" } else if over { "FINAL" } else { "CONTINUING THE WEEK" };
            (self.wipe, self.then) = (Wipe::over(word), Some(Then::Leaves));
        }
    }

    /// A match between the chosen clubs.
    fn kick_off(&mut self) {
        let clubs = self.menu.clubs();
        (self.night, self.ui.watches, self.takes) = (None, false, self.menu.rule.replays);
        let books = self.menu.books();
        let (long, pace) = (self.menu.minutes() as f32 * 60.0, self.menu.rule.pace as u32);
        // (MARGINS_LONG: quarters of so many seconds, to see all of a match soon.)
        let long = std::env::var("MARGINS_LONG").ok().and_then(|s| s.parse().ok()).unwrap_or(long);
        // (What it begins from was settled when the two came up: they show who is the best in it.)
        self.next = Some(staged(&self.scenes, clubs, self.menu.eleven(), self.menu.scene, Some(self.menu.hour().begins()), move |p| {
            (p.drill, p.auto, p.long, p.books) = (MATCH, 0, long, books);
            p.winds(pace, 0.0);
        }));
        self.menu.scene = self.seed.unwrap_or_else(chance);
        self.ui.crew.bring(clubs);
        self.wait(Some(clubs), 1.2);
    }

    fn wait(&mut self, clubs: Option<[u32; 2]>, least: f32) {
        self.loads += 1;
        self.load = Some(Load::new(clubs, least, self.loads));
    }

    /// A picture of the loading screen, with what is to come drawn behind it until none of it is missing.
    fn loading(&mut self, dt: f32) {
        logbook::at(At::Loading);
        self.keys.seen();
        self.pad.seen();
        self.moved = [0.0; 2];
        let front = self.menu.at == Screen::Versus;
        let Some(mut l) = self.load.take() else { return };
        let had = l.got;
        if !l.got {
            let come = if front {
                self.duel.ask(&self.menu);
                if self.duel.there(&self.menu) { Ok(None) } else { Err(std::sync::mpsc::TryRecvError::Empty) }
            } else if let Some(n) = &self.next {
                n.try_recv().map(Some)
            } else {
                Ok(None)
            };
            match come {
                Ok(Some(Ok(app))) => {
                    let Some((seat, p)) = app.world.query_ref::<(Entity, &Play)>().next().map(|(e, p)| (e, *p)) else { return };
                    self.old = Some(std::mem::replace(&mut self.app, app));
                    (self.seat, self.next) = (seat, None);
                    self.log.begins(&self.app, seat.to_bits(), &p);
                    if let Some(n) = &self.night {
                        self.log.tell(&serde_json::json!({"cmd": "set", "entity": seat.to_bits(), "component": "Cast", "value": n.f.cast}));
                    }
                    self.begin();
                    self.eye.follow(&self.app.world, &p, 0.0);
                    l.got = true;
                }
                Ok(None) => l.got = true,
                Ok(Some(Err(e))) => {
                    eprintln!("[margins] {e}");
                    self.error = Some(e);
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.error = Some("a scene could not be loaded".into());
                    return;
                }
                Err(_) => {}
            }
        }
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            self.load = Some(l);
            return;
        };
        // (What a match shows large in the middle of everything is drawn now, and not when it happens.)
        if l.got && !had && !front && let Some(p) = self.app.world.get::<Play>(self.seat).filter(|p| p.drill == margins::play::MATCH) {
            let on = (size.width as f32, size.height as f32);
            kit::before_a_match(p.clubs, on.1, crate::ui::scale(on));
        }
        let mut shapes = Vec::new();
        // (On the way from one screen to the next the block that covers it stays until everything is there.)
        let behind = self.wipe.on() && l.brief();
        self.wipe.full = behind.then(|| l.full());
        if !behind {
            l.draw(&mut shapes, (size.width as f32, size.height as f32));
        }
        self.ui.insets.clear();
        // (Nobody sees what is behind it: the sky is quicker to draw, until there is nothing left to wait for.)
        let view = if front || !l.settles() { SKY } else { self.eye.view };
        if let Some(r) = &mut self.renderer {
            // (Sharp from the first moment on, also what isn't in the picture yet.)
            r.whole = l.got && !front;
        }
        self.draw(&view, shapes);
        // (The versus screen needs nothing of the field.)
        let left = if front { !l.got as usize } else { self.renderer.as_ref().map_or(1, |r| r.pending_meshes() + r.pending_images()) + self.ui.crew.waits() as usize };
        let paints = !front && self.renderer.as_ref().is_some_and(|r| r.pending_shaders());
        if l.look(left, paints, dt) {
            logbook::note("everything is loaded");
            // (What was slow until now isn't time that has gone by in the game.)
            self.last = Instant::now();
            if self.menu.at != Screen::Field {
                self.menu.show(self.menu.at);
            }
            self.renderer.iter_mut().for_each(|r| r.whole = false);
            if behind {
                self.wipe.full = None;
                return;
            }
        }
        self.load = Some(l);
    }

    /// The replay that is on becomes a theater.
    fn curtain(&mut self) {
        self.replay.theater = Some(Theater::new(&self.replay.seen_from));
        self.keys.seen();
        self.pad.seen();
    }

    /// Takes the mouse for the camera, or gives it back.
    fn hold_mouse(&mut self) {
        let theater = self.replay.theater.as_ref();
        let want = self.focused && self.load.is_none() && !self.paused && !self.bench.open && !self.calls.open && self.menu.at == Screen::Field && theater.is_none_or(|t| !t.cursor);
        if want == self.holds {
            return;
        }
        let Some(w) = &self.window else { return };
        if want {
            // (Not every system can lock it in place; kept inside the window it does as well.)
            if w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined)).is_err() {
                eprintln!("[margins] the mouse can't be held");
            }
            self.ui.mouse = None;
        } else {
            let _ = w.set_cursor_grab(CursorGrabMode::None);
        }
        w.set_cursor_visible(!want);
        (self.holds, self.moved) = (want, [0.0; 2]);
    }

    /// How far the mouse has turned the view since it was last asked (radians, right and up).
    fn turned(&mut self) -> [f32; 2] {
        let k = TURNS * NOTCH.powi(settings::of(Is::Mouse));
        let [x, y] = std::mem::take(&mut self.moved);
        [x * k, if settings::on(Is::Upside) { y } else { -y } * k]
    }

    /// Whoever plays sees it from behind, whoever only watches as on television, until they choose otherwise; and again
    /// when they take over, or leave it to the others.
    fn sits(&mut self) {
        let auto = self.app.world.get::<Play>(self.seat).is_some_and(|p| p.auto != 0);
        if self.seated != Some(auto) {
            self.seated = Some(auto);
            self.eye.swap(self.cams[auto as usize]);
        }
    }

    /// Everything that remembers the match before starts over.
    fn begin(&mut self) {
        // (The camera stays the one that was chosen: one for whoever plays, one for whoever watches.)
        // (What is set may have changed since this match was put on the field.)
        self.fits = None;
        self.hour = self.app.world.try_resource::<crate::light::Clock>().map(|c| [c.0; 2]);
        (self.eye, self.replay, self.steps) = (Eye::new(), Replay::default(), Steps::new());
        (self.show, self.cuts, self.opened, self.closed, self.quarter, self.kept) = (None, None, false, false, 1, 0);
        (self.sting, self.book) = (Sting::default(), Book::new());
        self.highs.clear();
        self.visited = [0; 2];
        self.heard = Default::default();
        // (Whoever sits there is made while the match begins.)
        if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
            self.bay.set(Visit::of(&self.app.world, &self.ui.crew, &p, None, None, &[]));
        }
        self.screens.cut();
        self.replay.takes = self.takes;
        self.seated = None;
        self.sits();
        (self.sent, self.clicked, self.tick, self.jolt, self.paused) = (Pad::default(), 0, 0, 0.0, false);
        self.keys.seen();
        self.pad.seen();
        self.bench.shut();
    }

    /// Back to the menu; the match goes on behind it by itself.
    fn leave(&mut self) {
        if self.replay.on() {
            self.replay.end(&mut self.app.world);
        }
        if let Some(mut s) = self.show.take() {
            s.home(&mut self.app);
        }
        if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
            if let Some(n) = &mut self.night {
                n.ends(&p);
            }
            let p = Play { drill: MATCH, auto: 1, phase: if p.drill == MATCH { p.phase } else { margins::play::FRESH }, ..p };
            self.app.world.insert(self.seat, p);
            self.log.tell(&serde_json::json!({"cmd": "set", "entity": self.seat.to_bits(), "component": "Play", "value": p}));
            logbook::note("back to the menu");
        }
        self.begin();
        self.ui.ticker.clear();
        self.cut.ends();
        // (A game of a league: its result, or the rest of it worked out, and back to its page.)
        if let Some(n) = self.night.take() {
            let worn = self.app.world.get::<margins::wear::Shop>(self.seat).copied().unwrap_or_default().worn;
            // (With another clock the same minutes are worth more or fewer plays than where nobody watches.)
            let usual = self.office.l.as_ref().map_or(300.0, |l| l.rules.minutes as f32 * 60.0);
            let rest = n.rest.map(|r| margins::league::sim::From { left: r.left * usual / n.f.long.max(1.0), ..r });
            self.office.over(&n.f, n.book.snaps, &worn, rest);
            self.ui.watches = false;
            (self.ui.channel, self.ui.records) = Default::default();
            self.menu.show(Screen::Office);
            return;
        }
        self.menu.show(Screen::Hub);
    }

    /// A frame of the menu or of the versus screen.
    fn front(&mut self, gone: Duration) {
        if self.menu.at == Screen::Office {
            return self.show_office(gone);
        }
        if self.menu.at == Screen::Books {
            return self.show_books(gone);
        }
        let dt = gone.as_secs_f32();
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        if !self.settings.open {
            for a in self.menu.asks(hands) {
                self.does(a);
            }
        }
        self.menu.step(dt);
        self.duel.ask(&self.menu);
        // (Not before those who stand there are.)
        if self.load.as_ref().is_none_or(|l| l.over()) && self.menu.at == Screen::Versus && self.menu.new_here() && !self.duel.there(&self.menu) {
            self.wait(None, 0.4);
        }
        if self.load.as_ref().is_some_and(|l| !l.over()) {
            return self.loading(dt);
        }
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let mut shapes = if self.settings.open && self.menu.at == Screen::Hub {
            self.set((size.width as f32, size.height as f32), dt)
        } else {
            let hot = self.menu.under(self.ui.mouse);
            self.menu.draw((size.width as f32, size.height as f32), hot, self.ui.keys)
        };
        self.ui.insets.clear();
        if self.menu.at == Screen::Versus {
            self.standing += dt;
            let on = (size.width as f32, size.height as f32);
            self.duel.step(&self.menu, dt);
            self.duel.draw(on, self.standing, crate::ui::scale(on), &mut shapes, &mut self.ui.insets);
        }
        // (What covers a screen on the way to the next one covers all of it.)
        self.lift(&mut shapes, (size.width as f32, size.height as f32), dt);
        match self.menu.at {
            Screen::Versus => self.draw(&SKY, shapes),
            Screen::Hub => {
                self.aura.step(dt);
                let mut all = Vec::new();
                self.aura.draw((size.width as f32, size.height as f32), &mut all, &mut self.ui.insets);
                all.append(&mut shapes);
                self.draw(&SKY, all);
            }
            _ => {}
        }
    }

    /// The hands' ways are the picture's; the game's are the field's.
    fn play_on(&mut self, h: Hands) {
        let to = |s: [f32; 2]| self.eye.on_field(s[0], s[1]);
        let (mut aim, mut buttons) = (h.right, h.buttons);
        if h.skill && h.right[1].abs() > 0.6 && h.right[1].abs() > h.right[0].abs() {
            // The right stick away: a shoulder; towards oneself: a low one.
            (aim, buttons) = ([0.0; 2], buttons | if h.right[1] > 0.0 { BOOM } else { LOW });
        } else if !self.ui.keys && self.eye.cam.free() && !h.skill {
            aim = [0.0; 2];
        }
        if h.skill && buttons & Y != 0 {
            // (Alone it throws to somebody.)
            buttons = buttons & !Y | margins::JUMP;
        }
        let pad = Pad { go: to(h.left), aim: to(aim), look: self.eye.looks(), run: h.run, buttons };
        if pad != self.sent {
            // (As an order, not by hand: tapes write it down.)
            let e = self.seat.to_bits();
            let cmd = serde_json::json!({"cmd": "set", "entity": e, "component": "Pad", "value": pad});
            match self.app.apply(&cmd) {
                Ok(_) => {
                    self.log.tell(&cmd);
                    self.sent = pad;
                }
                Err(e) => eprintln!("[margins] {e}"),
            }
        }
    }

    /// The play once more, if it is time for it: the game stands still. False: there is none (any longer).
    fn again(&mut self, dt: f32) -> bool {
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return false };
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        let fresh = hands.buttons & !self.held;
        self.held = hands.buttons;
        if self.sting.step(dt) && let Some(next) = self.cuts.take() {
            self.turns(next);
        }
        if self.cut.runs {
            self.cuts_away(&p, dt, fresh);
            return true;
        }
        if self.show.is_some() {
            self.keys.seen();
            self.pad.seen();
            self.moved = [0.0; 2];
            let fresh = if std::mem::take(&mut self.clicked) != 0 { fresh | A } else { fresh };
            self.shows(dt, fresh);
            return true;
        }
        if !self.replay.on() {
            self.keeps(&p);
            if self.cuts.is_none() && self.then.is_none() {
                if self.replay.ready(&self.app.world, &p) {
                    self.stings(&p, Some(p.club), Next::Replay);
                } else if let Some(kind) = self.due(&p).filter(|k| *k == Kind::Opening || p.phase != margins::play::OVER || p.clock > 3.0) {
                    if kind == Kind::Opening {
                        // (Out of the loading screen.)
                        self.turns(Next::Show(kind));
                        self.shows(dt, 0);
                        return true;
                    }
                    self.stings(&p, None, Next::Show(kind));
                } else if p.phase == margins::play::OVER && p.clock > 3.0 && !self.replay.due(&p) && self.cut_due(&p) {
                    self.stings(&p, None, Next::Cut);
                } else if p.phase == margins::play::OVER && p.clock > 4.2 && !self.replay.due(&p) && self.drops_in(&p) {
                    self.stings(&p, None, Next::Show(Kind::Bay));
                }
            }
            return false;
        }
        if self.replay.theater.is_none() && !self.ui.keys && fresh & Y != 0 {
            self.curtain();
        }
        if self.replay.theater.is_some() {
            self.show_theater(&p, dt);
            return true;
        }
        self.moved = [0.0; 2];
        let mouse = std::mem::take(&mut self.clicked) != 0;
        // (With the full clock it is over before it holds anybody up.)
        let late = p.pace() == margins::pace::FULL && p.runs != 0 && self.replay.clock > p.waits() - 14.0;
        if self.cuts.is_none() && (mouse || late || fresh & (A | SNAP | AGAIN) != 0 || self.replay.at() >= self.replay.to - 0.42) {
            let next = match self.due_then(&p) {
                Some(kind) => Next::Show(kind),
                None if self.cut_due(&p) => Next::Cut,
                None if self.drops_in(&p) => Next::Show(Kind::Bay),
                None => Next::Game,
            };
            self.stings(&p, if matches!(next, Next::Show(_) | Next::Cut) { None } else { Some(p.club) }, next);
        }
        let was = self.replay.at();
        let view = self.replay.show(&mut self.app.world, dt, false);
        let mut steps = self.steps.again(&self.app.world, dt);
        steps.extend(self.replay.heard(was, self.replay.at()));
        self.sounds.steps(&steps);
        let Some(view) = view else {
            // (It came to its end before the picture was covered.)
            if let Some(next) = self.cuts.take() {
                self.turns(next);
            }
            return self.show.is_some();
        };
        self.keys.seen();
        self.pad.seen();
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else { return true };
        let mut shapes = self.ui.replay(&self.app.world, &p, &self.replay, (size.width as f32, size.height as f32), dt);
        self.phones(&mut shapes, (size.width as f32, size.height as f32), dt);
        self.draw(&view, shapes);
        true
    }

    /// Whether a play of another game that is there by now is shown before the next one.
    fn cut_due(&self, p: &Play) -> bool {
        self.cut.there() && !self.cut.runs && p.drill == MATCH && p.over == 0 && p.phase == margins::play::OVER && p.quarter <= self.quarter && !margins::pace::hurries(p) && settings::on(Is::Cutaways)
    }
    /// A picture of it.
    fn cuts_away(&mut self, p: &Play, dt: f32, fresh: u32) {
        self.keys.seen();
        self.pad.seen();
        self.moved = [0.0; 2];
        let mouse = std::mem::take(&mut self.clicked) != 0;
        self.cut.step(dt);
        self.cut_for += dt;
        if self.cuts.is_none() && self.then.is_none() && (mouse || fresh & (A | SNAP | AGAIN) != 0 || self.cut.over()) {
            self.stings(p, None, Next::Back);
        }
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else { return };
        let size = (size.width as f32, size.height as f32);
        let mut shapes = Vec::new();
        self.cut.over_it(size, crate::ui::scale(size), true, &mut shapes);
        self.ui.insets.clear();
        let mut c = std::mem::take(&mut self.cut);
        self.elsewhere(&mut c, dt, shapes);
        self.cut = c;
    }
    /// A picture of a play on a field of its own, with this over it: for as long as it takes that field is the one there is.
    fn elsewhere(&mut self, c: &mut crate::recap::Recap, dt: f32, shapes: Shapes) -> bool {
        let dt = c.goes(dt);
        let (Some(f), Some(k)) = (c.ready.as_mut().filter(|_| c.runs), c.kept.as_mut()) else { return false };
        self.trades(f, k);
        let was = self.replay.at();
        let view = self.replay.show(&mut self.app.world, dt, false);
        if let Some(view) = &view {
            let mut steps = self.steps.again(&self.app.world, dt);
            steps.extend(self.replay.heard(was, self.replay.at()));
            self.sounds.steps(&steps);
            self.away = true;
            self.draw(view, shapes);
            self.away = false;
        }
        self.trades(f, k);
        view.is_some()
    }
    fn trades(&mut self, f: &mut crate::recap::Ready, k: &mut russet_render::Kept) {
        std::mem::swap(&mut self.app, &mut f.app);
        std::mem::swap(&mut self.seat, &mut f.seat);
        std::mem::swap(&mut self.replay, &mut f.replay);
        std::mem::swap(&mut self.steps, &mut f.steps);
        if let Some(r) = &mut self.renderer {
            r.trade(k);
        }
    }
    /// Something large has happened elsewhere: it is played again behind the game, to be shown in a quiet moment.
    fn cuts_to(&mut self, game: u32, s: &margins::league::record::Snap) {
        if !settings::on(Is::Cutaways) || s.weight() < 2 || self.cut.ask.is_some() || self.cut_at.is_some_and(|t| t.elapsed().as_secs() < 60) {
            return;
        }
        let Some(l) = &self.office.l else { return };
        if let Some(a) = crate::recap::Ask::about(l, game, s) {
            logbook::note(format!("a play of game {game} is played again for a cutaway"));
            (self.cut_at, self.cut_for) = (Some(Instant::now()), 0.0);
            self.cut.asks(a, self.scenes.clone(), false);
        }
    }

    /// What comes after the replay that is on.
    fn due_then(&self, p: &Play) -> Option<Kind> {
        if p.over != 0 { (!self.closed).then_some(Kind::Final) } else if p.quarter > self.quarter { Some(if p.quarter == 3 { Kind::Half } else { Kind::Quarter(p.quarter - 1) }) } else { None }
    }

    /// A play that is worth it is put aside for the half and the end.
    fn keeps(&mut self, p: &Play) {
        if self.takes == closet::NONE || p.drill != MATCH || p.phase != margins::play::OVER || self.kept == p.count {
            return;
        }
        let Some(tape) = self.replay.kept() else { return };
        self.kept = p.count;
        let (snaps, who) = self.written();
        if let Some(h) = crate::show::high(&self.app, &self.ui.crew, p, snaps, who, tape) {
            logbook::note(format!("a play worth keeping: {}", h.what));
            crate::show::keeps(&mut self.highs, h);
        }
    }

    /// A frame of the theater.
    fn show_theater(&mut self, p: &Play, dt: f32) {
        let f = if self.ui.keys { self.keys.fly() } else { self.pad.fly() };
        self.keys.seen();
        self.pad.seen();
        let mouse = self.turned();
        let Some(mut t) = self.replay.theater.take() else { return };
        t.drag(&mut self.replay, self.ui.mouse);
        if t.time(&mut self.replay, &f, dt) {
            // On with the game: the whole play has been seen.
            self.replay.end(&mut self.app.world);
            self.wipe = Wipe::opens();
            self.held = u32::MAX;
            return;
        }
        self.replay.lay(&mut self.app.world);
        let view = t.fly(&self.app.world, &self.replay, &f, mouse, dt);
        if let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) {
            self.ui.insets.clear();
            let shapes = t.draw(&self.app.world, p, &self.replay, (size.width as f32, size.height as f32), self.ui.keys);
            self.replay.theater = Some(t);
            self.draw(&view, shapes);
        } else {
            self.replay.theater = Some(t);
        }
    }

    /// What people write while a game of a league goes on.
    fn phones(&mut self, shapes: &mut Shapes, size: (f32, f32), dt: f32) {
        if let Some(n) = &mut self.night {
            n.phones.step(dt);
            if settings::on(Is::Posts) {
                n.phones.draw(shapes, size.0, self.ui.posts, crate::ui::scale(size) * settings::part(Is::Size));
            }
        }
    }

    /// What is left of the loading screen, on its way out.
    fn lift(&mut self, shapes: &mut Shapes, size: (f32, f32), dt: f32) {
        if let Some(l) = &mut self.load {
            if l.goes(dt) {
                l.draw(shapes, size);
            } else {
                self.load = None;
            }
        }
    }

    /// The picture of a frame.
    fn draw(&mut self, view: &View, mut shapes: Shapes) {
        let whole = self.frame.elapsed().as_secs_f32();
        let since = whole.min(0.1);
        let inside = if self.load.as_ref().is_some_and(|l| !l.over()) || self.menu.at != Screen::Field {
            None
        } else if self.replay.on() {
            // (Only while the picture is really out of that head, and not from above or beside.)
            self.replay.inside().filter(|_| self.replay.theater.is_some() || view.eye == self.replay.seen_from.eye)
        } else {
            self.eye.inside().filter(|_| view.eye == self.eye.view.eye)
        };
        let (Some(r), Some(size)) = (self.renderer.as_mut(), self.window.as_ref().map(|w| w.inner_size())) else { return };
        logbook::at(At::Draw);
        self.ui.crew.take(r, false);
        self.duel.take(r, false);
        self.aura.take(r, false);
        let bay = self.show.as_ref().is_some_and(|s| s.page() == Page::Bay);
        // (Nothing more is made while this one is on, or while somebody plays.)
        if self.menu.at == Screen::Field && !self.away && self.cut.ask.is_some() && !self.cut.there() && self.app.world.get::<Play>(self.seat).is_none_or(|p| p.phase != margins::play::LIVE) {
            self.cut.take(r, false);
        }
        if self.menu.at == Screen::Field {
            self.bay.take(r, false, bay.then_some(size.width as f32 / size.height.max(1) as f32));
            if self.pane.is_none() {
                self.pane = r.add_model(&crate::show::glass());
            }
        }
        let on = (size.width as f32, size.height as f32);
        crate::lens::shape(on);
        // (The dashboard, under everything that is written over the picture.)
        match (inside, self.app.world.get::<Play>(self.seat).copied()) {
            (Some(who), Some(p)) => {
                let still = self.paused || self.bench.open;
                self.cockpit.step(&self.app.world, &p, &self.ui.crew, who, view, if still { 0.0 } else { since });
                self.cockpit.take(r, false);
                if let Some(i) = self.cockpit.picture(on) {
                    crate::stand::behind(&mut shapes, &mut self.ui.insets, i);
                }
            }
            _ => self.cockpit.leaves(&self.ui.crew),
        }
        // (What a game that waits says is in front of it.)
        if !self.paused {
            self.sting.draw(&mut shapes, on, crate::ui::scale(on));
        }
        self.wipe.draw(&mut shapes, on, crate::ui::scale(on));
        if settings::on(Is::Rate) {
            self.rate.draw(&mut shapes, on, whole);
        }
        kit::hand_over(r, false);
        kit::plain(&mut shapes);
        r.shapes = shapes;
        r.insets = std::mem::take(&mut self.ui.insets);
        let gone = std::mem::replace(&mut self.frame, Instant::now()).elapsed().as_secs_f32().min(0.1);
        // (A menu covers all of it: then nothing of the field is drawn, once all of it has come in.)
        let field = self.away || self.menu.at == Screen::Field && self.load.is_some();
        // (On the field there is something to hear whatever is shown of it.)
        logbook::at(At::Sound);
        let there = if self.quiet { Where::Room } else if self.away { Where::Field } else if bay { Where::Bay } else if self.load.as_ref().is_some_and(|l| !l.over()) { Where::Nowhere } else { match self.menu.at { Screen::Field => Where::Field, Screen::Office => Where::Room, Screen::Hub | Screen::Versus | Screen::Books => Where::Nowhere } };
        if let Some(b) = self.sounds.hear(there, Listener::looking(view.eye, view.target), gone) {
            self.player.play(b);
        }
        logbook::at(At::Draw);
        r.up = if inside.is_none() { glam::Vec3::Y } else if self.replay.on() { self.replay.up() } else { self.eye.up() };
        // (The pilots' domes show the field: before anybody looks at them it is drawn once more, from their units' heads.)
        let domes = bay.then(|| self.bay.round().cloned()).flatten();
        let waits = domes.is_some() && !self.bay.sees();
        let round = domes.as_ref().filter(|_| waits).map(|d| d.view());
        // (Or a play of whoever is asked, in a small picture: then that alone is drawn.)
        let small = self.show.as_ref().and_then(Show::seen).filter(|_| !waits && self.pane.is_some());
        let view = small.as_ref().or(round.as_ref()).unwrap_or(view);
        r.covered = (view.eye == SKY.eye && !field || bay && !waits && small.is_none()) && r.pending_meshes() + r.pending_images() == 0 && !r.pending_shaders();
        let covered = r.covered;
        // (They only cost something while there is a field to see.)
        r.boards = if let Some(d) = &domes {
            if !self.bay.told() {
                r.renew_boards();
            }
            // (After the stadium's own, which can be seen in them.)
            let mut all = self.screens.show(&self.app.world, gone);
            all.extend(d.boards());
            all
        } else if field && view.eye != SKY.eye {
            let mut all = self.screens.show(&self.app.world, gone);
            if !all.is_empty() {
                all.extend(self.ui.crew.outlook.boards());
            }
            all
        } else {
            Vec::new()
        };
        r.only = None;
        if bay && self.show.as_ref().is_some_and(Show::small) {
            // (There from the beginning: whatever is on the others would be lost with another one beside them.)
            let [_, _, w, h] = Show::small_at(on);
            r.boards.push(russet_render::Board { size: [w as u32, h as u32], view: Some(small.unwrap_or(*view)), shapes: Vec::new() });
            r.only = small.map(|_| r.boards.len() - 1);
            crate::show::points(&mut r.insets, self.pane, r.boards.len() as u32 - 1);
        }
        let again = self.replay.on() || self.show.as_ref().is_some_and(Show::replays);
        let how = if inside.is_some() { Taken::Inside } else if self.replay.on() || self.eye.aims() { Taken::Shot } else { Taken::Play };
        r.lens = if field && small.is_none() { crate::lens::glass(view, how, gone) } else { None };
        let world = &mut self.app.world;
        if !covered {
            crate::lens::sun(world);
            self.log.lit(world);
            crate::fans::step(world, gone);
            crate::sideline::step(world, gone, Some(view.eye), again);
        }
        crate::dlss::draws(r);
        if crate::lens::clear(r, world, inside, view.eye, |r, w| r.render(w, view)).is_none() {
            r.resize(size.width, size.height);
        } else if waits && r.boards_seen() {
            self.bay.has_seen();
        }
        crate::dlss::drew(r);
        logbook::at(At::Wait);
        r.wait_turn();
        logbook::at(At::Window);
    }

    /// Wear and tear, over a game that stands still.
    fn show_bench(&mut self, dt: f32) {
        let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
        self.keys.seen();
        self.pad.seen();
        for d in self.bench.asks(hands) {
            self.benched(d);
        }
        self.moved = [0.0; 2];
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()).filter(|s| s.width > 0 && s.height > 0) else {
            std::thread::sleep(Duration::from_millis(30));
            return;
        };
        let size = (size.width as f32, size.height as f32);
        let mut shapes = Vec::new();
        let hot = self.bench.under(self.ui.mouse);
        self.bench.draw(&mut shapes, &self.app.world, &p, size, hot, self.ui.keys, dt);
        self.ui.insets.clear();
        let view = self.eye.view;
        self.draw(&view, shapes);
    }

    /// One of all the plays, or on to the next of them.
    fn called(&mut self, d: crate::calls::Does) {
        let Some(mut p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        crate::sounds::click();
        if let Some(asks) = self.calls.act(d, &p) {
            p.asks = asks;
            self.orders(p);
        }
    }

    /// Something chosen there; whoever changes places does so by an order, which the log writes down.
    fn benched(&mut self, d: Does) {
        crate::sounds::click();
        let Some(p) = self.app.world.get::<Play>(self.seat).copied() else { return };
        // (Nobody changes players in a game they only watch.)
        if self.ui.watches && d == Does::Take {
            self.ui.say("DECIDED BY THE COACHES");
            return;
        }
        let shop = self.bench.act(d, &self.app.world, &p);
        if let Some(shop) = shop {
            let cmd = serde_json::json!({"cmd": "set", "entity": self.seat.to_bits(), "component": "Shop", "value": shop});
            match self.app.apply(&cmd) {
                Ok(_) => self.log.tell(&cmd),
                Err(e) => eprintln!("[margins] {e}"),
            }
        }
    }

    fn tick(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        let gone = (now - self.last).min(Duration::from_millis(100));
        self.last = now;
        let dt = gone.as_secs_f32();
        let seat = self.app.world.get::<Play>(self.seat).copied();
        let r = &self.renderer;
        self.log.frame(&self.app, seat.as_ref().filter(|_| self.menu.at == Screen::Field), self.load.as_ref().is_none_or(|l| l.over()), || r.as_ref().map_or(String::new(), |r| {
            let b = r.memory();
            // (What of it costs the most: names come more than once.)
            let mut by: Vec<(&str, u64)> = Vec::new();
            for (n, t) in r.pass_times() {
                match by.iter_mut().find(|x| x.0 == *n) { Some(x) => x.1 += t, None => by.push((n, *t)) }
            }
            by.sort_by_key(|x| std::cmp::Reverse(x.1));
            let most: Vec<String> = by.iter().take(7).map(|(n, t)| format!("{n} {:.1}", *t as f32 / 1e6)).collect();
            format!("the graphics card {:.1} ms ({}), its memory {} of {} MB", by.iter().map(|t| t.1).sum::<u64>() as f32 / 1e6, most.join(", "), b.held >> 20, b.limit >> 20)
        }));
        logbook::at(At::Input);
        let mut asks = Vec::new();
        if self.pad.look(&mut asks) {
            self.ui.keys = false;
        }
        self.fit();
        self.hold_mouse();
        for a in asks {
            self.ask(el, a);
        }
        if self.error.is_some() {
            el.exit();
            return;
        }
        if self.wipe.step(dt) {
            self.turns_over();
        }
        // (The league goes on whatever is on the screen; during a play no more of it at once than nobody sees.)
        self.office.goes(Duration::from_millis(if self.menu.at == Screen::Field { 2 } else { 9 }));
        if self.load.as_ref().is_some_and(|l| !l.over()) {
            return self.loading(dt);
        }
        self.sun_moves(dt);
        if self.menu.at != Screen::Field {
            return self.front(gone);
        }
        if self.bench.open || self.settings.open {
            // (What is held down there is nothing new when the pause has the hands again.)
            self.pause.holds(if self.ui.keys { self.keys.hands() } else { self.pad.hands() });
            return if self.bench.open { self.show_bench(dt) } else { self.show_settings(dt) };
        }
        if self.paused {
            let hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
            for d in self.pause.asks(hands) {
                self.paused(el, d);
            }
            self.keys.seen();
            self.pad.seen();
            if self.settings.open || self.bench.open {
                return;
            }
        }
        self.lives(dt);
        logbook::at(At::Replay);
        // (Held down it is one play, and whatever a replay or a show makes of it isn't another.)
        let enter = (if self.ui.keys { self.keys.hands() } else { self.pad.hands() }).buttons & AGAIN != 0;
        let forward = enter && !std::mem::replace(&mut self.enter, enter);
        if !self.paused && self.again(dt) {
            return;
        }
        logbook::at(At::Input);
        if forward && !self.paused && self.cuts.is_none() {
            self.forward();
        }
        if !self.paused {
            let mut hands = if self.ui.keys { self.keys.hands() } else { self.pad.hands() };
            hands.buttons |= self.clicked;
            if self.ui.watches {
                // (Nobody takes over in a game they only watch.)
                hands.buttons &= !AUTO;
            }
            let mouse = self.turned();
            self.eye.turn(mouse[0], mouse[1]);
            if !self.ui.keys && !hands.skill {
                // (Fine in the middle, quick at the rim.)
                let [x, y] = hands.right;
                let k = settings::part(Is::Stick) * dt;
                self.eye.turn(x * x.abs() * 3.6 * k, y * y.abs() * if settings::on(Is::Upside) { -2.0 } else { 2.0 } * k);
            }
            if let Some(p) = self.app.world.get::<Play>(self.seat).copied() {
                if self.calls.fresh(&p) {
                    self.calls.names = self.ui.called(&self.app.world);
                }
                self.calls.step(&p, hands, if self.cuts.is_none() { dt } else { 0.0 });
                // (Nothing is called yet: what would snap it brings the plays up.)
                if p.talks != 0 && !self.calls.open && hands.buttons & !self.mute & (SNAP | A) != 0 {
                    self.calls.turn(&p, hands);
                }
            }
            if self.calls.open {
                // (They have the hands, as long as they are there.)
                for d in self.calls.asks(hands) {
                    self.called(d);
                }
                self.mute = hands.buttons;
                hands = Hands::default();
            }
            // (Nobody calls a play for whoever plays; only what those without the ball do can be left to the coaches.)
            let chooses = if self.ui.watches { 0 } else if settings::of(Is::Calls) == 2 { 3 } else { 1 };
            if let Some(p) = self.app.world.get::<Play>(self.seat).copied().filter(|p| (p.picks != 0) != self.calls.open || p.chooses != chooses) {
                self.orders(Play { picks: self.calls.open as u32, chooses, ..p });
            }
            self.reads = hands.run > 0.4 && !self.calls.open;
            self.mute &= hands.buttons;
            hands.buttons &= !self.mute;
            self.play_on(hands);
            // (It holds its breath while something else comes into the picture.)
            if self.cuts.is_none() {
                self.run(gone);
            }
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
        // The match is over, and all there is to say about it has been said.
        if p.drill == MATCH && p.over != 0 && p.clock > margins::play::after(&p) - 0.3 && !self.paused && self.cuts.is_none() {
            self.home();
        }
        self.sits();
        let still = if self.paused { 0.0 } else { dt };
        self.eye.quiet = !self.replay.due(&p) && self.cuts.is_none();
        self.eye.reads = self.reads && !self.paused && p.phase == margins::play::SET && p.drill == MATCH;
        self.eye.follow(&self.app.world, &p, still);
        if !self.paused {
            self.replay.watch(&self.app.world, &p);
            logbook::at(At::Sound);
            let mut steps = self.steps.look(&mut self.app.world);
            let knocks = self.steps.knocks(&self.app.world);
            self.steps.flies(&mut self.app.world, &knocks);
            self.replay.hears(&knocks);
            steps.extend(knocks);
            self.sounds.steps(&steps);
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
        let size = (size.width as f32, size.height as f32);
        logbook::at(At::Signs);
        let mut shapes = self.ui.draw(&self.app.world, &p, &self.eye, size, dt, self.paused);
        if self.paused {
            let here = self.night.as_ref().map(|n| n.f.game);
            let live = self.night.is_some() && self.office.l.as_ref().is_some_and(|l| l.is_live());
            let others = if live { self.office.also(here.unwrap_or(u32::MAX)) } else { Vec::new() };
            let g = pause::Game { p: &p, camera: self.eye.cam.name(), watches: self.ui.watches, league: self.night.is_some(), live, others: &others };
            let hot = self.pause.under(self.ui.mouse);
            self.pause.draw(&mut shapes, &g, size, hot, self.ui.keys, dt);
        } else {
            self.phones(&mut shapes, size, dt);
            let hot = self.calls.under(self.ui.mouse);
            self.calls.draw(&mut shapes, &p, size, hot, self.ui.keys);
        }
        self.lift(&mut shapes, size, dt);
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
            WindowEvent::Focused(true) => {
                self.focused = true;
                self.loud();
                logbook::note("in front");
            }
            WindowEvent::Focused(false) => {
                self.focused = false;
                *self.office.held_keys() = [false; 3];
                self.loud();
                logbook::note("behind other windows");
                self.keys.let_go();
                // (The game goes on.)
            }
            WindowEvent::Resized(s) => {
                logbook::note(format!("{} x {}", s.width, s.height));
                if let Some(r) = self.renderer.as_mut().filter(|_| s.width > 0 && s.height > 0) {
                    r.resize(s.width, s.height);
                }
            }
            WindowEvent::CursorMoved { .. } if self.holds => {}
            WindowEvent::CursorMoved { position, .. } => {
                self.ui.mouse = Some([position.x as f32, position.y as f32]);
                self.settings.drags(self.ui.mouse);
                if let Some(w) = &self.window {
                    let on = if self.settings.open { self.settings.under(self.ui.mouse).is_some() } else if let Some(t) = &self.replay.theater { t.over(self.ui.mouse) } else if self.bench.open { self.bench.under(self.ui.mouse).is_some() } else if self.paused && self.menu.at == Screen::Field { self.pause.under(self.ui.mouse).is_some() } else if self.calls.open { self.calls.under(self.ui.mouse).is_some() } else if self.menu.at == Screen::Field { self.ui.over() } else if self.menu.at == Screen::Office { self.office.mouse = self.ui.mouse; self.office.drags(self.ui.mouse); self.office.under(self.ui.mouse).is_some() } else { self.menu.under(self.ui.mouse).is_some() };
                    let hand = (self.menu.at == Screen::Office && !self.settings.open).then(|| self.office.hand()).flatten();
                    match hand {
                        Some(Hand::Icon(i)) if i != CursorIcon::Default || !on => w.set_cursor(i),
                        // (There is none that says it turns: that is one of our own.)
                        Some(Hand::Turns) => {
                            let own = self.turner.get_or_insert_with(|| crate::kit::turner().ok().map(|c| el.create_custom_cursor(c)));
                            match own { Some(c) => w.set_cursor(c.clone()), None => w.set_cursor(CursorIcon::Grab) }
                        }
                        _ => w.set_cursor(if on { CursorIcon::Pointer } else { CursorIcon::Default }),
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => (self.ui.mouse, self.office.mouse) = (None, None),
            WindowEvent::MouseWheel { delta, .. } if self.menu.at == Screen::Office => {
                let by = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.office.rolls(-(by * 2.0).round() as i32);
            }
            WindowEvent::MouseWheel { delta, .. } if self.menu.at == Screen::Books => {
                let by = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.studio.rolls(-by.signum() as i32);
            }
            // On the field it is the camera's.
            WindowEvent::MouseWheel { delta, .. } if self.menu.at == Screen::Field && !self.settings.open && !self.bench.open => {
                let by = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                if self.calls.open && !self.paused {
                    self.called(crate::calls::Does::By(-(by.signum() as i32)));
                } else if let Some(t) = &mut self.replay.theater {
                    t.zooms(by);
                } else if self.replay.on() {
                    self.replay.zoom = crate::eye::zoomed(self.replay.zoom, by);
                } else if let Some(s) = self.eye.zooms(by) {
                    self.ui.say(s);
                }
            }
            WindowEvent::MouseInput { .. } if self.load.as_ref().is_some_and(|l| !l.over()) => {}
            WindowEvent::MouseInput { state, button, .. } if self.settings.open => {
                self.ui.keys |= state == ElementState::Pressed;
                if button == MouseButton::Left && state == ElementState::Pressed {
                    self.settings.grabs(self.ui.mouse);
                    if let Some(d) = self.settings.under(self.ui.mouse) {
                        crate::sounds::click();
                        self.settings.act(d);
                    }
                } else {
                    self.settings.lets_go();
                }
            }
            WindowEvent::MouseInput { state, button, .. } if self.holds => {
                let down = state == ElementState::Pressed;
                self.ui.keys |= down;
                if self.replay.on() && self.replay.theater.is_none() {
                    // (A click goes on with the game.)
                    self.clicked |= (down && button == MouseButton::Left) as u32;
                } else {
                    self.keys.mouse(button, down);
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } if self.replay.theater.is_some() => {
                let Some(mut t) = self.replay.theater.take() else { return };
                let done = t.press(&mut self.replay, self.ui.mouse, state == ElementState::Pressed);
                self.replay.theater = Some(t);
                if done {
                    self.ask(el, Ask::Pause);
                }
            }
            WindowEvent::MouseInput { state, button, .. } if self.replay.theater.is_some() => self.keys.mouse(button, state == ElementState::Pressed),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } if self.menu.at == Screen::Office => {
                self.ui.keys = true;
                let pressed = state == ElementState::Pressed;
                if pressed && self.office.grabs(self.ui.mouse) {
                    return;
                }
                match self.office.under(self.ui.mouse) {
                    _ if !pressed => {
                        self.office.holds(None);
                        if self.office.lets_go() {
                            self.officed(Do::Room);
                        }
                    }
                    Some(d) => self.officed(d),
                    // (Beside everything: whoever stands there is turned round.)
                    None => self.office.holds(self.ui.mouse),
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Right | MouseButton::Middle, .. } if self.menu.at == Screen::Office => {
                if state == ElementState::Released {
                    self.office.lets_go();
                } else if !self.office.pans(self.ui.mouse) {
                    self.office.right(self.ui.mouse);
                }
            }
            WindowEvent::MouseInput { state, button, .. } if self.menu.at == Screen::Books => {
                self.ui.keys = true;
                match (button, state == ElementState::Pressed) {
                    (MouseButton::Left, true) => {
                        if !self.studio.grabs(self.ui.mouse) && let Some(d) = self.studio.under(self.ui.mouse) {
                            self.booked(d);
                        }
                    }
                    (MouseButton::Left, false) => self.studio.lets_go(),
                    (MouseButton::Right, true) => self.studio.right(self.ui.mouse),
                    _ => {}
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.menu.at != Screen::Field => {
                if let Some(a) = self.menu.under(self.ui.mouse) {
                    self.does(a);
                }
            }
            WindowEvent::MouseInput { state, button, .. } if self.calls.open && !self.paused && self.menu.at == Screen::Field && !self.bench.open => {
                self.ui.keys = true;
                if button == MouseButton::Left && state == ElementState::Pressed && let Some(d) = self.calls.under(self.ui.mouse) {
                    self.called(d);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.bench.open => {
                // (A click on a row is both: to look at it, and to take it.)
                match self.bench.under(self.ui.mouse) {
                    Some(Does::Row(k)) => {
                        self.benched(Does::Row(k));
                        self.benched(Does::Take);
                    }
                    Some(d) => self.benched(d),
                    None => {}
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.paused && self.menu.at == Screen::Field => {
                self.ui.keys = true;
                if let Some(d) = self.pause.under(self.ui.mouse) {
                    self.paused(el, d);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } if self.ui.over() => self.clicked |= AUTO,
            WindowEvent::KeyboardInput { event, .. } if self.menu.at == Screen::Office && self.office.types() || self.menu.at == Screen::Books && self.studio.types() => {
                if event.state == ElementState::Pressed {
                    self.ui.keys = true;
                    // (Not every system calls these two text.)
                    let text = match event.physical_key {
                        PhysicalKey::Code(KeyCode::Backspace) => "\u{8}".into(),
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => "\r".into(),
                        PhysicalKey::Code(KeyCode::Escape) => "\u{1b}".into(),
                        _ => event.text.as_ref().map_or(String::new(), |t| t.to_string()),
                    };
                    if self.menu.at == Screen::Books { self.studio.typed(&text) } else { self.office.typed(&text) }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    let down = event.state == ElementState::Pressed;
                    if matches!(k, KeyCode::ControlLeft | KeyCode::ControlRight) {
                        self.ctrl = down;
                    }
                    match k {
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => self.office.held_keys()[0] = down,
                        KeyCode::ControlLeft | KeyCode::ControlRight => self.office.held_keys()[1] = down,
                        KeyCode::AltLeft | KeyCode::AltRight => self.office.held_keys()[2] = down,
                        _ => {}
                    }
                    if down && self.menu.at == Screen::Office && self.office.key_of_it(k, self.ctrl) {
                        return;
                    }
                    self.ui.keys |= down;
                    if let Some(a) = self.keys.key(k, down, event.repeat) {
                        self.ask(el, a);
                    }
                }
            }
            WindowEvent::DroppedFile(f) if self.menu.at == Screen::Office => self.office.imports(&f),
            WindowEvent::RedrawRequested => self.tick(el),
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, ev: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = ev
            && self.holds
        {
            self.moved[0] += delta.0 as f32;
            self.moved[1] += delta.1 as f32;
        }
    }
}

/// The channel that shows a game of the league, and what both clubs have won and lost until then.
pub fn shown_by(l: &margins::league::League, game: u32) -> (Option<margins::league::channels::Channel>, [String; 2]) {
    let Some(g) = l.game(game) else { return Default::default() };
    let t = l.table();
    (l.channel_of(g).cloned(), g.clubs().map(|c| t.iter().find(|r| r.club == c).map_or("0-0".into(), |r| r.text())))
}
