//! Things to choose from that show what they are ([`crate::shelf`]): a small live picture each, its name below it.

use super::pages::P;
use super::{Do, Office};
use crate::kit::{BONE, C, Face, INK, LIT, PANEL, ROW};
use crate::shelf::Want;

/// How high the name below a picture is, and how high a place is at the least and at the most.
const NAME: f32 = 22.0;
const LEAST: f32 = 96.0;
const MOST: f32 = 280.0;
/// Behind a picture.
const BACK: C = [27, 28, 33];

/// One of them: what pressing it does, its name, whether it is the one there is now, and what there is to see.
pub type Choice<'a> = (Do, &'a str, bool, Option<Want>);

impl Office {
    /// All of these in a box, `cols` side by side; if there are more than fit, the list goes on with the wheel. Where they
    /// end.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn shown(&mut self, p: &mut P, id: u8, list: &[Choice], x: f32, y: f32, w: f32, h: f32, cols: usize) -> f32 {
        let gap = 8.0;
        let all = list.len().div_ceil(cols).max(1);
        let high = ((h + gap) / all as f32 - gap).clamp(LEAST, MOST);
        let rows = (((h + gap + 0.5) / (high + gap)) as usize).clamp(1, all);
        let first = if rows < all { self.from(all, rows) } else { 0 };
        let one = (w + gap) / cols as f32 - gap;
        for (i, (d, name, own, want)) in list.iter().enumerate().skip(first * cols).take(rows * cols) {
            let j = i - first * cols;
            let (cx, cy) = (x + (j % cols) as f32 * (one + gap), y + (j / cols) as f32 * (high + gap));
            let lit = p.place(*d, cx, cy, one, high);
            p.rect(cx, cy, one, high - NAME, if lit { ROW } else { BACK }, 1.0);
            p.rect(cx, cy + high - NAME, one, NAME, if lit { LIT } else if *own { BONE } else { PANEL }, 1.0);
            p.fit(Face::Bold, 11.0, &name.to_uppercase(), cx + 8.0, cy + high - NAME * 0.5, one - 14.0, if lit || *own { INK } else { BONE });
            if let Some(want) = want {
                let k = p.k;
                self.shelf.shows([cx + 2.0, cy + 2.0, one - 4.0, high - NAME - 3.0].map(|v| v * k), (id, i as u16), want.clone(), lit);
            }
            if lit || *own {
                p.frame(cx, cy, one, high, 2.4, if lit { LIT } else { BONE });
            }
        }
        if rows < all {
            self.more_(p, all, first, rows, x + w + 10.0, y, rows as f32 * (high + gap) - gap);
        }
        y + rows as f32 * (high + gap)
    }
}
