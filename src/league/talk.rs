//! What people say with a microphone in front of them, after a game. Nothing here is kept: a session is made out of
//! what is written down of the game whenever somebody opens it, from the game's number and theirs, so it says the same
//! thing every time. Every question is about something that really happened, and who answers sounds like themselves.

use super::people::{Line, Person, Uid, Voice};
use super::press::{did, full, nick};
use super::record::{End, quarters};
use super::{Game, League, Played};
use crate::wear;
use russet_core::components::Rng;

/// Who asks: they have names and somebody they work for, and one of them always has a second question.
const PRESS: [(&str, &str); 10] = [
    ("Dana Whitlock", "THE LEDGER"), ("Ruben Achterberg", "THE BEAT"), ("Priya Lindqvist", "THE POCKET"), ("Cass Monteiro", "GRIDIRON WEEKLY"), ("Big Walt Dugan", "LOUD & WRONG"), ("Ines Kowal", "NUMBERS DESK"), ("Theo Barnaby", "THE CHALKBOARD"), ("Mo Falk", "COVERAGE REPORT"), ("Jun Harrow", "TURNOVER DESK"), ("Odette Frame", "FOURTH & LONG"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Asked {
    pub by: &'static str,
    pub from: &'static str,
    pub q: String,
    pub a: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub uid: Uid,
    pub game: u32,
    /// Something to celebrate, or something to explain.
    pub good: bool,
    pub why: String,
    pub asked: Vec<Asked>,
}

type Each = [&'static [&'static str]; 5];
/// Something there is to ask about: how much it matters, whether it is a good thing, the questions, and what each voice
/// says to it.
struct About {
    much: f32,
    good: bool,
    q: &'static [&'static str],
    a: &'static Each,
    n: i32,
}

const TDS: Each = [
    &["I mean, I was mostly in the right place. The others did the hard part, probably.", "I guess it was one of those days. I wouldn't read too much into it."],
    &["Ball came. I went.", "That's what the end zone is for."],
    &["Only {n}? Check again. Felt like more.", "They'll have to change the scoreboard, it isn't built for this."],
    &["Credit to everybody up front. I only have to finish what they start.", "We saw it on film on Wednesday, and it was there today."],
    &["I blacked out. I came to and people were jumping on me.", "I've wanted that since I was six. SIX."],
];
const YARDS: Each = [
    &["It adds up, I suppose. I wasn't counting, honestly.", "Maybe they gave me a little too much room. Maybe they won't next time."],
    &["They left it open.", "Good number. Won't help next week."],
    &["{n}. Say it slowly. {n}.", "I looked at who was covering me and I felt bad for a second. One second."],
    &["The timing was right all day. That is a week of work, not an afternoon.", "When everybody does their piece, the yards come."],
    &["Every time I touched it I thought, this one goes all the way! Every time!", "I couldn't stop! Did you see me? I couldn't stop!"],
];
const LONG: Each = [
    &["I saw a gap and sort of hoped.", "I kept expecting somebody to catch me."],
    &["Ran until there was no more field.", "Nobody there. So I kept going."],
    &["I had time to wave. I was raised better than that. Barely.", "{n} yards, and I was coasting for half of them."],
    &["It's a play we've run a hundred times on Thursdays. Once, it does that.", "One block at the start made it. Look at that block, not at me."],
    &["The noise! Did you hear the noise!", "I was screaming the whole way. The unit's speaker was on. Sorry."],
];
const SACKS: Each = [
    &["I think their tackle slipped once. The others, maybe I was quick.", "We had good coverage, so there was time to get there."],
    &["Went forward. Found somebody.", "They kept holding the ball. So I kept coming."],
    &["I know their passer's name now. We've met enough.", "{n}. I'm thinking of charging rent back there."],
    &["The coverage gives you that. Without them I'm a second late every time.", "You set it up in the first quarter and it pays in the fourth."],
    &["I LOVE that sound. When it all folds up. I love it.", "I wanted the next one before I was up off this one."],
];
const TOOK: Each = [
    &["It came to me, more or less. I'd like to say I read it.", "I had a feeling. I usually ignore those."],
    &["Bad throw. My ball.", "Read it. Took it."],
    &["They threw it at me. At ME. I mean, thank you.", "I knew where it was going before they did."],
    &["We'd seen that look twice before. Third time, you sit on it.", "That's film. That's really all it is."],
    &["I nearly dropped it I was so happy.", "I saw it in the air and everything went quiet. Then everything went very loud."],
];
const GAVE: Each = [
    &["I didn't see the safety. I probably should have. I should have.", "It's hard to explain without it sounding like an excuse. So, yes."],
    &["Bad ball. Mine.", "I threw it to the wrong people. That's the answer."],
    &["You throw as many as I do, a few find new homes.", "I'd throw every one of them again. All right, not the second one."],
    &["That's on me, not on the ones running the routes. I have to be better with it, and I will be.", "I tried to make something out of nothing. Sometimes nothing is the right play."],
    &["Do you think I don't KNOW? I know! I was there!", "I'll see them tonight when I close my eyes. All {n}."],
];
const FUMBLED: Each = [
    &["I had it, and then I wasn't sure I had it, and then I didn't.", "I need to look at how I'm holding it, I think."],
    &["Two hands. Should've had two hands.", "Dropped it. Won't again."],
    &["Somebody got a lucky glove on it. Good for them. Tell their family.", "It wanted to be free. Next question."],
    &["The ball is everybody's work. I let them down there, and I told them so.", "High and tight. You learn it at eight years old and you learn it again today."],
    &["I wanted to disappear. Right there. Into the grass.", "Don't show it to me. I don't want to see it."],
];
const DROPS: Each = [
    &["I might have looked up too early. I think I did.", "They were good throws. I'd like people to know they were good throws."],
    &["Catch the ball. I didn't.", "Hands. That's it."],
    &["The ball was scared of me. It'll come around.", "Ask me about the ones I caught. No? Fine."],
    &["I'll stay after practice every day this week, and it won't be a story any more.", "You flush it. The next one might be the one that wins it."],
    &["I had it! I HAD it! And then... I don't know. I don't know.", "I was already running. In my head I was already in the end zone."],
];
const SACKED: Each = [
    &["I probably held it too long a few times. Not every time. A few."],
    &["Hurts less when you win.", "Get rid of it sooner. I know."],
    &["They got to know me. I'm good company.", "I got up {n} times. Count that."],
    &["That's timing between all of us. Nobody in that room is pointing at anybody else."],
    &["My ears are still ringing. Is somebody talking?"],
];
const CLOSE: Each = [
    &["I wasn't sure until the very end. I'm still a bit unsure.", "It could easily have gone the other way. I try not to think about that."],
    &["Close ones count the same.", "Finish. That's all we said. Finish."],
    &["I like it close. Gives people something to watch.", "Never in doubt. My heart rate is always like this."],
    &["You find out about a team in the last two minutes. I liked what I found out.", "Nobody blinked. That's the thing I'll take home."],
    &["I can't feel my face.", "Never again. No, again! Again next week!"],
];
const FAR: Each = [
    &["It got away from us at some point. I'm not sure which."],
    &["We got beat up.", "They were better at everything. There's your story."],
    &["Enjoy it, because we have their number for next time. I don't forget a number.", "I've erased it. What game?"],
    &["There is no one play. It was all of it, and we'll look at all of it.", "Days like this show you who comes in early on Wednesday."],
    &["Humiliating. Is that what you want? It was humiliating.", "I want to play them again tomorrow. Tomorrow!"],
];
const BACK: Each = [
    &["I thought it was gone, if I'm truthful. Somebody else didn't."],
    &["Down {n}. So what.", "There was time left. We used it."],
    &["We let them have a lead so it would be interesting.", "Being behind is only being ahead with extra steps."],
    &["Nobody raised their voice. We just started doing the simple things again.", "One stop, one score, one stop. You can do that from anywhere."],
    &["I believed the whole time! I told everyone! I was also terrified!"],
];
const SHOCK: Each = [
    &["People had reasons to pick them. I'd have picked them, maybe."],
    &["Don't read previews.", "They forgot to ask us."],
    &["Who was the favorite again? Say it louder.", "I hope they printed those predictions on something soft."],
    &["We never thought of ourselves as anybody's underdog. We thought of the first drive."],
    &["NOBODY BELIEVED IN US. I've waited all week to say that."],
];
const HURTS: Each = [
    &["It's probably nothing. They're looking at it. It might be something."],
    &["It's attached.", "It's metal. They'll weld it."],
    &["You should see what I hit with it.", "Sparks look good on me. That's what my mechanic says."],
    &["The staff will tell me when, and I'll listen. That's their craft, not mine."],
    &["It hurts! What do you want me to say! It hurts and I'm going back in if they let me!"],
];
const ROW: Each = [
    &["I'd rather not say the number out loud."],
    &["{n} straight. Next is {n} plus one."],
    &["Somebody has to stop us. I've looked at the schedule. I don't see who."],
    &["A run like this is made of single weeks. We're proud of this one, and it's over now."],
    &["I don't want it to end. I don't want it to EVER end."],
];
const SLIDE: Each = [
    &["I keep thinking next week, and then it's next week."],
    &["Losing's a habit. Break it."],
    &["Every good story has this chapter. You'll want to have been here for it."],
    &["Nobody is leaving that room. We've had the talks. Now we need the win."],
    &["I can't stand it. I can't STAND it. Next question."],
];
const PLAIN: Each = [
    &["It was all right, I think.", "There were some things, and there were some other things."],
    &["Played. Went home.", "It's a job. I did it."],
    &["You came here to talk to me, so clearly it went well.", "I looked good. Did I look good?"],
    &["I did what the plan asked, and tomorrow we'll see how well.", "Some days you're the story and some days you hold the door."],
    &["I just love being out there. I do. Even when it's like that.", "There's so much I want back. And so much I'd keep!"],
];

fn some<'a>(rng: &mut Rng, l: &[&'a str]) -> &'a str {
    l[(rng.next_u64() % l.len() as u64) as usize]
}

/// Everything about somebody's game that is worth a question. Nothing is asked below a certain number.
fn abouts(l: &League, g: &Game, p: &Played, who: &Person, x: &Line) -> Vec<About> {
    let side = p.who.iter().position(|w| w.contains(&who.uid)).unwrap_or(0);
    let c = g.clubs()[side];
    let by = p.score[side] as i32 - p.score[1 - side] as i32;
    let mut v: Vec<About> = Vec::new();
    let mut add = |yes: bool, much: f32, good: bool, n: i32, q: &'static [&'static str], a: &'static Each| if yes { v.push(About { much, good, q, a, n }) };
    let td = x.touchdowns() as i32;
    let sacks = x.sacks as i32;
    add(td >= 2, 5.0 + td as f32, true, td, &["{n} touchdowns. Walk us through it.", "When did you know it was going to be a {n} touchdown day?"], &TDS);
    add(x.pass_td >= 3, 5.0 + x.pass_td as f32, true, x.pass_td as i32, &["You threw {n} of them for scores today. What were you seeing out there?"], &TDS);
    add(x.recv >= 110, 4.0 + x.recv as f32 * 0.02, true, x.recv, &["{n} yards receiving. Did they ever find you?", "Nobody had an answer for you: {n} yards. Why not?"], &YARDS);
    add(x.rush >= 85, 4.0 + x.rush as f32 * 0.02, true, x.rush, &["{n} yards on the ground. Where was the room?"], &YARDS);
    add(x.pass >= 330, 4.5, true, x.pass, &["{n} yards through the air. How does an arm feel after that?"], &YARDS);
    let long = x.long[0].max(x.long[1]);
    add(long >= 35, 3.5 + long as f32 * 0.02, true, long, &["Talk about the {n} yard one.", "On the {n} yarder, when did you see it open?"], &LONG);
    add(sacks >= 2, 5.0 + sacks as f32, true, sacks, &["{n} sacks. What did you have on them?", "You were in their backfield all day. {n} sacks. How?"], &SACKS);
    add(x.ints >= 1, 5.5 + x.ints as f32, true, x.ints as i32, &["Take us through the interception.", "You had a ball in your hands that wasn't meant for you. How did you get there?"], &TOOK);
    add(x.picked >= 2, 5.0 + x.picked as f32, false, x.picked as i32, &["{n} interceptions. What happened on those?", "They took {n} from you today. Did they show you something new?"], &GAVE);
    add(x.fum >= 1, 4.0 + 1.5 * x.fum as f32, false, x.fum as i32, &["The ball came out. What did you feel there?", "About the fumble."], &FUMBLED);
    add(x.drops >= 2, 3.0 + x.drops as f32, false, x.drops as i32, &["{n} balls went through your hands. Is it a matter of focus?", "There were {n} drops. What do you tell your quarterback?"], &DROPS);
    add(x.sacked >= 5, 3.0, false, x.sacked as i32, &["You were put down {n} times. How are you still standing?"], &SACKED);
    let led = quarters(&p.snaps)[2];
    let behind = led[1 - side] as i32 - led[side] as i32;
    add(by > 0 && behind >= 7, 4.6, true, behind, &["You were down {n} going into the fourth. What was said?"], &BACK);
    add(by != 0 && by.abs() <= 3, 2.5, by > 0, by.abs(), &["It came down to {n}. What is that like from the inside?"], &CLOSE);
    add(by <= -17, 3.6, false, -by, &["{n} points. Where did it get away?"], &FAR);
    let strong = if side == 0 { p.odds.home } else { 1.0 - p.odds.home };
    add(by > 0 && strong < 0.40, 3.4, true, 0, &["Hardly anybody had you winning this. Did you hear about that in the week?"], &SHOCK);
    add(p.hurt.iter().any(|h| h.0 == who.uid), 4.8, false, 0, &["You came off holding the {part}. How is it?"], &HURTS);
    // (How it stood on that day, not how it stands now.)
    let streak = {
        let mut n = 0i32;
        let mut list: Vec<&Game> = l.games.iter().filter(|q| q.has(c) && q.id <= g.id && q.played.is_some() && q.year == g.year).collect();
        list.sort_by_key(|q| (q.week, q.day));
        for q in list {
            n = match q.winner() { Some(w) if w == c => n.max(0) + 1, Some(_) => n.min(0) - 1, None => 0 };
        }
        n
    };
    add(streak >= 4, 3.0, true, streak, &["That's {n} in a row. Do you talk about it in there?"], &ROW);
    add(streak <= -4, 3.0, false, -streak, &["{n} straight now. What is that room like?"], &SLIDE);
    add(true, 0.5, by >= 0, 0, &["How would you sum up today?", "What will you remember of this one?"], &PLAIN);
    v
}

/// Somebody hesitates first; what follows goes on in small letters, unless it is "I" or somebody's name.
fn filled(rng: &mut Rng, v: Voice, t: &str, names: &[&str]) -> String {
    let much = [0.55, 0.05, 0.22, 0.12, 0.30][v as usize];
    if rng.f32() > much {
        return t.into();
    }
    let f = some(rng, match v {
        Voice::Hedging => &["Uhh... ", "Um, ", "Well... ", "Hm. So, "],
        Voice::Brash => &["Ha, ", "Oh, ", "Man, "],
        Voice::Hot => &["Man, ", "Oh, ", "Look, "],
        _ => &["Well, ", "Look, "],
    });
    let first = t.split([' ', ',', '.', '\'']).next().unwrap_or("");
    let keep = first == "I" || names.contains(&first) || first.len() > 1 && first == first.to_uppercase();
    if keep { format!("{f}{t}") } else { format!("{f}{}{}", t[..1].to_lowercase(), &t[1..]) }
}

/// What somebody said after a game.
pub fn session(l: &League, g: &Game, u: Uid) -> Option<Session> {
    let p = g.played.as_ref()?;
    let who = l.p(u);
    let x = p.lines.get(&u).copied().unwrap_or_default();
    let mut list = abouts(l, g, p, who, &x);
    list.sort_by(|a, b| b.much.total_cmp(&a.much));
    list.truncate(4);
    let mut rng = Rng::stream(((u as u64) << 24) ^ g.id as u64, "interview");
    let part = p.hurt.iter().find(|h| h.0 == u).map_or(String::new(), |h| wear::SAID[h.1 as usize % wear::ZONES].to_string());
    let side = p.who.iter().position(|w| w.contains(&u)).unwrap_or(0);
    let mut asked: Vec<Asked> = Vec::new();
    let mut by = (rng.next_u64() % PRESS.len() as u64) as usize;
    for (k, a) in list.iter().enumerate() {
        // (Whoever asked last may have another one.)
        let again = k > 0 && rng.f32() < 0.4;
        if k > 0 && !again {
            by = (by + 1 + (rng.next_u64() % (PRESS.len() as u64 - 1)) as usize) % PRESS.len();
        }
        let put = |t: &str| t.replace("{n}", &a.n.to_string()).replace("{part}", &part);
        let q = put(some(&mut rng, a.q));
        let q = if again { format!("{}{q}", some(&mut rng, &["Following up. ", "One more from me. ", "And if I may. "])) } else if k == 0 && rng.f32() < 0.6 { format!("{}, {}. {q}", who.first, PRESS[by].0.split(' ').next_back().unwrap_or("")) } else { q };
        let voice = who.voice();
        let line = put(some(&mut rng, a.a[voice as usize]));
        asked.push(Asked { by: PRESS[by].0, from: PRESS[by].1, q, a: filled(&mut rng, voice, &line, &[&who.first, &who.short()]) });
    }
    // (The last one is about the others.)
    if rng.f32() < 0.6 {
        let foe = nick(g.clubs()[1 - side]);
        let end = match who.voice() {
            Voice::Hedging => format!("The {foe} are good. I think they're good. We'll see them again, probably."),
            Voice::Blunt => format!("The {foe} play hard. So do we."),
            Voice::Brash => format!("Tell the {foe} I said hello. They know why."),
            Voice::Steady => format!("A lot of respect for the {foe}. They make you earn it."),
            Voice::Hot => format!("The {foe}! Every time! I could play them every week!"),
        };
        by = (by + 3) % PRESS.len();
        asked.push(Asked { by: PRESS[by].0, from: PRESS[by].1, q: format!("A word on the {foe}?"), a: end });
    }
    let good = list.iter().filter(|a| a.much > 1.0).map(|a| if a.good { a.much } else { -a.much }).sum::<f32>() >= 0.0;
    let why = if good { did(&x) } else { super::press::wrong(&x) };
    Some(Session { uid: u, game: g.id, good, why, asked })
}

/// Who there is to hear from after a game: those worth a word, and those with something to answer for.
pub fn heard(l: &League, g: &Game) -> Vec<Session> {
    let Some(p) = &g.played else { return Vec::new() };
    let mut all: Vec<(f32, Session)> = p.who.iter().flatten().filter_map(|u| {
        let x = p.lines.get(u).filter(|x| x.games > 0)?;
        let most = abouts(l, g, p, l.p(*u), x).iter().filter(|a| a.much > 3.9).map(|a| a.much).fold(0.0, f32::max);
        (most > 0.0).then(|| session(l, g, *u).map(|s| (most, s)))?
    }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    // (Three of each at most: nobody stays longer than that.)
    let mut n = [0; 2];
    all.into_iter().map(|x| x.1).filter(|s| { n[s.good as usize] += 1; n[s.good as usize] <= 3 }).collect()
}

/// How many flags there were: for whoever wants to ask about that.
pub fn flags(p: &Played) -> usize {
    p.snaps.iter().filter(|s| s.end == End::Flag).count()
}

/// "Bo Marlowe, Yaks" as it stands under a picture.
pub fn title(l: &League, u: Uid) -> String {
    let p = l.p(u);
    p.club.map_or_else(|| full(p), |c| format!("{}, {}", full(p), nick(c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_answers_for_what_they_did() {
        let mut l = League::found(21);
        (0..8).for_each(|_| drop(l.advance_week()));
        let mut n = 0;
        for g in l.games.iter().filter(|g| g.played.is_some()) {
            let all = heard(&l, g);
            assert!(!all.is_empty() && all == heard(&l, g));
            n += all.len();
            for s in &all {
                assert!(s.asked.iter().all(|a| (a.q.clone() + &a.a).is_ascii() && !a.a.contains('{') && !a.q.contains('{')), "{s:?}");
            }
            if g.id == 3 && std::env::var("SHOW").is_ok() {
                for s in &all {
                    println!("== {} ({:?}) {} {}", title(&l, s.uid), l.p(s.uid).voice(), if s.good { "WORTH A WORD" } else { "QUESTIONS TO ANSWER" }, s.why);
                    s.asked.iter().for_each(|a| println!("  {} ({}): {}\n    {}", a.by, a.from, a.q, a.a));
                }
            }
        }
        assert!(n > 90);
        assert_eq!(filled(&mut Rng(3), Voice::Blunt, "Two hands.", &[]), "Two hands.");
    }
}
