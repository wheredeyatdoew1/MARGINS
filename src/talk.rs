//! What a pilot says when somebody holds a microphone at them, in the bay, with the game half over or just won: a
//! question about what has happened, and an answer the way they talk. The same moment always sounds the same.

/// What there is to talk about.
#[derive(Debug, Clone, Default)]
pub struct Topic {
    /// How many quarters are over (4: all of it), and by how much their side is ahead.
    pub quarter: u32,
    pub ahead: i32,
    /// The one number that says most about their day ("112", "RECEIVING YARDS").
    pub line: Option<(String, String)>,
    /// How bad their unit looks (0 to 1), and its worst part ("LEFT ARM").
    pub worn: f32,
    pub part: String,
    /// The other club.
    pub other: String,
    /// Which of the four tempers they have ([`crate::temper`]), and what tells this moment from others.
    pub temper: u32,
    pub seed: u64,
    /// What was heard in this match already.
    pub said: Vec<String>,
}

/// One thing that is said, and whether it is a question to them.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub asks: bool,
    pub text: String,
}

// (By voice: steady, blunt, brash, hot, hedging.)
type Each = [&'static [&'static str]; 5];

const NUMBER: Each = [
    &["{n} {what}. That's the whole front line's number, not mine.", "We practiced those looks all week. {n} {what} is what that week was worth.", "It's a good start. Nobody remembers {n} {what} if we don't finish."],
    &["{n}. Fine.", "I had room. I used it.", "Ask them. They were closer to it than I'd like."],
    &["{n} {what}? I thought it was more. Check it again.", "They're going to need a bigger board for me.", "Some people work here. I perform here."],
    &["{n}! {n} {what}! And I'm not even TIRED!", "You SAW that! Tell me you saw that!", "I couldn't feel my hands! I still can't! Best day of my LIFE!"],
    &["Is it really {n}? I lost count around two. I was mostly trying not to fall over.", "I kept waiting for somebody to stop me. Nobody did. It was a little scary.", "Honestly I closed my eyes on one of them. Please don't tell the coach."],
];
/// Nobody won.
const TIED: Each = [
    &["It's half of what we came for. We'll go through every play of it on Monday.", "Two sides that wouldn't give. I can respect that, but I don't have to like it."],
    &["Nobody won. That's all there is to say.", "I don't play for level.", "Again. Tomorrow. Same field."],
    &["If there was one more minute, we'd be talking about how I won it.", "Level on the board. Not level where I was standing."],
    &["LEVEL? After ALL of that? Give us another QUARTER!", "I'm not DONE! Is anybody else done? I'm not DONE!"],
    &["At least nobody lost? Is that how it works?", "I looked up at the end and thought the board was broken."],
];

/// The same for whoever plays against the ball.
const STOPS: Each = [
    &["I read it off the last two plays. They showed us the same thing twice.", "The ones in front of me did the hard part. I was just the one who got there.", "{n} {what}. We said nobody gets through the middle, and nobody has."],
    &["They threw it. I was there.", "Saw it. Hit it.", "They keep coming. I keep standing there."],
    &["They keep sending it my way. I'd call that a gift.", "{n} so far. I'm leaving room for more.", "At some point they'll learn my number. It's written on me, twice."],
    &["I HEARD that one! The whole shell RANG!", "{n}! And I want ANOTHER one! Send them ALL!", "I saw it coming from the other side of the FIELD!"],
    &["I guessed. Please don't write that I guessed.", "I was in the wrong place, and it turned out to be the right one.", "It came straight at me. I just didn't move in time."],
];
const AHEAD: Each = [
    &["The {other} will change something at the break. So will we.", "A lead is a loan. You pay it back if you stop working.", "We play the next one like it's nothing to nothing."],
    &["We're up. It isn't over.", "Do it again. That's the plan.", "Less talking, more of that."],
    &["Somebody check on the {other}. Be gentle about it.", "They came all this way to stand and watch me.", "I told my seat it was going to be a short night."],
    &["We are NOT slowing down! Not one bit! Not ONE!", "Do you HEAR that crowd? It comes right through the shell!", "I want them to turn the clock OFF! Let us keep GOING!"],
    &["I'd feel better with more points. I'd feel better with all the points.", "It's going well, so naturally I'm worried.", "I haven't looked at the score. You just told me the score. Oh no."],
];
const BEHIND: Each = [
    &["We know what they're doing now. Knowing it is half of it.", "Nobody in this room has their head down. Look around.", "One stop, one score. It always starts with one."],
    &["We're down. I can count.", "Block better. Catch better. Simple.", "Ask me again in an hour."],
    &["I like a story with a slow beginning.", "Let the {other} enjoy it. I'm coming back for all of it.", "Every great comeback needs somebody good looking in it."],
    &["I'm so MAD! Look at me! This is me being CALM!", "They got LUCKY! Twice! Okay, four times!", "Close my door! I want to go back out there right NOW!"],
    &["It's not great. I've seen worse. I've been in worse. Last week, actually.", "I think I know what I did wrong. It's a list.", "We can still do this. I'm saying that for me as much as for you."],
];
const LEVEL: Each = [
    &["Two good teams. Whoever makes the last mistake loses.", "It comes down to the small things now. I like the small things."],
    &["Even. Good. Makes it honest.", "Next score wins. Let's get it."],
    &["Level. I was being polite.", "I wouldn't want anybody to leave early."],
    &["It's TIED! My heart is going to come out of my SUIT!", "One play! We need ONE play! Give me the BALL!"],
    &["Nobody is winning, so nobody is angry at me yet.", "Could we just call it even and go home? No? All right."],
];
const HURT: Each = [
    &["The {part} is nearly gone. I'll lean on what still works.", "The crew has a few minutes and a torch. I trust them with the {part}."],
    &["{Part} is scrap. The rest runs.", "It still moves. So we still play."],
    &["The {part} has more character now.", "You should see what's left of whoever hit it."],
    &["The {part} is hanging by a WIRE and it STILL works! I LOVE this thing!", "It's screaming at me in there! Every light is RED!"],
    &["The {part} makes a noise now. A new one. I've turned the sound down.", "I press left and it thinks about it. We're both doing our best."],
];
const SOUND: Each = [
    &["It's running clean. The people under that tent don't get thanked enough.", "Good night for it. The unit feels light."],
    &["Hardly a scratch. Yet.", "It runs. I drive."],
    &["Not a mark on it. They can't catch what they can't find.", "Clean paint, clean play. That's a style."],
    &["It feels BRAND NEW! I could go THROUGH somebody!", "Everything's GREEN on my board! EVERYTHING!"],
    &["It's all working. I don't want to say that out loud. I just said it out loud.", "No red lights. I keep looking for them."],
];
const WON: Each = [
    &["Sixty minutes, and nobody took one off. That's the whole secret.", "Enjoy it tonight. Tomorrow it's worth nothing."],
    &["Won. Good night.", "Good team. We were better."],
    &["Was it ever in doubt? It was? For whom?", "Put my name in the large letters. The LARGE ones."],
    &["WE WON! WE WON! Somebody let me out of this thing, I need to HUG somebody!", "That's what I'm TALKING about! That's what I've been talking about all WEEK!"],
    &["We won? We won. I'm going to sit in here a little longer, if that's okay.", "I don't want to move in case it changes."],
];
const LOST: Each = [
    &["They earned it. We'll look at every play of it, and then we'll be better.", "It hurts. It's supposed to."],
    &["Lost. Nothing to add.", "Not good enough. Me first."],
    &["I looked good losing. That's no comfort. It's some comfort.", "The {other} borrowed this one. I'll want it back."],
    &["I can't even TALK about it! Ask me NOTHING! ...What did you want to ask?", "That one's going on my WALL! So I stay ANGRY!"],
    &["I'll be fine. I'm going to go and sit somewhere dark. This is quite dark already.", "Sorry, everybody. We'll try that again next week."],
];

const ASK_NUMBER: &[&str] = &["{n} {what} already. What are you seeing out there?", "We have you down for {n} {what}. How does that happen?", "{n} {what}. Walk us through it."];
const ASK_AHEAD: &[&str] = &["You have the lead. How do you keep it?", "It's your game so far. What's the message in here?"];
const ASK_BEHIND: &[&str] = &["You're chasing the {other}. What has to change?", "Not the start you wanted. What do you tell the others?"];
const ASK_LEVEL: &[&str] = &["Nothing between the two of you. What decides it?", "All level. Who blinks first?"];
const ASK_HURT: &[&str] = &["Your unit has taken a beating. Is it going to hold?", "We saw smoke. How bad is the {part}?"];
const ASK_SOUND: &[&str] = &["How is your unit holding up?", "How does it feel in there tonight?"];
const ASK_WON: &[&str] = &["You beat the {other}. What does it mean?"];
const ASK_TIED: &[&str] = &["Nobody won it tonight. How does that sit with you?", "All that work, and it ends level. What do you make of it?"];
const ASK_LOST: &[&str] = &["A hard one to lose. What do you take from it?"];

/// Which voice a temper has; some of the quiet ones aren't sure of themselves.
fn voice(t: &Topic) -> usize {
    if t.seed % 5 == 2 && t.temper < 2 { 4 } else { t.temper.min(3) as usize }
}

fn sentence(s: &str) -> String {
    // (After the end of one, and at the beginning, letters are large.)
    let mut out = String::with_capacity(s.len());
    let mut first = true;
    for c in s.chars() {
        out.extend(if first && c.is_alphabetic() { c.to_uppercase().collect::<Vec<_>>() } else { vec![c] });
        if c.is_alphanumeric() { first = false } else if matches!(c, '.' | '!' | '?') { first = true }
    }
    out
}

/// What is asked and said, one after the other. `long`: there is time for more than one question.
pub fn talks(t: &Topic, long: bool) -> Vec<Words> {
    let mut seed = t.seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut of = |n: usize| {
        seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        seed ^= seed >> 27;
        (seed % n.max(1) as u64) as usize
    };
    let v = voice(t);
    let (n, what) = t.line.clone().unwrap_or_default();
    let fill = |s: &str| {
        let part = t.part.to_lowercase();
        let large = sentence(&part);
        sentence(&s.replace("{n}", &n).replace("{what}", &what.to_lowercase()).replace("{other}", &t.other).replace("{part}", &part).replace("{Part}", &large))
    };
    let mut out = Vec::new();
    let mut one = |asks: &[&str], says: &Each| {
        // (Nobody is asked or says what was heard before in this match, as long as there is something else.)
        let fresh = |list: &[&str], k: usize| {
            let every = || (0..list.len()).map(|i| fill(list[(k + i) % list.len()]));
            every().find(|s| !t.said.contains(s)).or_else(|| every().next()).unwrap_or_default()
        };
        let (a, b) = (of(asks.len()), of(says[v].len()));
        out.push(Words { asks: true, text: fresh(asks, a) });
        out.push(Words { asks: false, text: fresh(says[v], b) });
    };
    let number = if ["TACKLE", "SACK", "INTERCEPTION", "FORCED"].iter().any(|w| what.starts_with(w)) { &STOPS } else { &NUMBER };
    let hurt = t.worn > 0.45 && !t.part.is_empty();
    if t.quarter >= 4 {
        match t.ahead {
            0 => one(ASK_TIED, &TIED),
            1.. => one(ASK_WON, &WON),
            _ => one(ASK_LOST, &LOST),
        }
        if long && t.line.is_some() {
            one(ASK_NUMBER, number);
        }
        return out;
    }
    if t.line.is_some() {
        one(ASK_NUMBER, number);
        if !long {
            return out;
        }
    } else if hurt && !long {
        one(ASK_HURT, &HURT);
        return out;
    }
    match t.ahead {
        0 => one(ASK_LEVEL, &LEVEL),
        1.. => one(ASK_AHEAD, &AHEAD),
        _ => one(ASK_BEHIND, &BEHIND),
    }
    if long {
        if hurt { one(ASK_HURT, &HURT) } else if t.line.is_none() { one(ASK_SOUND, &SOUND) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever has happened, everybody finds words for it, short enough to be read, and nothing in them is left open.
    #[test]
    fn everybody_has_something_to_say() {
        for seed in 0..400u64 {
            for temper in 0..4 {
                let t = Topic {
                    quarter: 1 + (seed % 4) as u32, ahead: seed as i32 % 29 - 14, line: (seed % 3 != 0).then(|| ("112".into(), if seed % 2 == 0 { "RECEIVING YARDS" } else { "FORCED FUMBLES" }.into())),
                    worn: (seed % 10) as f32 * 0.1, part: "LEFT ARM".into(), other: "Kites".into(), temper, seed: seed.wrapping_mul(77), said: vec![],
                };
                for long in [false, true] {
                    let w = talks(&t, long);
                    assert!(w.len() >= 2 && w.len() <= 6 && w.iter().enumerate().all(|(k, x)| x.asks == (k % 2 == 0)), "{w:?}");
                    assert_eq!(w, talks(&t, long));
                    // (The same question twice in a match gets another answer.)
                    let again = Topic { said: w.iter().map(|x| x.text.clone()).collect(), line: t.line.clone(), part: t.part.clone(), other: t.other.clone(), ..t };
                    assert!(talks(&again, long).iter().zip(&w).all(|(a, b)| a.asks || a.text != b.text));
                    for x in &w {
                        assert!(!x.text.contains(['{', '}']) && x.text.len() < 110 && x.text.is_ascii(), "{}", x.text);
                        assert!(x.text.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit()), "{}", x.text);
                    }
                }
            }
        }
    }
}
