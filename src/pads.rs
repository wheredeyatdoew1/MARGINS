//! What the person's hands do: an Xbox controller, or the keyboard, whichever was touched last.

use margins::{A, AGAIN, ARM, AUTO, B, BOOM, DIVE, DRILL, FIFTH, JUKE_LEFT, JUKE_RIGHT, JUMP, LOW, RB, SIDES, SNAP, SWITCH, TIME_OUT, X, Y};
use std::collections::BTreeSet;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Something for the window rather than for the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Pause,
    Hints,
    Sound,
    Full,
    Quit,
    /// Another camera; the replay as a theater; the mouse turns the view faster or slower.
    View,
    Theater,
    Look(i32),
    /// Wear and tear ([`crate::bench`]).
    Bench,
    /// The log as a file to send.
    Log,
    /// All the plays there are ([`crate::calls`]).
    Calls,
    /// The settings, from a game that waits ([`crate::settings`]).
    Set,
}

/// The sticks as they are held (right, away) and the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hands {
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub run: f32,
    pub buttons: u32,
    /// The trigger that makes the right stick the one for moves where it otherwise turns the view.
    pub skill: bool,
}

/// What the hands ask for in the theater.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fly {
    /// To the right, up, ahead.
    pub go: [f32; 3],
    /// Right and up, with a stick (the mouse turns it elsewhere).
    pub turn: [f32; 2],
    pub fast: bool,
    /// The camera slower (-1) or faster (1), and so the play.
    pub speed: i32,
    pub pace: i32,
    /// Back or on through the play, and by single pictures.
    pub scrub: f32,
    pub step: i32,
    pub view: bool,
    pub drop: bool,
    pub hook: bool,
    pub pause: bool,
    pub start: bool,
    pub cursor: bool,
    pub leave: bool,
}

#[derive(Default)]
pub struct Keys {
    down: BTreeSet<KeyCode>,
    /// The buttons of the mouse that are down, and what went down since the theater last looked.
    mouse: u32,
    fresh: Vec<KeyCode>,
    pressed: u32,
    /// Pressed since the game last looked, even if let go again already.
    tapped: u32,
}

const BUTTONS: [(KeyCode, u32); 18] = [
    (KeyCode::Space, SNAP | JUMP),
    (KeyCode::Digit1, A),
    (KeyCode::Digit2, X),
    (KeyCode::Digit3, Y),
    (KeyCode::Digit4, B),
    (KeyCode::Digit5, FIFTH),
    (KeyCode::KeyR, ARM),
    (KeyCode::KeyT, DIVE),
    (KeyCode::KeyQ, JUKE_LEFT),
    (KeyCode::KeyE, JUKE_RIGHT),
    (KeyCode::KeyF, RB),
    (KeyCode::Tab, SWITCH),
    (KeyCode::KeyO, TIME_OUT),
    (KeyCode::KeyP, DRILL),
    (KeyCode::KeyG, SIDES),
    (KeyCode::KeyI, AUTO),
    (KeyCode::Enter, AGAIN),
    (KeyCode::NumpadEnter, AGAIN),
];

/// What the buttons of the mouse are for in the game: a shoulder high; and low, or an arm held out by whoever has the ball.
fn mouse_does(b: MouseButton) -> u32 {
    match b {
        MouseButton::Left => BOOM,
        MouseButton::Right => LOW | ARM,
        _ => 0,
    }
}

impl Keys {
    /// A button of the mouse goes down or up.
    pub fn mouse(&mut self, b: MouseButton, down: bool) {
        let bit = mouse_does(b);
        if down {
            self.mouse |= bit;
            self.tapped |= bit;
            self.pressed |= bit;
        } else {
            self.mouse &= !bit;
        }
    }

    /// What it all means in the theater.
    pub fn fly(&mut self) -> Fly {
        let on = |k: &[KeyCode]| k.iter().any(|k| self.down.contains(k)) as u32 as f32;
        let new = |k: KeyCode| self.fresh.contains(&k);
        let by = |more: KeyCode, less: KeyCode| new(more) as i32 - new(less) as i32;
        let f = Fly {
            go: [on(&[KeyCode::KeyD]) - on(&[KeyCode::KeyA]), on(&[KeyCode::KeyE]) - on(&[KeyCode::KeyQ]), on(&[KeyCode::KeyW]) - on(&[KeyCode::KeyS])],
            turn: [0.0; 2],
            fast: on(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]) > 0.0,
            speed: by(KeyCode::Digit2, KeyCode::Digit1),
            pace: by(KeyCode::ArrowUp, KeyCode::ArrowDown),
            scrub: on(&[KeyCode::ArrowRight]) - on(&[KeyCode::ArrowLeft]),
            step: by(KeyCode::Period, KeyCode::Comma),
            view: new(KeyCode::KeyC),
            drop: self.pressed & LOW != 0,
            hook: self.pressed & BOOM != 0,
            pause: new(KeyCode::Space),
            start: new(KeyCode::KeyR),
            cursor: new(KeyCode::Tab),
            leave: new(KeyCode::KeyV) || new(KeyCode::Escape),
        };
        self.fresh.clear();
        self.pressed = 0;
        f
    }

    /// A key goes down or up. What the window has to do about it, if anything.
    pub fn key(&mut self, k: KeyCode, down: bool, again: bool) -> Option<Ask> {
        if !down {
            self.down.remove(&k);
            return None;
        }
        self.down.insert(k);
        if again {
            return None;
        }
        self.fresh.push(k);
        self.tapped |= BUTTONS.iter().filter(|b| b.0 == k).fold(0, |m, b| m | b.1);
        match k {
            KeyCode::Escape => Some(Ask::Pause),
            KeyCode::KeyH => Some(Ask::Hints),
            KeyCode::KeyM => Some(Ask::Sound),
            KeyCode::F11 => Some(Ask::Full),
            KeyCode::F8 => Some(Ask::Log),
            KeyCode::Backspace => Some(Ask::Quit),
            KeyCode::KeyC => Some(Ask::View),
            KeyCode::KeyV => Some(Ask::Theater),
            KeyCode::KeyB => Some(Ask::Bench),
            KeyCode::KeyO => Some(Ask::Set),
            KeyCode::KeyX => Some(Ask::Calls),
            KeyCode::BracketLeft => Some(Ask::Look(-1)),
            KeyCode::BracketRight => Some(Ask::Look(1)),
            _ => None,
        }
    }

    pub fn let_go(&mut self) {
        self.down.clear();
        self.fresh.clear();
        (self.tapped, self.mouse, self.pressed) = (0, 0, 0);
    }

    /// The game has seen what was tapped.
    pub fn seen(&mut self) {
        self.tapped = 0;
        self.fresh.clear();
        self.pressed = 0;
    }

    pub fn hands(&self) -> Hands {
        let on = |k: &[KeyCode]| k.iter().any(|k| self.down.contains(k)) as u32 as f32;
        let stick = |r, l, u, d| {
            let (x, y): (f32, f32) = (on(r) - on(l), on(u) - on(d));
            let long = (x * x + y * y).sqrt().max(1.0);
            [x / long, y / long]
        };
        Hands {
            left: stick(&[KeyCode::KeyD], &[KeyCode::KeyA], &[KeyCode::KeyW], &[KeyCode::KeyS]),
            right: stick(&[KeyCode::ArrowRight], &[KeyCode::ArrowLeft], &[KeyCode::ArrowUp], &[KeyCode::ArrowDown]),
            run: on(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
            buttons: BUTTONS.iter().filter(|b| self.down.contains(&b.0)).fold(self.tapped | self.mouse, |m, b| m | b.1),
            skill: false,
        }
    }
}

/// A stick with its loose middle taken out, and full a little before its rim.
#[cfg_attr(not(windows), allow(dead_code))]
fn stick(x: f32, y: f32) -> [f32; 2] {
    let long = (x * x + y * y).sqrt();
    let loose = crate::settings::part(crate::settings::Is::Loose);
    let k = ((long - loose) / (0.94 - loose)).clamp(0.0, 1.0) / long.max(1e-4);
    [x * k, y * k]
}

#[cfg(windows)]
pub use real::Controller;

#[cfg(windows)]
mod real {
    use super::{Ask, Fly, Hands, stick};
    use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Replay, Ticks};
    use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
    use margins::{A, AGAIN, AUTO, B, DRILL, LB, RB, SIDES, SWITCH, TIME_OUT, X, Y};

    pub struct Controller {
        g: Option<Gilrs>,
        /// The one touched last.
        at: Option<GamepadId>,
        tapped: u32,
        fresh: Vec<Button>,
        /// The last knock given back to the hands (it plays as long as it is kept).
        knock: Option<Effect>,
    }

    const BUTTONS: [(Button, u32); 10] = [
        (Button::South, A),
        (Button::East, B),
        (Button::West, X),
        (Button::North, Y),
        (Button::LeftTrigger, LB | SIDES | SWITCH),
        (Button::RightTrigger, RB),
        (Button::Select, DRILL),
        (Button::DPadUp, AGAIN),
        (Button::DPadRight, AUTO),
        (Button::DPadLeft, TIME_OUT),
    ];

    impl Controller {
        pub fn new() -> Controller {
            let g = Gilrs::new().map_err(|e| eprintln!("[margins] no controllers: {e}")).ok();
            Controller { g, at: None, tapped: 0, fresh: Vec::new(), knock: None }
        }

        /// What happened since the last look. True if one was touched.
        pub fn look(&mut self, ask: &mut Vec<Ask>) -> bool {
            let Some(g) = &mut self.g else { return false };
            let mut touched = false;
            while let Some(e) = g.next_event() {
                match e.event {
                    EventType::ButtonPressed(b, _) => {
                        touched = true;
                        self.at = Some(e.id);
                        self.fresh.push(b);
                        self.tapped |= BUTTONS.iter().filter(|x| x.0 == b).fold(0, |m, x| m | x.1);
                        match b {
                            Button::Start => ask.push(Ask::Pause),
                            Button::DPadDown => ask.push(Ask::Hints),
                            Button::RightThumb => ask.push(Ask::View),
                            Button::LeftThumb => ask.push(Ask::Bench),
                            Button::North => ask.push(Ask::Set),
                            _ => {}
                        }
                    }
                    EventType::AxisChanged(_, v, _) if v.abs() > 0.4 => {
                        touched = true;
                        self.at = Some(e.id);
                    }
                    EventType::Connected => self.at = self.at.or(Some(e.id)),
                    EventType::Disconnected if self.at == Some(e.id) => {
                        self.at = None;
                        // (Nobody is tackled for want of a battery.)
                        ask.push(Ask::Pause);
                    }
                    _ => {}
                }
            }
            touched
        }

        pub fn hands(&self) -> Hands {
            let Some(p) = self.g.as_ref().zip(self.at).and_then(|(g, i)| g.connected_gamepad(i)) else { return Hands::default() };
            let run = p.button_data(Button::RightTrigger2).map_or(0.0, |d| d.value()).max(p.is_pressed(Button::RightTrigger2) as u32 as f32 * 0.35);
            Hands {
                left: stick(p.value(Axis::LeftStickX), p.value(Axis::LeftStickY)),
                right: stick(p.value(Axis::RightStickX), p.value(Axis::RightStickY)),
                run,
                buttons: BUTTONS.iter().filter(|b| p.is_pressed(b.0)).fold(self.tapped, |m, b| m | b.1),
                skill: p.button_data(Button::LeftTrigger2).map_or(0.0, |d| d.value()) > 0.35 || p.is_pressed(Button::LeftTrigger2),
            }
        }

        /// What it all means in the theater.
        pub fn fly(&mut self) -> Fly {
            let fresh = std::mem::take(&mut self.fresh);
            let Some(p) = self.g.as_ref().zip(self.at).and_then(|(g, i)| g.connected_gamepad(i)) else { return Fly::default() };
            let new = |b: Button| fresh.contains(&b);
            let on = |b: Button| p.is_pressed(b) as u32 as f32;
            let deep = |b: Button| p.button_data(b).map_or(0.0, |d| d.value());
            let left = stick(p.value(Axis::LeftStickX), p.value(Axis::LeftStickY));
            Fly {
                go: [left[0], deep(Button::RightTrigger2) - deep(Button::LeftTrigger2), left[1]],
                turn: stick(p.value(Axis::RightStickX), p.value(Axis::RightStickY)),
                fast: p.is_pressed(Button::LeftThumb),
                speed: new(Button::DPadUp) as i32 - new(Button::DPadDown) as i32,
                pace: new(Button::DPadRight) as i32 - new(Button::DPadLeft) as i32,
                scrub: on(Button::RightTrigger) - on(Button::LeftTrigger),
                step: 0,
                view: new(Button::West) || new(Button::RightThumb),
                drop: new(Button::East),
                hook: false,
                pause: new(Button::South),
                start: new(Button::Select),
                cursor: false,
                leave: new(Button::North) || new(Button::Start),
            }
        }

        pub fn seen(&mut self) {
            self.tapped = 0;
            self.fresh.clear();
        }

        /// A knock in the hands, 0 to 1.
        pub fn knock(&mut self, hard: f32) {
            let hard = hard * crate::settings::part(crate::settings::Is::Rumble);
            if hard <= 0.0 {
                return;
            }
            let Some((g, i)) = self.g.as_mut().zip(self.at) else { return };
            if !g.connected_gamepad(i).is_some_and(|p| p.is_ff_supported()) {
                return;
            }
            let long = Ticks::from_ms(70 + (130.0 * hard) as u32);
            let part = |kind| BaseEffect { kind, scheduling: Replay { play_for: long, with_delay: Ticks::from_ms(2000), ..Default::default() }, envelope: Default::default() };
            let m = |k: f32| (k.clamp(0.0, 1.0) * 60000.0) as u16;
            let made = EffectBuilder::new()
                .add_effect(part(BaseEffectType::Strong { magnitude: m(hard) }))
                .add_effect(part(BaseEffectType::Weak { magnitude: m(hard * 0.6) }))
                .repeat(gilrs::ff::Repeat::For(long))
                .gamepads(&[i])
                .finish(g);
            self.knock = made.ok().filter(|e| e.play().is_ok());
        }
    }
}

/// Where there are none.
#[cfg(not(windows))]
pub struct Controller;

#[cfg(not(windows))]
impl Controller {
    pub fn new() -> Controller {
        Controller
    }
    pub fn look(&mut self, _: &mut Vec<Ask>) -> bool {
        false
    }
    pub fn hands(&self) -> Hands {
        Hands::default()
    }
    pub fn fly(&mut self) -> Fly {
        Fly::default()
    }
    pub fn seen(&mut self) {}
    pub fn knock(&mut self, _: f32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_between_two_looks_is_not_lost() {
        let mut k = Keys::default();
        k.key(KeyCode::Space, true, false);
        k.key(KeyCode::Space, false, false);
        assert_eq!(k.hands().buttons, SNAP | JUMP);
        k.seen();
        assert_eq!(k.hands().buttons, 0);
        k.key(KeyCode::KeyW, true, false);
        k.key(KeyCode::KeyD, true, false);
        let l = k.hands().left;
        assert!((l[0] * l[0] + l[1] * l[1] - 1.0).abs() < 1e-5, "{l:?}: no faster across");
    }

    #[test]
    fn the_middle_of_a_stick_is_still() {
        assert_eq!(stick(0.1, -0.1), [0.0, 0.0]);
        let [x, y] = stick(0.7, 0.7);
        assert!((x * x + y * y - 1.0).abs() < 1e-4);
    }
}
