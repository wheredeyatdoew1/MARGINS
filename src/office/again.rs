//! A play out of a game's list, to be seen ([`crate::recap`]): while it is being played again the page says so.

use super::pages::P;
use super::{Do, Office, Page};
use crate::kit::{BONE, DIM, Face, INK, LINE, LIT, PANEL, RED};
use crate::recap::{Ask, seen};
use margins::league::League;
use margins::league::record::Snap;

impl Office {
    /// The plays of a game so far.
    pub(super) fn plays_of(l: &League, game: u32) -> &[Snap] {
        match l.on_air(game) { Some(a) => a.told(), None => l.game(game).and_then(|g| g.played.as_ref()).map_or(&[], |p| &p.snaps) }
    }
    /// This play of it.
    pub(super) fn again(&mut self, game: u32, k: u16) {
        let Some(l) = &self.l else { return };
        let plays = Self::plays_of(l, game);
        let Some(a) = plays.get(k as usize).map(|s| super::tells(l, s)).and_then(|says| Ask::of(l, game, k as usize, says)) else {
            return self.say("THERE IS NO REPLAY OF THIS PLAY");
        };
        self.recap.asks(a, self.scenes.clone(), true);
        if matches!(self.at, Page::Again(..)) { self.at = Page::Again(game, k) } else {
            self.before.push(self.at);
            self.show(Page::Again(game, k));
        }
    }
    pub(super) fn recapped(&mut self, dt: f32) {
        if !matches!(self.at, Page::Again(..)) {
            if self.recap.ask.is_some() {
                self.recap.ends();
            }
            return;
        }
        if self.recap.there() && !self.recap.runs {
            self.recap.begins();
        }
        self.recap.step(dt);
    }

    pub(super) fn again_page(&mut self, p: &mut P, l: &League, game: u32, k: u16, keys: bool) {
        let plays = Self::plays_of(l, game);
        let next = (k as usize + 1..plays.len()).find(|i| seen(&plays[*i]));
        let big = (k as usize + 1..plays.len()).find(|i| margins::ahead::big(&plays[*i]));
        if !self.recap.runs {
            p.rect(0.0, 0.0, p.w, p.h, INK, 1.0);
            let (x, y, w) = (p.w * 0.5, p.h * 0.44, 560.0);
            let word = if self.recap.fails { "THIS PLAY COULDN'T BE RECREATED" } else { "RECREATING THE PLAY" };
            p.center(Face::Big, 40.0, word, x, y - 70.0, if self.recap.fails { RED } else { BONE });
            if let Some(s) = plays.get(k as usize) {
                p.center(Face::Bold, 14.0, &super::tells(l, s), x, y - 20.0, LIT);
            }
            if self.recap.fails {
                p.center(Face::Mono, 12.0, "EVERY TRY ENDED IN ANOTHER WAY.", x, y + 14.0, DIM);
            } else {
                p.rect(x - w * 0.5, y + 14.0, w, 8.0, LINE, 1.0);
                p.rect(x - w * 0.5, y + 14.0, w * self.recap.done(), 8.0, LIT, 1.0);
                p.center(Face::Mono, 11.0, "PLAYED AGAIN ON THE FIELD UNTIL IT ENDS THE SAME WAY", x, y + 44.0, DIM);
            }
        } else {
            self.recap.over_it((p.w * p.k, p.h * p.k), p.k, false, p.out);
            if self.recap.over() {
                p.rect(0.0, 0.0, p.w, p.h, INK, 0.35);
            }
        }
        let (y, one) = (p.h - 52.0 - 66.0, 230.0);
        let mut list = Vec::new();
        if self.recap.runs {
            list.push((Do::Once, "WATCH AGAIN"));
        }
        if let Some(i) = next {
            list.push((Do::Again(game, i as u16), "NEXT PLAY"));
        }
        if let Some(i) = big.filter(|b| Some(*b) != next) {
            list.push((Do::Again(game, i as u16), "NEXT BIG PLAY"));
        }
        let mut x = p.w - 28.0 - list.len() as f32 * (one + 10.0) + 10.0;
        for (d, word) in list {
            if self.recap.runs && !self.recap.over() {
                p.rect(x - 2.0, y - 2.0, one + 4.0, 50.0, PANEL, 0.6);
            }
            p.button(d, word, x, y, one, 46.0, false);
            x += one + 10.0;
        }
        self.foot(p, keys, &[]);
    }
}
