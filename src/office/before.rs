//! Before a game that somebody only watches: who the two are, how they have done, who starts for them and who is worth
//! an eye. From here it kicks off.

use super::pages::{EDGE, P, color, name, second, short, worth};
use super::{Do, Office, Page};
use crate::kit::{BONE, DIM, Face, INK, LIME, PANEL, RED, ROW, on};
use margins::league::people::{Person, Pos, Uid};
use margins::league::{DAYS, HALVES, League, STARTS, week_name, week_short};
use margins::stage::CLUBS;

/// How a club has done so far, in a game: points for and against, yards by passing and by running, and balls lost.
fn means(l: &League, c: u8) -> [f32; 5] {
    let mut sum = [0.0f32; 5];
    let mut n = 0.0;
    for g in l.games.iter().filter(|g| g.has(c)) {
        let Some(q) = &g.played else { continue };
        let k = g.side(c);
        let t = &q.totals[k];
        for (s, v) in sum.iter_mut().zip([q.score[k] as f32, q.score[1 - k] as f32, t.pass as f32, t.rush as f32, t.away as f32]) {
            *s += v;
        }
        n += 1.0;
    }
    sum.map(|s| if n > 0.0 { s / n } else { 0.0 })
}

/// "3RD IN TIDE".
fn stands(l: &League, c: u8) -> String {
    let h = l.half(c);
    let n = l.table_of(h).iter().position(|r| r.club == c).unwrap_or(0) + 1;
    let nth = match n { 1 => "1ST".into(), 2 => "2ND".into(), 3 => "3RD".into(), n => format!("{n}TH") };
    if l.rules.halves == 1 { format!("{nth} OF {}", l.rules.clubs) } else { format!("{nth} IN {}", HALVES[h]) }
}

impl Office {
    pub(super) fn before_it(&mut self, p: &mut P, l: &League, id: u32, keys: bool) {
        let (x, w) = (EDGE, p.w - 2.0 * EDGE);
        let Some(g) = l.game(id).filter(|g| g.played.is_none()) else {
            p.t(Face::Mono, 14.0, "THAT ONE IS OVER.", x, 80.0, DIM);
            return self.foot(p, keys, &[]);
        };
        let two = g.clubs();
        let (top, h) = (26.0, 196.0);
        let mid = x + w * 0.5;
        // The two of them.
        for (i, c) in two.into_iter().enumerate() {
            let cx = if i == 0 { x } else { mid };
            p.rect(cx, top, w * 0.5, h, color(c), 1.0);
            p.rect(cx, top + h - 8.0, w * 0.5, 8.0, second(c), 1.0);
            let ink = on(color(c));
            p.logo(c, if i == 0 { x + 112.0 } else { x + w - 112.0 }, top + h * 0.48, 168.0);
            let r = l.record(c);
            let run = if r.streak.abs() > 1 { format!(" / {} {}", if r.streak > 0 { "WON" } else { "LOST" }, r.streak.abs()) } else { String::new() };
            let say = format!("{} / {}{run}", r.text(), stands(l, c));
            let what = format!("{} / {}", CLUBS[c as usize].town, if i == 0 { "HOME" } else { "AWAY" });
            if i == 0 {
                p.t(Face::Mono, 13.0, &what, x + 222.0, top + 46.0, ink);
                p.t(Face::Big, 60.0, name(c), x + 222.0, top + 96.0, ink);
                p.t(Face::Bold, 14.0, &say, x + 222.0, top + 148.0, ink);
            } else {
                p.right(Face::Mono, 13.0, &what, x + w - 222.0, top + 46.0, ink);
                p.right(Face::Big, 60.0, name(c), x + w - 222.0, top + 96.0, ink);
                p.right(Face::Bold, 14.0, &say, x + w - 222.0, top + 148.0, ink);
            }
        }
        p.rect(mid - 92.0, top + 38.0, 184.0, h - 84.0, INK, 1.0);
        p.center(Face::Big, 44.0, "VS", mid, top + 78.0, LIME);
        p.center(Face::Mono, 11.0, &format!("{} / {}", week_name(g.week), &DAYS[g.day as usize % 7][..3]), mid, top + 122.0, BONE);
        // Who starts, on either side; in the middle what there is to compare.
        let y = top + h + 26.0;
        let bottom = p.h - 76.0;
        let cw = (w * 0.27).min(520.0);
        let side = (w - 2.0 * cw - 56.0).max(300.0);
        for (i, c) in two.into_iter().enumerate() {
            self.starters(p, l, c, if i == 0 { x } else { x + w - cw }, y, cw, bottom);
        }
        let mx = x + cw + 28.0;
        self.compares(p, l, two, mx, y, side, bottom - 74.0);
        let one = (side - 24.0) / 4.0;
        p.button(Do::Watch(id), "KICK OFF", mx, bottom - 54.0, 2.0 * one, 54.0, true);
        p.button(Do::Sim(id), "QUICK SIM", mx + 2.0 * one + 12.0, bottom - 54.0, one, 54.0, false);
        p.button(Do::Back, "BACK", mx + 3.0 * one + 24.0, bottom - 54.0, one, 54.0, false);
        self.foot(p, keys, &[]);
        self.small_window(p, l);
    }

    #[allow(clippy::too_many_arguments)]
    fn starters(&mut self, p: &mut P, l: &League, c: u8, x: f32, y: f32, w: f32, bottom: f32) {
        // Three to watch, as they are.
        let sheet: Vec<Uid> = l.club(c).sheet.iter().take(STARTS).copied().collect();
        let best = |ours: &dyn Fn(Pos) -> bool| sheet.iter().copied().filter(|u| ours(l.p(*u).pos)).max_by_key(|u| worth(l, l.p(*u)));
        let three = [best(&|q| q == Pos::Passer), best(&|q| q.attacks() && q != Pos::Passer), best(&|q| !q.attacks() && !matches!(q, Pos::Kicker | Pos::Punter))];
        let fw = (w - 20.0) / 3.0;
        let fh = (fw * 0.92).min((bottom - y) * 0.24);
        for (i, u) in three.into_iter().flatten().enumerate() {
            let fx = x + i as f32 * (fw + 10.0);
            let q = l.p(u);
            let lit = p.place(Do::Open(Page::Person(u)), fx, y, fw, fh + 44.0);
            p.rect(fx, y, fw, fh + 44.0, if lit { LIME } else { PANEL }, 1.0);
            self.face(p, l, u, crate::pilot::GOOD, [fx, y, fw, fh]);
            p.rect(fx, y + fh, fw, 4.0, color(c), 1.0);
            let ink = if lit { INK } else { BONE };
            p.fit(Face::Bold, 12.0, &q.brief(), fx + 8.0, y + fh + 17.0, fw - 16.0, ink);
            p.t(Face::Mono, 10.0, q.pos.short(), fx + 8.0, y + fh + 34.0, if lit { INK } else { DIM });
            p.right(Face::Big, 18.0, &worth(l, q).to_string(), fx + fw - 8.0, y + fh + 32.0, ink);
        }
        let y = y + fh + 74.0;
        p.head("THEY START", x, y, w);
        // The attack on the left, the defense on the right, the kickers below.
        let (mut a, d): (Vec<Uid>, Vec<Uid>) = sheet.iter().copied().filter(|u| !matches!(l.p(*u).pos, Pos::Kicker | Pos::Punter)).partition(|u| l.p(*u).pos.attacks());
        let mut d = d;
        for list in [&mut a, &mut d] {
            list.sort_by_key(|u| l.p(*u).pos as u32);
        }
        a.extend(sheet.iter().copied().filter(|u| l.p(*u).pos == Pos::Kicker));
        d.extend(sheet.iter().copied().filter(|u| l.p(*u).pos == Pos::Punter));
        let most = a.len().max(d.len()).max(1);
        let one = ((bottom - y - 22.0) / most as f32).min(34.0);
        let hw = (w - 12.0) * 0.5;
        for (k, list) in [a, d].into_iter().enumerate() {
            let lx = x + k as f32 * (hw + 12.0);
            for (i, u) in list.into_iter().enumerate() {
                let q = l.p(u);
                let yy = y + 20.0 + i as f32 * one;
                let lit = p.row(Do::Open(Page::Person(u)), lx, yy, hw, one - 3.0, i % 2 == 0);
                let m = yy + (one - 3.0) * 0.5;
                let (ink, dim) = if lit { (INK, INK) } else { (BONE, DIM) };
                p.t(Face::Mono, 10.0, q.pos.short(), lx + 8.0, m, dim);
                p.fit(Face::Bold, 12.0, &q.brief(), lx + 46.0, m, hw - 82.0, if q.hurt().is_some_and(|h| h.1 > margins::wear::SEVERE) && !lit { RED } else { ink });
                p.right(Face::Bold, 12.0, &worth(l, q).to_string(), lx + hw - 8.0, m, dim);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn compares(&self, p: &mut P, l: &League, two: [u8; 2], x: f32, y: f32, w: f32, bottom: f32) {
        let o = l.odds(two[0], two[1]);
        p.head("ODDS", x, y + 6.0, w);
        p.t(Face::Big, 40.0, &format!("{:.0}%", o.home * 100.0), x, y + 50.0, if o.home >= 0.5 { LIME } else { BONE });
        p.right(Face::Big, 40.0, &format!("{:.0}%", 100.0 - (o.home * 100.0).round()), x + w, y + 50.0, if o.home < 0.5 { LIME } else { BONE });
        p.rect(x, y + 80.0, w * o.home - 2.0, 12.0, color(two[0]), 1.0);
        p.rect(x + w * o.home + 2.0, y + 80.0, w * (1.0 - o.home) - 2.0, 12.0, color(two[1]), 1.0);
        // The season in numbers. (The less, the better: against, and lost.)
        let mut y = y + 128.0;
        p.head("PER GAME", x, y, w);
        y += 24.0;
        let m = two.map(|c| means(l, c));
        for (k, word) in ["POINTS", "POINTS AGAINST", "PASSING YARDS", "RUSHING YARDS", "TURNOVERS"].into_iter().enumerate() {
            if y + 44.0 > bottom {
                return;
            }
            let (a, b) = (m[0][k], m[1][k]);
            let less = k == 1 || k == 4;
            let digits = if k >= 4 { 1 } else { 0 };
            let better = |a: f32, b: f32| if (a < b) == less && a != b { LIME } else { BONE };
            p.t(Face::Big, 22.0, &format!("{a:.digits$}"), x, y + 12.0, better(a, b));
            p.right(Face::Big, 22.0, &format!("{b:.digits$}"), x + w, y + 12.0, better(b, a));
            p.center(Face::Mono, 11.0, word, x + w * 0.5, y + 12.0, DIM);
            let s = if a + b > 0.0 { (a / (a + b)).clamp(0.03, 0.97) } else { 0.5 };
            p.rect(x, y + 28.0, w * s - 2.0, 6.0, color(two[0]), 1.0);
            p.rect(x + w * s + 2.0, y + 28.0, w * (1.0 - s) - 2.0, 6.0, color(two[1]), 1.0);
            y += 48.0;
        }
        // When they met before.
        if y + 70.0 > bottom {
            return;
        }
        y += 12.0;
        p.head("WHEN THEY MET", x, y, w);
        y += 18.0;
        let mut met: Vec<(String, [u8; 2], [u32; 2])> = l.games.iter().rev().filter(|g| g.has(two[0]) && g.has(two[1])).filter_map(|g| g.played.as_ref().map(|q| (week_name(g.week), g.clubs(), q.score))).collect();
        met.extend(l.past.iter().rev().filter(|s| s.year < l.year).flat_map(|s| s.games.iter().rev().filter(|g| g.0.contains(&two[0]) && g.0.contains(&two[1])).map(|g| (format!("SEASON {} / {}", s.year, week_short(g.2)), g.0, g.1))));
        let none = met.is_empty();
        if none {
            p.t(Face::Mono, 12.0, "NEVER BEFORE.", x, y + 14.0, DIM);
        }
        // (Room is left for whoever is out.)
        for (when, c, s) in met.into_iter().take(3) {
            if y + 32.0 > bottom {
                break;
            }
            p.rect(x, y, w, 28.0, ROW, 0.5);
            p.t(Face::Mono, 11.0, &when, x + 10.0, y + 14.0, DIM);
            let won = (s[1] > s[0]) as usize;
            p.right(Face::Bold, 13.0, &format!("{} {} - {} {}", short(c[0]), s[0], s[1], short(c[1])), x + w - 26.0, y + 14.0, BONE);
            p.rect(x + w - 14.0, y + 6.0, 6.0, 16.0, color(c[won]), 1.0);
            y += 32.0;
        }
        y = if none { y + 28.0 } else { y } + 24.0;
        if y + 60.0 > bottom {
            return;
        }
        // Who can't: what is wrong with them.
        p.head("OUT HURT", x, y, w);
        y += 18.0;
        let half = (w - 12.0) * 0.5;
        for (i, c) in two.into_iter().enumerate() {
            let lx = x + i as f32 * (half + 12.0);
            let mut out: Vec<&Person> = l.club(c).men.iter().map(|u| l.p(*u)).filter(|q| !q.can_play()).collect();
            out.sort_by_cached_key(|q| std::cmp::Reverse(worth(l, q)));
            if out.is_empty() {
                p.t(Face::Mono, 12.0, "NOBODY", lx, y + 14.0, DIM);
            }
            for (j, q) in out.iter().enumerate() {
                let y = y + j as f32 * 30.0;
                if y + 28.0 > bottom {
                    break;
                }
                p.rect(lx, y, half, 27.0, ROW, 0.5);
                p.rect(lx, y, 4.0, 27.0, color(c), 1.0);
                p.t(Face::Mono, 10.0, q.pos.short(), lx + 14.0, y + 14.0, DIM);
                p.fit(Face::Bold, 12.0, &q.brief(), lx + 48.0, y + 14.0, half - 130.0, BONE);
                p.right(Face::Mono, 10.0, q.hurt().map_or("", |h| margins::wear::NAMES[h.0]), lx + half - 8.0, y + 14.0, RED);
            }
        }
    }
}
