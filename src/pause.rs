//! What there is to do while a game waits: buttons for all of it, for the mouse, the keys and a controller.

use crate::kit::{BONE, DIM, Face, INK, LIT, Out, PANEL, ROW, Watch, chevron, comes, decode, fine, frame, mid, rect, right, see};
use crate::pads::Hands;
use crate::ui::{banner, club_of, down};
use margins::ahead::{self, To};
use margins::pace;
use margins::play::{LIVE, MATCH, Play};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Row(usize),
    Resume,
    /// How everybody is, and who comes in for whom ([`crate::bench`]).
    Players,
    /// The next one, or the one before.
    Camera(i32),
    /// Whether the computer plays the person's player.
    Auto,
    TimeOut,
    /// Where to go in a moment ([`margins::ahead::far`]), and that way.
    Sims,
    Sim(To),
    Back,
    Settings,
    Keys,
    Report,
    Leave,
    /// The other games that are on, and one of them.
    Others,
    Switch(u32),
}

/// What it has to know of the game.
pub struct Game<'a> {
    pub p: &'a Play,
    pub camera: &'static str,
    /// They only watch; and it is one of a league.
    pub watches: bool,
    pub league: bool,
    /// The league has a clock of its own: the game goes on without them, and so do these (which, who, and how it stands).
    pub live: bool,
    pub others: &'a [(u32, String, String)],
}

#[derive(Default)]
pub struct Pause {
    row: usize,
    /// Asked once whether they really want to go.
    sure: bool,
    /// The list of where to go is open.
    sims: bool,
    /// Or that of the other games.
    others: bool,
    /// Which button that was.
    first: usize,
    places: Vec<([f32; 4], Does)>,
    list: Vec<Does>,
    was: Hands,
    since: f32,
    watch: Watch,
}

/// What it is called, what it is at, and what it does.
fn tells<'a>(d: Does, g: &Game<'a>, sure: bool) -> (&'a str, String, &'static str) {
    let outs = g.p.outs[g.p.mine.min(1) as usize];
    match d {
        Does::Resume => ("RESUME", String::new(), "Continue the game."),
        Does::Players => ("PLAYERS", String::new(), "See the damage on your players and make substitutions."),
        Does::Camera(_) => ("CAMERA", g.camera.into(), "Change the camera used during plays."),
        Does::Auto => ("YOUR PLAYER", if g.p.auto != 0 { "AI" } else { "YOU" }.into(), "Switch your player between you and the computer."),
        Does::TimeOut => ("TIME OUT", format!("{outs} LEFT"), "Stops the clock until the next snap."),
        Does::Sims => ("SIM TO", if ahead::can(g.p) { "" } else if g.p.phase == LIVE { "AFTER THIS PLAY" } else { "NOT AVAILABLE" }.into(), "Skip ahead. The plays in between are simulated."),
        Does::Sim(To::Drive) => ("NEXT DRIVE", String::new(), "Simulate until the next drive starts, for either team."),
        Does::Sim(To::Ball(c)) => ("NEXT POSSESSION", club_of(g.p, c).0.to_string(), if g.watches { "Simulate until this team has the ball." } else { "Simulate until your team gets the ball again." }),
        Does::Sim(To::Big) => ("NEXT BIG PLAY", String::new(), "Simulate until a touchdown, a turnover or a gain of 20 yards or more."),
        Does::Sim(To::End) if sure => ("PRESS AGAIN TO CONFIRM", String::new(), "The rest of the game is simulated, and the result counts."),
        Does::Sim(To::End) => ("END OF THE GAME", String::new(), "Simulate the rest of the game."),
        Does::Back => ("BACK", String::new(), "Back to the pause menu."),
        Does::Settings => ("SETTINGS", String::new(), "Graphics, performance, sound, controls and gameplay."),
        Does::Keys => ("CONTROLS", String::new(), "See what every key and button does."),
        Does::Report => ("SAVE A BUG REPORT", String::new(), "Saves one file with the game's log, to send when something went wrong."),
        Does::Leave if sure => ("PRESS AGAIN TO LEAVE", String::new(), if g.league { if g.live { "The game keeps going without you. You can rejoin it." } else { "The rest of the game is simulated, and the result counts." } } else { "This game ends without a result." }),
        Does::Leave => ("LEAVE THE GAME", String::new(), if g.league { if g.live { "Go back to your franchise. The game keeps going, and you can rejoin it." } else { "Go back to your franchise. The rest of the game is simulated." } } else { "Go to the main menu." }),
        Does::Others => ("OTHER LIVE GAMES", format!("{} ON", g.others.len()), "Switch to another game that is live right now. This one keeps going."),
        Does::Switch(id) => g.others.iter().find(|o| o.0 == id).map_or(("", String::new(), ""), |o| (o.1.as_str(), o.2.clone(), "Leave this game and join that one where it is now.")),
        Does::Row(_) => ("", String::new(), ""),
    }
}

impl Pause {
    pub fn shows(hands: Hands) -> Pause {
        Pause { was: hands, ..Default::default() }
    }

    pub fn holds(&mut self, h: Hands) {
        self.was = h;
    }

    /// What there is to press now.
    fn lists(&mut self, g: &Game) {
        let p = g.p;
        let own = !g.watches && p.drill == MATCH;
        let out = own && p.auto == 0 && p.phase != LIVE && p.runs != 0 && p.over == 0 && p.outs[p.mine.min(1) as usize] > 0;
        if self.sims && ahead::can(p) {
            // (Whoever plays wants the ball; whoever watches sees the others get it.)
            let club = if own { p.mine.min(1) } else { 1 - if p.phase == LIVE || p.phase == margins::play::SET { p.club } else { p.then_club }.min(1) };
            self.list = vec![Does::Sim(To::Drive), Does::Sim(To::Ball(club)), Does::Sim(To::Big), Does::Sim(To::End), Does::Back];
            self.row = self.row.min(self.list.len() - 1);
            return;
        }
        if self.others && !g.others.is_empty() {
            self.list = g.others.iter().take(8).map(|o| Does::Switch(o.0)).chain([Does::Back]).collect();
            self.row = self.row.min(self.list.len() - 1);
            return;
        }
        if std::mem::take(&mut self.sims) | std::mem::take(&mut self.others) {
            // (Not in the middle of a play.)
            self.row = self.first;
        }
        self.list = [(Does::Resume, true), (Does::Players, p.drill == MATCH), (Does::Camera(1), true), (Does::Auto, own), (Does::TimeOut, out), (Does::Sims, p.drill == MATCH && p.over == 0 && p.matches != 0), (Does::Others, !g.others.is_empty()), (Does::Settings, true), (Does::Keys, true), (Does::Report, true), (Does::Leave, true)].into_iter().filter(|x| x.1).map(|x| x.0).collect();
        self.row = self.row.min(self.list.len() - 1);
    }

    pub fn under(&self, m: Option<[f32; 2]>) -> Option<Does> {
        let m = m?;
        self.places.iter().rev().find(|(r, _)| (r[0]..r[0] + r[2]).contains(&m[0]) && (r[1]..r[1] + r[3]).contains(&m[1])).map(|x| x.1)
    }

    /// What is new in the hands.
    pub fn asks(&mut self, h: Hands) -> Vec<Does> {
        use margins::{A, AGAIN, B, SNAP};
        let was = std::mem::replace(&mut self.was, h);
        let step = |now: f32, was: f32| if now.abs() > 0.5 && (was.abs() <= 0.5 || was * now < 0.0) { now.signum() as i32 } else { 0 };
        let (fresh, n) = (h.buttons & !was.buttons, self.list.len().max(1) as i32);
        let mut out = Vec::new();
        let by = step(h.left[1], was.left[1]) + step(h.right[1], was.right[1]);
        if by != 0 {
            out.push(Does::Row((self.row as i32 - by.signum()).rem_euclid(n) as usize));
        }
        let own = self.list.get(self.row).copied();
        let to = step(h.left[0], was.left[0]) + step(h.right[0], was.right[0]);
        match own {
            Some(Does::Camera(_)) if to != 0 => out.push(Does::Camera(to.signum())),
            Some(Does::Auto) if to != 0 => out.push(Does::Auto),
            _ => {}
        }
        if fresh & (SNAP | A | AGAIN) != 0 {
            out.extend(own);
        }
        if fresh & B != 0 {
            out.push(if self.sims || self.others { Does::Back } else { Does::Resume });
        }
        out
    }

    /// Something is chosen: whether it is to be done now.
    pub fn takes(&mut self, d: Does) -> bool {
        let same = |a: Does, b: Does| a == b || !matches!(a, Does::Sim(_) | Does::Switch(_)) && std::mem::discriminant(&a) == std::mem::discriminant(&b);
        if let Does::Row(k) = d {
            (self.row, self.sure) = (k, false);
            return false;
        }
        self.row = self.list.iter().position(|x| same(*x, d)).unwrap_or(self.row);
        match d {
            Does::Sims => {
                (self.sims, self.first, self.row, self.sure, self.since) = (true, self.row, 0, false, 0.12);
                return false;
            }
            Does::Others => {
                (self.others, self.first, self.row, self.sure, self.since) = (true, self.row, 0, false, 0.12);
                return false;
            }
            Does::Back => {
                (self.sims, self.others, self.sure, self.since) = (false, false, false, 0.12);
                self.row = self.first;
                return false;
            }
            _ => {}
        }
        // (What can't be taken back is asked twice.)
        let twice = matches!(d, Does::Leave | Does::Sim(To::End));
        let goes = !twice || self.sure;
        self.sure = twice;
        goes
    }

    pub fn draw(&mut self, out: &mut Out, g: &Game, size: (f32, f32), hot: Option<Does>, typed: bool, dt: f32) {
        let k = crate::ui::scale(size).min(size.0 / 1500.0);
        self.lists(g);
        self.since += dt;
        self.watch.step(dt);
        self.places.clear();
        let (p, since) = (g.p, self.since);
        rect(out, 0.0, 0.0, size.0, size.1, see(INK, 0.55));
        let band = 172.0 * k;
        let (x, w) = (band + 56.0 * k, 620.0 * k);
        rect(out, 0.0, 0.0, x + w + 56.0 * k, size.1, see(INK, 0.86));
        banner(out, band, "PAUSED", "MARGINS / GAME PAUSED", size, k, since);
        // ---- How it stands.
        let top = 74.0 * k;
        if p.drill == MATCH {
            let from = out.len();
            let one = w * 0.5;
            for c in 0..2u32 {
                let (name, hue) = club_of(p, c);
                let cx = x + one * c as f32;
                rect(out, cx, top, 8.0 * k, 64.0 * k, see(hue, 1.0));
                mid(out, Face::Wide.at(24.0 * k), name, cx + 26.0 * k, top + 32.0 * k, see(BONE, 1.0));
                right(out, Face::Big.at(58.0 * k), &p.score[c as usize].to_string(), cx + one - 30.0 * k, top + 34.0 * k, see(LIT, 1.0));
            }
            let s = p.left.max(0.0).ceil() as u32;
            let when = if p.over != 0 { "FINAL".to_string() } else { format!("QUARTER {}   {}:{:02}   {}", p.quarter, s / 60, s % 60, down(p)) };
            mid(out, Face::Mono.at(13.0 * k), &when, x, top + 94.0 * k, see(BONE, 0.85));
            right(out, Face::Mono.at(13.0 * k), &format!("{} CLOCK", pace::NAMES[p.pace().min(2) as usize]), x + w, top + 94.0 * k, see(DIM, 1.0));
            rect(out, x, top + 114.0 * k, w, fine(k), see(BONE, 0.30));
            comes(out, from, [x, top, w, 116.0 * k], since - 0.05, 9.0, k, LIT);
        }
        // ---- The buttons.
        let (y, n) = (top + 142.0 * k, self.list.len());
        let high = ((size.1 - y - 150.0 * k) / n as f32).min(66.0 * k).floor();
        let chose = self.watch.since("row", self.row as u64);
        for (i, d) in self.list.clone().into_iter().enumerate() {
            let (y, h) = (y + high * i as f32, high - 6.0 * k);
            let cy = y + h * 0.5;
            let own = i == self.row;
            let over = hot.is_some_and(|q| q == d || !matches!(q, Does::Sim(_) | Does::Switch(_)) && std::mem::discriminant(&q) == std::mem::discriminant(&d));
            let from = out.len();
            rect(out, x, y, w, h, see(if own { LIT } else if over { ROW } else { PANEL }, 1.0));
            self.places.push(([x, y, w, h], d));
            let (name, at, _) = tells(d, g, self.sure);
            let ink = if own { INK } else { BONE };
            mid(out, Face::Bold.at(18.0 * k), name, x + 24.0 * k, cy, see(ink, 1.0));
            if let Does::Camera(_) = d {
                let arrow = 48.0 * k;
                let (cx, cw) = (x + w * 0.46, w * 0.54 - 10.0 * k);
                for (j, by) in [-1, 1].into_iter().enumerate() {
                    let ax = cx + j as f32 * (cw - arrow);
                    let lit = hot == Some(Does::Camera(by)) && own;
                    chevron(out, ax + arrow * 0.5, cy, 14.0 * k, by as f32, see(if own { INK } else { DIM }, if lit || !own { 1.0 } else { 0.7 }));
                    self.places.push(([ax, y, arrow, h], Does::Camera(by)));
                }
                let turned = self.watch.since("camera", at.bytes().fold(7u64, |h, b| h.wrapping_mul(31) + b as u64));
                crate::kit::center(out, Face::Bold.at(16.0 * k), &decode(&at, turned), cx + cw * 0.5, cy, see(ink, 1.0));
            } else if !at.is_empty() {
                right(out, Face::Bold.at(16.0 * k), &at, x + w - 24.0 * k, cy, see(if own { INK } else { LIT }, 1.0));
            }
            if !own && over {
                frame(out, x, y, w, h, fine(k), see(BONE, 1.0));
            }
            let came = since - 0.08 - 0.022 * i as f32;
            comes(out, from, [x, y, w, h], if own { came.min(chose) } else { came }, 9.0, k, if own && came > chose { BONE } else { LIT });
        }
        // ---- What the chosen one does, and the keys.
        let what = tells(self.list[self.row], g, self.sure).2;
        for (j, l) in crate::kit::wrap(Face::Mono.at(14.0 * k), what, w).iter().enumerate() {
            mid(out, Face::Mono.at(14.0 * k), l, x, size.1 - (112.0 - 20.0 * j as f32) * k, see(BONE, 0.9));
        }
        let mut at = x;
        for (key, does) in if typed { [("W S", "CHOOSE"), ("SPACE", "PRESS"), ("ESC", "RESUME")] } else { [("LS", "CHOOSE"), ("A", "PRESS"), ("B", "RESUME")] } {
            at += crate::kit::does(out, key, does, at, size.1 - 44.0 * k, 28.0 * k, 1.0) + 28.0 * k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_is_on_the_screen_and_leaving_takes_two() {
        let p = Play { drill: MATCH, matches: 1, quarter: 2, left: 70.0, runs: 1, phase: margins::play::SET, outs: [2, 1], ..Default::default() };
        for size in [(1280.0, 720.0), (2560.0, 1080.0), (1024.0, 768.0), (3840.0, 2160.0)] {
            for (watches, n) in [(false, 10), (true, 8)] {
                let g = Game { p: &p, camera: "BROADCAST", watches, league: watches, live: false, others: &[] };
                let mut s = Pause::default();
                let mut out = Vec::new();
                s.draw(&mut out, &g, size, None, true, 1.0);
                assert_eq!(s.list.len(), n);
                assert!(s.places.iter().all(|(r, _)| r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1), "{size:?}");
                for d in s.list.clone() {
                    assert!(s.takes(d) == !matches!(d, Does::Leave | Does::Sims), "{d:?}");
                    s.takes(Does::Back);
                }
                // Where to go: its own list, and there and back again.
                s.takes(Does::Sims);
                s.draw(&mut out, &g, size, None, true, 1.0);
                assert_eq!(s.list.len(), 5);
                assert!(s.places.iter().all(|(r, _)| r[0] + r[2] <= size.0 && r[1] + r[3] <= size.1), "{size:?}");
                assert!(s.takes(Does::Sim(To::Drive)) && !s.takes(Does::Sim(To::End)) && s.takes(Does::Sim(To::End)));
                assert!(!s.takes(Does::Back));
                s.draw(&mut out, &g, size, None, true, 1.0);
                assert!(s.list.len() == n && s.list[s.row] == Does::Sims);
                assert!(!s.takes(Does::Leave) && s.takes(Does::Leave));
                s.takes(Does::Row(0));
                assert!(!s.takes(Does::Leave));
            }
        }
    }
}
