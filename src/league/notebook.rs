//! What somebody writes down about their week, and everything that ever happened to them. A page is made from what is
//! kept of that game and nothing else, and its dice come from who they are and the game's number: turning back to an old
//! page always reads the same.

use super::people::{CNF, Day, MOT, Person, SOC, Voice};
use super::press::nick;
use super::week_name;
use crate::wear;
use russet_core::components::Rng;

/// One week in the notebook.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// "SEASON 2, WEEK 5"
    pub when: String,
    /// "W 28-21 AT YAKS"
    pub what: String,
    pub text: Vec<String>,
    pub mood: [f32; 3],
}

/// A list for each voice, in the order of [`Voice`].
type Each = [&'static [&'static str]; 5];

const WON: Each = [
    &["We won. I keep checking that we did.", "So that went fine, I think. We won.", "A win. I don't really know what to do with my hands after one.", "It counts. Someone said it counts, so it counts."],
    &["Won.", "Got it done.", "Win. Next one's already on the wall.", "Beat {foe}. Good."],
    &["Told everybody. Didn't I tell everybody?", "{foe} came in, {foe} went home.", "Somebody frame today.", "We made that look easy because for us it is."],
    &["A good week's work, and it showed.", "We did what we prepared to do.", "A win. The plan held.", "Glad for the room today. They earned that one."],
    &["WE WON. I'm still shaking.", "I hugged the equipment person. I hugged the bus driver.", "I love this game I love this game I love this game.", "I cried a bit in the tunnel. Good crying."],
];
const LOST: Each = [
    &["We lost. I keep going over the parts I was in.", "Not our day. Maybe not mine either.", "I should probably have said something at halftime. I didn't.", "They were better, or we were worse. I can't tell."],
    &["Lost.", "Beaten. No excuse worth the ink.", "{foe} hit first. We let them.", "Bad. Fix it."],
    &["They got lucky and they know it.", "Write the score down somewhere. {foe} will want to remember it when we're done with them.", "Everybody has one of those. I'm allowed one.", "I've had better days than some people have had careers. Today wasn't one."],
    &["We lost, and it was fair.", "Watched the whole thing back before bed. It's never as bad as it feels, or as good.", "Not enough. We'll go again on Wednesday.", "The room was quiet. Quiet is all right, for a night."],
    &["I threw my gloves at a wall. The wall won too.", "I'm so angry I can't spell.", "Don't talk to me. That's a note to myself.", "How do you lose THAT. How."],
];
const DREW: Each = [&["A draw. I didn't know what to do with my face."], &["Tie. Waste of a Sunday."], &["A tie means they couldn't beat me."], &["Level at the end. We'll take what there is to learn."], &["A TIE. Who invented ties. I want a name."]];

const BIG: Each = [
    &["{did}. I had to look at the sheet twice.", "They gave me {did}. It didn't feel like that many.", "Apparently it was {did}. That's a lot, for me."],
    &["{did}. That's the job.", "{did}. Could have been more.", "Sheet says {did}. Fine."],
    &["{did}. Put it on a shirt.", "{did}, and I left some out there. Scary, isn't it.", "{did}. I'd like to thank me."],
    &["{did}. The people around me made that possible.", "{did}. The work in the week does that.", "{did}. I'll enjoy it until midnight, then it's gone."],
    &["{did}!! ME.", "{did}. I called home and just yelled.", "{did}. I'm never going to sleep again."],
];
const FEW: Each = [
    &["{did}. I was there, at least.", "I had {did}. Somebody will say that's fine."],
    &["{did}. Not enough.", "{did}. Next."],
    &["{did}. They were scared to let me near it.", "Only {did}. Ask the ones calling the plays."],
    &["{did}. Some weeks the job is to make room for others.", "{did}. I did what was asked."],
    &["{did}. I wanted more. I always want more.", "{did}?? That's it??"],
];
const WRONG: Each = [
    &["And {wrong}. I'll be thinking about that for a while.", "Also {wrong}, which I'd rather not write down, so I'm writing it down."],
    &["{wrong}. On me.", "Also {wrong}. Unacceptable."],
    &["Yes, {wrong}. Every great painting has a smudge.", "{wrong}. Nobody's going to remember."],
    &["{wrong}. I know why, and it's fixable.", "There was {wrong}. I've seen the film, I know what I did."],
    &["{wrong}. I can still FEEL it.", "And {wrong} and I want to dig a hole and live in it."],
];
const SAT: Each = [
    &["Didn't play. I had a good view. Maybe that's my spot."],
    &["Sat. Hate it.", "Didn't get on. Noted."],
    &["Kept me on the bench. Saving the good stuff, clearly."],
    &["I wasn't on the field today. I took notes for the ones who were."],
    &["Stood there the WHOLE game. Whole. Game."],
];
const SORE: &[&str] = &["The {part} is sparking when I turn over.", "Mechanic says the {part} needs days. Mechanic always says days.", "{part} is held on by hope and two bolts.", "Can't lift the {part} higher than a coffee.", "They took the {part} apart on the table next to mine. You don't want to see your own {part} on a table."];
const FINE: &[&str] = &["Nothing hurts, which makes me suspicious.", "Everything still attached.", "The unit came out clean. Hosed it down myself."];
const DOWN: [&[&str]; 3] = [
    &["Hard to get out of bed for film.", "I did the minimum on Wednesday and nobody noticed. That bothered me more than if they had.", "What is all this for again?"],
    &["I keep hearing the ball before it gets there.", "I ask the coaches things I already know.", "Second-guessed a call I've made a thousand times."],
    &["Ate lunch in the garage. Easier to talk to the robot.", "Didn't answer anybody this week.", "Too many people. Even the good ones."],
];
const UP: [&[&str]; 3] = [
    &["First in the building every day this week.", "I'd practice at midnight if they left the lights on.", "Watched {foe} tape on the train. Missed my stop."],
    &["Everything looks slow. In a good way.", "I know where the ball is going before they do.", "Right now I'd take anybody."],
    &["We all went for noodles after. Fourteen of us, one bill, chaos.", "The room is good. I'd miss this room.", "Taught two of the young ones a card game. They're robbing me."],
];
const LIFE: &[&str] = &[
    "Repainted the left foot. Nobody will notice. I'll know.", "Neighbor's kid asked if the robot sleeps. I said yes. I don't know why I said yes.", "Rain all week.", "Called home. They'd seen it. They had opinions.", "New sheets. Life changing.", "Found a bolt in my shoe. Not mine.", "Somebody keeps eating my yogurt.", "Learned one chord on the guitar. It's the sad one.", "Slept nine hours. Felt illegal.",
    "The bus broke down and we pushed it with the robots. Best part of the week.", "Got recognized at the store. They thought I was somebody else.", "Bought a plant. We'll see.", "Three people sent me the same clip.", "Cleaned the cockpit. Found a sandwich. Won't say how old.", "It's getting dark early.", "Dreamed in plays again.", "The unit hums in B flat now. It used to be B.",
];
const FACED: &[&str] = &["Last time against {foe} it was {then}.", "{foe} again. Last time was {then}.", "I remember {foe}. {then}."];
const END: Each = [
    &["We'll see.", "Anyway.", "I should sleep."],
    &["Done.", "Back to work.", "Lights out."],
    &["Next victim, please.", "You're welcome.", "To be continued. Obviously."],
    &["On to the next one.", "Early start tomorrow.", "One day at a time."],
    &["I can't WAIT for next week.", "Okay. Okay okay okay. Sleep.", "Somebody take my pen away."],
];

fn pick<'a>(rng: &mut Rng, l: &[&'a str]) -> &'a str {
    l[(rng.next_u64() % l.len() as u64) as usize]
}
/// The first letter large, as at the start of a sentence.
pub fn starts(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |x| x.to_uppercase().collect::<String>() + c.as_str())
}

/// "W 28-21 AT YAKS"
pub fn result(d: &Day) -> String {
    let r = match d.score[0].cmp(&d.score[1]) {
        std::cmp::Ordering::Greater => "W",
        std::cmp::Ordering::Less => "L",
        _ => "T",
    };
    format!("{r} {}-{} {} {}", d.score[0], d.score[1], if d.home { "VS" } else { "AT" }, nick(d.foe).to_uppercase())
}

/// Their page for one of the games they were there for ([`Person::days`]).
pub fn page(p: &Person, k: usize) -> Option<Page> {
    let d = p.days.get(k)?;
    let mut rng = Rng::stream(((p.uid as u64) << 24) ^ d.game as u64, "notebook");
    let v = p.voice() as usize;
    let foe = format!("the {}", nick(d.foe));
    let mut text: Vec<String> = Vec::new();
    let put = |t: &str| {
        // (At the start of a sentence, whatever is put in has a large letter.)
        let part = if d.sore < 255 { wear::SAID[d.sore as usize % wear::ZONES].to_string() } else { String::new() };
        let t = t.replace("{foe}", &foe).replace("{did}", &super::press::did(&d.line)).replace("{wrong}", &super::press::wrong(&d.line)).replace("{part}", &part);
        let mut out = String::new();
        let mut new = true;
        for c in t.chars() {
            if new && c.is_alphabetic() {
                out.extend(c.to_uppercase());
                new = false;
            } else {
                out.push(c);
                new = if matches!(c, '.' | '!' | '?') { true } else if c.is_whitespace() { new } else { false };
            }
        }
        out
    };
    let won = d.score[0].cmp(&d.score[1]);
    text.push(put(pick(&mut rng, match won {
        std::cmp::Ordering::Greater => WON[v],
        std::cmp::Ordering::Less => LOST[v],
        _ => DREW[v],
    })));
    if d.line.games == 0 {
        text.push(put(pick(&mut rng, SAT[v])));
    } else {
        let good = d.line.worth();
        if good > 3.0 {
            text.push(put(pick(&mut rng, if good > 13.0 { BIG[v] } else { FEW[v] })));
        }
        if d.line.picked + d.line.fum + d.line.drops >= 2 {
            text.push(put(pick(&mut rng, WRONG[v])));
        }
    }
    if d.sore < 255 {
        text.push(put(pick(&mut rng, SORE)));
    } else if rng.f32() < 0.2 {
        text.push(put(pick(&mut rng, FINE)));
    }
    if let Some(o) = p.days[..k].iter().rev().find(|o| o.foe == d.foe)
        && rng.f32() < 0.6 {
            let then = format!("{}-{}, {}", o.score[0], o.score[1], if o.score[0] > o.score[1] { "us" } else if o.score[0] < o.score[1] { "them" } else { "nobody" });
            text.push(put(&pick(&mut rng, FACED).replace("{then}", &then)));
        }
    // (Whatever is furthest from ordinary gets a line.)
    let m = [MOT, CNF, SOC].into_iter().max_by(|a, b| (d.mood[*a] - 50.0).abs().total_cmp(&(d.mood[*b] - 50.0).abs())).unwrap_or(0);
    if (d.mood[m] - 50.0).abs() > 9.0 {
        text.push(put(pick(&mut rng, if d.mood[m] < 50.0 { DOWN[m] } else { UP[m] })));
    }
    if rng.f32() < 0.65 {
        text.push(put(pick(&mut rng, LIFE)));
    }
    text.push(put(pick(&mut rng, END[v])));
    Some(Page { when: format!("SEASON {}, {}", d.year, week_name(d.week)), what: result(d), text, mood: d.mood })
}

/// Everything that ever happened to them, the newest first: when, and what.
pub fn history(p: &Person) -> Vec<(u32, u32, String)> {
    let mut all: Vec<(u32, u32, String)> = p.notes.iter().map(|n| (n.year, n.week, n.text.clone())).chain(p.honors.iter().map(|n| (n.year, n.week, n.text.clone()))).collect();
    if p.drafted[0] > 0 {
        all.push((p.drafted[0], super::DRAFT, format!("DRAFTED IN ROUND {}, PICK {}", p.drafted[1], p.drafted[2])));
    }
    // (And the days worth remembering.)
    let mut best: Vec<&Day> = p.days.iter().filter(|d| d.line.worth() > 22.0).collect();
    best.sort_by(|a, b| b.line.worth().total_cmp(&a.line.worth()));
    all.extend(best.into_iter().take(6).map(|d| (d.year, d.week, format!("{} ({})", super::press::did(&d.line).to_uppercase(), result(d)))));
    all.sort_by_key(|x| std::cmp::Reverse((x.0, x.1)));
    all
}

/// How somebody of this voice is described.
pub fn sounds(v: Voice) -> &'static str {
    ["HEDGES EVERYTHING", "FEW WORDS", "LOVES A MICROPHONE", "SAYS THE RIGHT THING", "SAYS IT BEFORE THINKING IT"][v as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::League;

    #[test]
    fn an_old_page_reads_the_same() {
        let mut l = League::found(12);
        (0..5).for_each(|_| drop(l.advance_week()));
        let old: Vec<_> = l.people.iter().map(|p| page(p, 1)).collect();
        (0..20).for_each(|_| drop(l.advance_week()));
        let mut all = std::collections::BTreeMap::new();
        for (p, o) in l.people.iter().zip(&old) {
            if o.is_some() {
                assert_eq!(&page(p, 1), o);
            }
            for k in 0..p.days.len() {
                let g = page(p, k).unwrap();
                assert!(g.text.len() >= 2 && g.text.iter().all(|t| t.is_ascii() && !t.contains('{')), "{g:?}");
                *all.entry(g.text.join(" ")).or_insert(0) += 1;
            }
        }
        // (Hardly any two are alike: over a few leagues, since each of them comes out a little differently.)
        let own = |l: &League| {
            let texts: Vec<String> = l.people.iter().flat_map(|p| (0..p.days.len()).filter_map(|k| page(p, k)).map(|g| g.text.join(" "))).collect();
            let n = texts.len();
            (texts.into_iter().collect::<std::collections::BTreeSet<_>>().len(), n)
        };
        let mut sum = own(&l);
        assert_eq!(sum.0, all.len());
        for seed in 13..16 {
            let mut l = League::found(seed);
            (0..25).for_each(|_| drop(l.advance_week()));
            let one = own(&l);
            sum = (sum.0 + one.0, sum.1 + one.1);
        }
        assert!(sum.0 as f32 > sum.1 as f32 * 0.97, "{sum:?}");
        if std::env::var("SHOW").is_ok() {
            for p in l.people.iter().step_by(23) {
                let Some(g) = page(p, 3) else { continue };
                println!("{} ({:?}) {} {}\n  {}", p.name(), p.voice(), g.when, g.what, g.text.join("\n  "));
            }
            println!("{:#?}", history(&l.people[4]));
        }
    }
}
