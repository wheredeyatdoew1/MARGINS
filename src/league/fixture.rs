//! A game of a league on a real field: who is on it, in which robots, and what they are like that week. What comes of it
//! goes back with [`League::played`].

use super::people::Uid;
use super::{DRESSED, League};
use crate::cast::{Cast, One};
use crate::coats::{Tag, Words};
use crate::forge::{self, Paint, Spec};
use crate::crew::{Look, Suit};
use crate::stage::{self, CLUBS};
use crate::traits;
use std::path::Path;

/// One who is dressed.
#[derive(Debug, Clone)]
pub struct Dressed {
    pub uid: Uid,
    pub club: u8,
    pub number: u32,
    /// What is written on their unit.
    pub tag: Tag,
    /// "B. MARLOWE"
    pub name: String,
    /// All of it: "BENJAMIN MARLOWE JR."
    pub full: String,
    pub spec: Spec,
    pub paint: Paint,
    pub look: Look,
    pub suit: Suit,
    pub temper: u32,
    /// How worn each part of the unit is just now ([`crate::wear`]).
    pub worn: [f32; crate::wear::ZONES],
}

impl Dressed {
    pub fn of(l: &League, u: Uid) -> Dressed {
        let p = l.p(u);
        let kit = l.kit(p.club);
        Dressed { uid: u, club: p.club.unwrap_or(0), number: p.number, tag: p.tag(), name: p.brief(), full: p.name(), spec: p.spec, paint: kit.paint.on(p.skeleton()), look: p.look, suit: kit.suit(), temper: p.temper, worn: p.worn }
    }
    /// What its robot is called, whichever side it plays on: `kites_72`.
    pub fn robot(&self) -> String {
        format!("{}_{}", CLUBS[self.club as usize].id, self.number)
    }
}

#[derive(Debug, Clone)]
pub struct Fixture {
    /// How long a quarter is (s).
    pub long: f32,
    pub game: u32,
    pub clubs: [u32; 2],
    pub who: [Vec<Dressed>; 2],
    pub cast: Cast,
    /// Out of which book each of them plays.
    pub books: [u32; 2],
}

impl Fixture {
    /// The game with this number, as it would be played now.
    pub fn new(l: &League, id: u32) -> Option<Fixture> {
        let g = l.game(id)?;
        let clubs = g.clubs();
        let mut cast = Cast { game: id, ..Default::default() };
        let worn = l.worn(g);
        cast.likes = [0, 1].map(|side| super::sim::likes(&l.club(clubs[side]).staff));
        let who = [0, 1].map(|side| {
            let kit = l.wears(clubs[side], worn[side]);
            l.club(clubs[side]).sheet.iter().take(DRESSED).enumerate().map(|(k, u)| {
                let p = l.p(*u);
                cast.club[side][k] = One { top: p.top, gap: std::array::from_fn(|t| p.gap_now(t)), worn: p.worn, form: p.form, temper: p.temper, woman: p.woman as u32, left: p.lefty() as u32, uid: *u, nature: p.character as u32 % 12 + 1 + crate::party::JUST * (p.party as u32 % (crate::party::COUNT + 1)) };
                Dressed { paint: kit.paint.on(p.skeleton()), suit: kit.suit(), ..Dressed::of(l, *u) }
            }).collect::<Vec<_>>()
        });
        who.iter().all(|w| w.len() == DRESSED).then_some(Fixture { long: l.rule.long(l.rules.minutes) as f32 * 60.0, game: id, clubs: clubs.map(|c| c as u32), who, cast, books: clubs.map(|c| l.book(c)) })
    }

    pub fn uids(&self) -> [Vec<Uid>; 2] {
        [0, 1].map(|s| self.who[s].iter().map(|d| d.uid).collect())
    }

    /// The field with all of them on it.
    pub fn text(&self, scenes: &Path) -> Result<String, String> {
        let (mut mats, mut parts) = (String::new(), String::new());
        let words = Words::of(self.who.iter().flatten().map(|d| (&d.paint, &d.tag)), &League::folder().unwrap_or_else(std::env::temp_dir));
        for (side, men) in ["home", "away"].iter().zip(&self.who) {
            for d in men {
                let name = format!("{side}_{}", d.robot());
                let kit = forge::build(d.spec);
                mats += &forge::materials(&name, &kit, &d.paint, &d.tag, &words);
                parts += &forge::painted(&name, &kit, Some(&d.paint));
                (mats, parts) = (mats + "\n", parts + "\n");
            }
        }
        stage::field_of(scenes, self.clubs, &mats, &parts)
    }
}

const _: () = assert!(traits::COUNT == 22);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{MATCH, Play, robot, squad};
    use russet_ecs::Entity;

    #[test]
    fn a_league_plays_on_the_field() {
        crate::plug_in();
        let mut l = League::found(5);
        (0..4).for_each(|_| drop(l.advance_week()));
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        let f = Fixture::new(&l, l.games.iter().find(|g| g.week == l.week).unwrap().id).unwrap();
        let s = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), &f.text(&scenes).unwrap()).unwrap();
        let mut app = russet_core::App::from_scene(s).unwrap();
        let (seat, mut p) = app.world.query_ref::<(Entity, &Play)>().next().map(|x| (x.0, *x.1)).unwrap();
        (p.clubs, p.eleven, p.drill, p.auto) = (f.clubs, 1, MATCH, 1);
        app.world.insert(seat, p);
        app.world.insert(seat, f.cast);
        (0..40).for_each(|_| app.frame(1_000_000_000 / 120));
        let parts = app.world.resource::<russet_core::grunge::Parts>().0.clone();
        for side in 0..2 {
            assert_eq!(squad(&parts, side).count(), DRESSED);
            for (k, d) in f.who[side as usize].iter().enumerate() {
                assert!(parts[robot(&parts, true, side, k, crate::wear::Size::of(true, DRESSED)).unwrap()].name.ends_with(&d.robot()));
            }
        }
        let p = *app.world.query_ref::<&Play>().next().unwrap();
        let men: Vec<crate::Athlete> = app.world.query_ref::<&crate::Athlete>().copied().collect();
        assert_eq!(men.len(), 22);
        for a in men {
            let o = f.cast.one(crate::wear::club(&p, &a), a.which as usize);
            assert_eq!((a.temper, a.woman, a.top[traits::SPEED]), (o.temper, o.woman, o.top[traits::SPEED]));
        }
    }

    #[test]
    fn every_match_is_painted_by_the_same_shader() {
        // (Otherwise each new pair of clubs would have a card compile it anew, and every pixel would pay for the lot.)
        use russet_core::material::{Materials, shared};
        crate::plug_in();
        let scenes = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes");
        crate::unit::reads(&scenes);
        let l = League::found(3);
        let mut all: Vec<String> = [[0, 1], [5, 12]].map(|c| stage::field(&scenes, c).unwrap()).into();
        all.extend([1, 12].map(|id| Fixture::new(&l, id).unwrap().text(&scenes).unwrap()));
        let codes: Vec<String> = all.iter().map(|t| {
            let s = russet_core::scene::Scene::load_text(&scenes.join("field.ron").to_string_lossy(), t).unwrap();
            let app = russet_core::App::from_scene(s).unwrap();
            shared(&app.world.try_resource::<Materials>().unwrap().0, false).unwrap().0
        }).collect();
        assert!(codes.iter().all(|c| *c == codes[0]));
        assert!(codes[0].len() < 60_000, "{}", codes[0].len());
    }
}
