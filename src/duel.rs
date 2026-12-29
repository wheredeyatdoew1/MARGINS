//! The versus screen's picture: two clubs against each other, each with its wall, a unit and its pilot. The clubs next to
//! them in the list are made while the menu shows, so that they are there at once.

use crate::menu::Menu;
use crate::stand::{self, Bot, Man, Slot};
use glam::{Quat, Vec3};
use margins::crew::{Look, Suit};
use margins::decor;
use margins::forge::{HIP, PROUD, Paint, Pose, SQUADS, STAND};
use margins::unit::Bent;
use russet_render::Renderer;
use margins::stage::CLUBS;
use russet_render::inset::{Inset, Model, Piece};
use std::collections::BTreeMap;

#[derive(Default)]
struct Side {
    wall: Slot<()>,
    bot: Slot<Bot>,
    man: Slot<(Man, Pose)>,
}

#[derive(Default)]
pub struct Duel {
    ground: Slot<()>,
    shade: Slot<()>,
    sides: BTreeMap<u32, Side>,
}

/// What stands where: which club's, and what of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Wall,
    Bot,
    Pilot,
}

fn whole(m: Model) -> (Model, ()) {
    (m, ())
}

impl Duel {
    /// Has those made that aren't there yet: these two first, the rest once they are.
    pub fn ask(&mut self, clubs: [u32; 2]) {
        self.ground.ask(1, || whole(decor::ground()));
        self.shade.ask(1, || whole(decor::shade([0x06, 0x07, 0x07])));
        for c in clubs {
            self.sides.entry(c).or_default().ask(c as usize);
        }
        if self.there(clubs) {
            // (One club at a time: the next ones on either side.)
            let n = CLUBS.len() as u32;
            let near = [1, n - 1, 2, n - 2].into_iter().flat_map(|by| clubs.map(|c| (c + by) % n));
            if let Some(c) = near.into_iter().find(|c| self.sides.get(c).is_none_or(|s| !s.there())) {
                self.sides.entry(c).or_default().ask(c as usize);
            }
        }
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        self.ground.take(r, all);
        self.shade.take(r, all);
        for s in self.sides.values_mut() {
            s.wall.take(r, all);
            s.bot.take(r, all);
            s.man.take(r, all);
        }
    }

    pub fn there(&self, clubs: [u32; 2]) -> bool {
        self.ground.there() && self.shade.there() && clubs.iter().all(|c| self.sides.get(c).is_some_and(|s| s.there()))
    }

    pub fn picture(&self, menu: &Menu, size: (f32, f32), clock: f32) -> Option<Inset> {
        let (g, _) = self.ground.get()?;
        let mut pieces = vec![Piece { model: g, part: [0, u32::MAX], ..Default::default() }];
        for (what, club, x, z, yaw) in menu.stands() {
            let Some(s) = self.sides.get(&club) else { continue };
            let at = Vec3::new(x, 0.0, z);
            // (They don't breathe in step.)
            let t = clock + club as f32 * 1.7;
            match what {
                What::Wall => pieces.extend(s.wall.get().map(|(model, _)| Piece { model, part: [0, u32::MAX], at, ..Default::default() })),
                What::Bot => {
                    if let (Some((m, b)), Some((_, (_, pose)))) = (s.bot.get(), s.man.get()) {
                        let places = b.unit.places(&Bent::posed(&b.kit, pose, t), at, Quat::from_rotation_y(yaw));
                        pieces.extend(b.unit.pieces(m, &places));
                        pieces.extend(self.shade(at, 1.0));
                    }
                }
                What::Pilot => {
                    if let Some((m, (p, _))) = s.man.get() {
                        pieces.extend(p.pieces(m, at, yaw, 0, t));
                        pieces.extend(self.shade(at, 0.62));
                    }
                }
            }
        }
        let mut view = menu.view();
        // (On a wide window as much from side to side as there is wall.)
        view.fov_y_deg = 2.0 * ((view.fov_y_deg.to_radians() * 0.5).tan() * (1.78 / (size.0 / size.1.max(1.0))).min(1.0)).atan().to_degrees();
        let mut i = stand::lit([size.0, size.1], view, [10, 12, 11], pieces);
        i.key = Vec3::new(0.80, 0.52, 0.30);
        i.ink_wide = 0.0030;
        Some(i)
    }

    fn shade(&self, at: Vec3, scale: f32) -> Option<Piece> {
        self.shade.get().map(|(model, _)| Piece { model, part: [0, u32::MAX], at: at + Vec3::Y * 0.004, scale, ..Default::default() })
    }
}

impl Side {
    fn there(&self) -> bool {
        self.wall.there() && self.bot.there() && self.man.there()
    }

    fn ask(&mut self, c: usize) {
        self.wall.ask(1, move || whole(decor::wall(c)));
        let number = Look::star(c);
        self.bot.ask(1, move || {
            let spec = SQUADS[c].iter().find(|s| s.0 == number).unwrap_or(&SQUADS[c][0]).1;
            stand::bot(spec, &Paint::club(c, false), number, 0.0036)
        });
        self.man.ask(1, move || {
            let (look, temper) = Look::regular(c, number);
            let temper = temper.unwrap_or(0);
            let p = Paint::club(c, false);
            let (m, man) = stand::man(&look, &Suit([p.base, p.second, p.third]), temper, c, &[0]);
            // (As they are, their unit stands.)
            (m, (man, [HIP, STAND, PROUD, PROUD][temper as usize % 4]))
        });
    }
}
