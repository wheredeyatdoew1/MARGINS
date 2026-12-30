//! The versus screen's picture: two clubs against each other ([`crate::versus`]), each with the best player it has in the
//! match that is to come. The clubs next to them in the list are made while the menu shows, so that they are there at once.

use crate::kit::Out;
use crate::menu::Menu;
use crate::stand::{self, Bot, Man, Slot, key};
use crate::versus::{self, Hero};
use margins::crew::{Look, Suit};
use margins::decor;
use margins::forge::{HIP, PROUD, Paint, Pose, SQUADS, STAND, Spec};
use margins::stage::CLUBS;
use russet_render::inset::Inset;
use russet_render::{Renderer, UiShape};

/// Everything of one club on one side. `of`: which one, which side, and for which match.
#[derive(Default)]
struct One {
    of: Option<(u32, usize, u64, bool)>,
    hero: (Hero, Option<Spec>),
    wall: Slot<()>,
    bot: Slot<Bot>,
    man: Slot<(Man, Pose)>,
}

/// Who stands on a side now, for how long, and how long they have been leaving.
#[derive(Clone, Copy)]
struct Stands {
    club: u32,
    since: f32,
    out: f32,
}

pub struct Duel {
    /// (So many are kept: the two, and the next two either way.)
    all: [One; 10],
    now: [Stands; 2],
}

impl Default for Duel {
    fn default() -> Self {
        Duel { all: Default::default(), now: [Stands { club: u32::MAX, since: 0.0, out: 0.0 }; 2] }
    }
}

impl Duel {
    fn find(&self, club: u32, k: usize) -> Option<&One> {
        self.all.iter().find(|o| o.of.is_some_and(|f| (f.0, f.1) == (club, k)))
    }

    /// Has those made that aren't there yet: these two first, the rest once they are.
    pub fn ask(&mut self, menu: &Menu) {
        let (clubs, n) = (menu.clubs(), CLUBS.len() as u32);
        let list: Vec<(u32, usize, u64, bool)> = [0, 1, n - 1, 2, n - 2].into_iter().flat_map(|by| [0, 1].map(|k| ((clubs[k] + by) % n, k, menu.scene, !menu.seven()))).collect();
        for (i, want) in list.iter().enumerate() {
            let at = self.all.iter().position(|o| o.of == Some(*want)).or_else(|| self.all.iter().position(|o| o.of.is_none_or(|f| !list.contains(&f))));
            let Some(o) = at.map(|at| &mut self.all[at]) else { continue };
            o.ask(*want);
            // (One club at a time after the first two.)
            if i > 0 && !o.there() {
                break;
            }
        }
    }

    pub fn take(&mut self, r: &mut Renderer, all: bool) {
        for o in &mut self.all {
            o.wall.take(r, all);
            o.bot.take(r, all);
            o.man.take(r, all);
        }
    }

    pub fn there(&self, menu: &Menu) -> bool {
        let c = menu.clubs();
        (0..2).all(|k| self.all.iter().any(|o| o.of == Some((c[k], k, menu.scene, !menu.seven())) && o.there()))
    }

    /// Those who are chosen come in as soon as they are there and the ones before them have left.
    pub fn step(&mut self, menu: &Menu, dt: f32) {
        let clubs = menu.clubs();
        for (k, club) in clubs.into_iter().enumerate() {
            let there = self.find(club, k).is_some_and(|o| o.there());
            let s = &mut self.now[k];
            if menu.new_here() && there {
                *s = Stands { club, since: 0.0, out: 0.0 };
            } else if s.club == club {
                (s.since, s.out) = (s.since + dt, 0.0);
            } else {
                s.out += dt;
                if there && (s.out >= versus::LEAVES || s.club == u32::MAX) {
                    *s = Stands { club, since: 0.0, out: 0.0 };
                }
            }
        }
    }

    /// Behind what the menu has drawn, both of them; and over it, what is said of them.
    pub fn draw(&self, size: (f32, f32), clock: f32, u: f32, shapes: &mut Out, insets: &mut Vec<Inset>) {
        let (w, h) = size;
        let half = (w * 0.5).round();
        let mut back = Vec::new();
        for (k, s) in self.now.iter().enumerate() {
            let Some(o) = self.find(s.club, k) else { continue };
            let color = CLUBS.get(s.club as usize).map_or([200; 3], |c| c.color);
            let side = versus::Side { k, since: s.since, out: s.out, clock };
            let man = o.man.get();
            let (x, wide) = if k == 0 { (0.0, half) } else { (half, w - half) };
            let (i, spot) = versus::half(side, [wide, h], color, o.wall.get().map(|x| x.0), o.bot.get().zip(man).map(|((m, b), (_, p))| (m, b, &p.1)), man.map(|(m, p)| (m, &p.0)));
            insets.push(i);
            back.push(UiShape { picture: insets.len() as u32, ..UiShape::panel(x, 0.0, wide, h, 0.0, [255; 4]) });
            versus::tag(shapes, side, &o.hero.0, color, spot.map(|p| [p[0] + x, p[1]]), versus::corner(k, size, u), u);
        }
        versus::floor(&mut back, w, h);
        shapes.splice(0..0, back);
    }
}

impl One {
    fn there(&self) -> bool {
        self.wall.there() && self.bot.there() && self.man.there()
    }

    fn ask(&mut self, want: (u32, usize, u64, bool)) {
        let (c, k) = (want.0 as usize, want.1);
        if self.of != Some(want) {
            let (hero, spec) = Hero::drawn(c, k, want.2, want.3);
            (self.of, self.hero) = (Some(want), (hero, Some(spec)));
        }
        let color = CLUBS.get(c).map_or([200; 3], |x| x.color);
        self.wall.ask(key((c, k)), move || (decor::fade(c, color, k == 0), ()));
        let number = self.hero.0.number;
        let spec = self.hero.1.unwrap_or(SQUADS[c][0].1);
        self.bot.ask(key((c, number)), move || stand::bot(spec, &Paint::club(c, false), number, 0.0022));
        self.man.ask(key((c, number)), move || {
            let (look, temper) = Look::regular(c, number);
            let temper = temper.unwrap_or(0);
            let p = Paint::club(c, false);
            let (m, man) = stand::man(&look, &Suit([p.base, p.second, p.third]), temper, c, &[0]);
            // (As they are, their unit stands.)
            (m, (man, [HIP, STAND, PROUD, PROUD][temper as usize % 4]))
        });
    }
}
