//! Along the lower edge of a game's picture, as on television: how the other games of the league stand, and what just
//! happened in one of them.

use crate::kit::{BONE, C, DIM, Face, INK, LIT, Out, PANEL, ROW, center, comes, fit, mid, rect, see, wide};
use crate::office::live;
use crate::office::pages::{color, short, tells};
use margins::league::League;
use margins::league::live::Air;
use margins::league::record::Snap;

/// How high it is (at 1080 lines).
pub const HIGH: f32 = 36.0;
/// How long each page of it stays, and how long something that just happened does (s).
const PAGE: f32 = 9.0;
const NEWS: f32 = 11.0;

pub struct Score {
    pub clubs: [(&'static str, C); 2],
    pub score: [u32; 2],
    pub when: String,
    pub on: bool,
}

#[derive(Default)]
pub struct Ticker {
    rows: Vec<Score>,
    /// What just happened, whose colour it has, and since when.
    news: Option<(String, C, f32)>,
    t: f32,
    /// When the rows were last looked up.
    old: f32,
}

/// One of the other games as the ticker shows it.
fn row(l: &League, a: &Air) -> Option<Score> {
    let g = l.game(a.game)?;
    let s = a.stands();
    Some(Score { clubs: g.clubs().map(|c| (short(c), color(c))), score: s.score, when: live::when(&s), on: true })
}

impl Ticker {
    pub fn clear(&mut self) {
        *self = Ticker::default();
    }
    pub fn there(&self) -> bool {
        !self.rows.is_empty() || self.news.is_some()
    }

    /// Looks at the league, a few times a second. `but`: the game that is on the screen.
    pub fn look(&mut self, l: &League, but: u32, dt: f32) {
        self.t += dt;
        self.old -= dt;
        if let Some(n) = &mut self.news {
            n.2 += dt;
        }
        self.news.take_if(|n| n.2 > NEWS);
        if self.old > 0.0 {
            return;
        }
        self.old = 0.25;
        self.rows = l.live.air.iter().filter(|a| a.game != but).filter_map(|a| row(l, a)).collect();
        // (And what is over already, of today.)
        self.rows.extend(l.games.iter().filter(|g| g.week == l.week && g.day == l.day && g.id != but).filter_map(|g| {
            let p = g.played.as_ref()?;
            Some(Score { clubs: g.clubs().map(|c| (short(c), color(c))), score: p.score, when: "FINAL".into(), on: false })
        }));
    }

    /// Something happened in another game.
    pub fn hears(&mut self, l: &League, game: u32, s: &Snap) {
        let Some(g) = l.game(game) else { return };
        let c = g.clubs();
        self.news = Some((format!("{} AT {}: {}", short(c[1]), short(c[0]), tells(l, s)), color(c[s.side as usize & 1]), 0.0));
    }

    pub fn draw(&self, out: &mut Out, size: (f32, f32), k: f32) {
        let h = HIGH * k;
        let y = size.1 - h;
        let cy = y + h * 0.5;
        rect(out, 0.0, y, size.0, h, see(PANEL, 0.96));
        rect(out, 0.0, y, size.0, (2.0 * k).round().max(1.0), see(LIT, 0.8));
        let t = Face::Bold.at(13.0 * k);
        // What just happened takes all of it.
        if let Some((word, c, age)) = &self.news {
            let from = out.len();
            let tag = wide(t, "OTHER GAME") + 40.0 * k;
            rect(out, 0.0, y, tag, h, see(*c, 1.0));
            center(out, t, "OTHER GAME", tag * 0.5, cy, see(crate::kit::on(*c), 1.0));
            let f = fit(t, word, size.0 - tag - 60.0 * k);
            mid(out, f, word, tag + 22.0 * k, cy, see(BONE, 1.0));
            comes(out, from, [0.0, y, size.0, h], *age, NEWS - age, k, LIT);
            return;
        }
        let tag = wide(t, "SCORES") + 40.0 * k;
        rect(out, 0.0, y, tag, h, see(LIT, 1.0));
        center(out, t, "SCORES", tag * 0.5, cy, see(INK, 1.0));
        let one = 300.0 * k;
        let fits = (((size.0 - tag) / one) as usize).max(1);
        let pages = self.rows.len().div_ceil(fits).max(1);
        let page = (self.t / PAGE) as usize % pages;
        let since = if pages > 1 { self.t % PAGE } else { 9.0 };
        let from = out.len();
        for (i, r) in self.rows.iter().skip(page * fits).take(fits).enumerate() {
            let mut x = tag + one * i as f32 + 16.0 * k;
            for s in 0..2 {
                let ahead = r.score[s] >= r.score[1 - s];
                rect(out, x, y + 9.0 * k, 5.0 * k, h - 18.0 * k, see(r.clubs[s].1, 1.0));
                x += 12.0 * k;
                x += mid(out, t, r.clubs[s].0, x, cy, see(if ahead { BONE } else { DIM }, 1.0)) + 8.0 * k;
                x += mid(out, Face::Big.at(18.0 * k), &r.score[s].to_string(), x, cy, see(if ahead { LIT } else { DIM }, 1.0)) + 14.0 * k;
            }
            mid(out, Face::Mono.at(11.0 * k), &r.when, x, cy, see(if r.on { BONE } else { DIM }, 1.0));
            rect(out, tag + one * (i + 1) as f32 - 2.0 * k, y + 8.0 * k, k.max(1.0), h - 16.0 * k, see(ROW, 1.0));
        }
        comes(out, from, [tag, y, size.0 - tag, h], since, if pages > 1 { PAGE - since } else { 9.0 }, k, LIT);
    }
}
