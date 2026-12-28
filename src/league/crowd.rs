//! What people write on their phones while a match goes on. Not a broadcaster's voice: they are casual, unhinged,
//! bitter, devoted or heartbroken, and every one of them is about the play that has just happened. How many there are
//! says as much as what they say: most plays get nothing, and a touchdown sets all of them off.

use super::League;
use super::people::Uid;
use super::record::{End, NONE, Snap};
use crate::stage::CLUBS;
use russet_core::components::Rng;

/// Seconds between one and the next, when there are many at once.
pub const APART: f32 = 0.28;

#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    pub handle: &'static str,
    pub text: String,
}

const HANDLES: [&str; 26] = [
    "@gridironghoul", "@punt_enjoyer", "@BigUglyTruther", "@filmroomfraud", "@sundayscaries", "@notafootballguy", "@coldseats_row9", "@third_and_dad", "@rustbucketfan", "@sectionQQ", "@mygrouptext",
    "@halfbeard_hal", "@tunnelvizion", "@SecretlyARef", "@nachos4dinner", "@armchairDC", "@losing_streaker", "@boltsandbones", "@chassis_daddy", "@upper_deck_ghost", "@4thand_long_ago", "@goalpostgoblin", "@muted_tv", "@heartbroken_since", "@wd40enjoyer", "@pilotwatch",
];

/// What the words in a post stand for.
pub struct Cast<'a> {
    /// Whoever had it, whoever threw it, whoever stopped or took it; and the two clubs, the one with the ball first.
    pub ball: &'a str,
    pub passer: &'a str,
    pub other: &'a str,
    pub us: &'a str,
    pub them: &'a str,
}

fn some<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    list[(rng.next_u64() % list.len() as u64) as usize]
}

const TD_PASS: &[&str] = &[
    "{p} to {b} TOUCHDOWN are you KIDDING me", "{b} IN THE END ZONE I JUST SCARED THE DOG", "that throw from {p}. frame it", "i have watched {p} make that throw four times now and i still don't believe it", "{b} was so open i thought the other guys had gone home",
    "touchdown {u}. everyone in this bar just hugged a stranger", "nobody covered {b}. NOBODY. in this league. for money.", "ok {b} you can have my car", "{y}yd td to {b} and {t} are looking at each other like it was somebody else's job", "we do not deserve {p} to {b}", "crying. {b}. touchdown. crying",
    "that's on the secondary. all of it. frame by frame", "{p} threw that before {b} even turned around. sick", "my grandmother could have covered {b} better and she's on a hip chassis",
];
const TD_RUN: &[&str] = &[
    "{b} WALKED IN. WALKED.", "{b} from {y} out and nobody laid a glove on them", "touchdown {u} on the ground like the old days", "{t} run defense is a rumor", "{b} just ran through my whole afternoon", "i felt {b} hit that hole from my couch", "give {b} the ball every play until somebody does something about it",
    "{b} dragged two of them across the line i am going to need a minute", "whoever was supposed to be in that gap: call your mother", "TOUCHDOWN {b}. neighbors are knocking. let them",
];
const PICK: &[&str] = &[
    "PICKED. {o}. thank you {p} very cool", "{p} threw that directly to {o}. directly. eye contact and everything", "{o} read that like a children's book", "why would you throw that. {p}. why", "INTERCEPTION {o} OH MY GOD", "{p} has seen {o} before right? they've met?", "i'm not mad at {p} i'm just going to go stand outside",
    "{o} was sitting on that route since tuesday", "turning my phone off. {p} did this", "that ball had {o}'s name on it. literally nobody else's", "{o} you beautiful ball hawk",
];
const PICK_SIX: &[&str] = &["{o} ALL THE WAY BACK. ALL. THE. WAY.", "pick six. {p} chasing {o} down the sideline is going to be in my dreams", "{p} just threw a touchdown to the wrong team", "{o} HOUSE CALL. someone check on {u} fans", "seven points. for them. from {p}. okay.", "i have never seen {o} run that fast in my LIFE"];
const LOST: &[&str] = &[
    "BALL IS OUT BALL IS OUT", "{b} FUMBLED I'M GOING TO BE SICK", "two hands {b}. TWO HANDS.", "{o} punched it clean out. filthy", "{b} had it. {b} did not have it.", "fumble. of course. of course it's a fumble", "the ball is a suggestion to {b}", "{t} ball. {b} is just standing there. somebody hug them or don't",
];
const KEPT: &[&str] = &["{b} fumbled and got it back and took nine years off my life", "ball was on the ground for a full business day", "{b} please. please hold it. please", "recovered it. barely. i saw that {b}"];
const SACK: &[&str] = &[
    "{o} just folded {p} like laundry", "SACK. {o}. good night", "{p} had about half a second there", "whoever is blocking {o}: you aren't", "{p} went down under {o} and i heard it through the tv", "o line is a revolving door today", "{o} is living back there rent free", "{p} get rid of the BALL",
];
const BIG_CATCH: &[&str] = &["{b} for {y}. okay. OKAY.", "{y} yards to {b} who is covering them", "{p} dropped that in a bucket", "how did {b} hang on to that", "{b} just took that off somebody's head", "that's the best ball {p} has thrown all day", "{y} yds. {t} corners need a hug", "stood up on the couch for {b}. still standing"];
const BIG_RUN: &[&str] = &["{b} gone for {y}", "{y} yards on the ground. in this economy", "{b} hit the edge and {t} just waved", "someone tackle {b}. anyone. a fan", "that cut by {b} should need a permit", "{b} ran like the rent was due", "{y} for {b} and looked back twice"];
const DROP: &[&str] = &["{b} had it in both hands. in. both. hands.", "drop. {b}. that was the easiest one all day", "{p} should be allowed to sue {b}", "butter gloves {b} strikes again", "{b} was already thinking about the touchdown dance", "that's a catch in every park in the world {b}"];
const STOPPED: &[&str] = &["STOPPED ON FOURTH. {t} HELD.", "4th and {n} and you get {y}?? that's the call??", "turnover on downs. fire everybody", "{t} defense just stood up. all of it", "went for it. didn't get it. story of {u}", "one yard short of what they needed and miles short of a plan"];
const SAFETY: &[&str] = &["A SAFETY. an actual safety", "two points!! the rarest points there are", "{u} just got tackled in their own end zone i can't breathe", "safety. {t} get two AND the ball. disgusting. beautiful"];
const GOOD: &[&str] = &["{b} moves the chains", "{y} to {b}. quietly good", "first down {u}, tiny fist pump", "{b} again. just always there", "that's {y}. keep doing that. do only that", "solid. {b}. more of this"];
const SMALL: &[&str] = &["another {y} yard {k}. riveting", "{b} for {y}. i pay for this", "snack break timed perfectly, {b} got {y}", "{o} has been in on every tackle i swear", "anyone else just watching {o} instead of the ball", "{b} got up slow. i don't love that"];
const HALF: &[&str] = &[
    "halftime. {s}. i need water and a therapist", "{s} at the half and i have aged a decade", "halftime take: {u} win this by ten. screenshot it", "nobody talk to me until the third quarter ({s})", "that was the longest half of football of my life. {s}", "if {t} come out of the tunnel the same way i'm turning it off (i won't)", "whoever does the halftime oil change on {u}'s line: use the good stuff", "{s}. somehow both teams are losing",
];
const OVER: &[&str] = &["final. {s}. going to bed at whatever time it is", "{s}. told nobody so because nobody asked", "that's it. {s}. see you all next week, same couch", "game over and i'm still standing in the same spot i was in for the fourth quarter", "{s}. print the shirts", "{s}. delete the shirts"];

fn filled(t: &str, c: &Cast, s: &Snap, score: &str) -> String {
    let kind = if s.pass { "pass" } else { "run" };
    t.replace("{b}", c.ball).replace("{p}", c.passer).replace("{o}", c.other).replace("{u}", c.us).replace("{t}", c.them).replace("{y}", &s.yards.abs().to_string()).replace("{n}", &s.togo.to_string()).replace("{k}", kind).replace("{s}", score)
}

fn draw(rng: &mut Rng, lists: &[&'static [&'static str]], n: usize, c: &Cast, s: &Snap, score: &str) -> Vec<Post> {
    let mut out: Vec<Post> = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    for _ in 0..n * 8 {
        if out.len() >= n {
            break;
        }
        let list = lists[(rng.next_u64() % lists.len() as u64) as usize];
        let t = some(rng, list);
        let h = some(rng, &HANDLES);
        // (Nobody says anything about somebody who isn't there, nobody says what has just been said, and nobody twice.)
        let missing = t.contains("{b}") && c.ball.is_empty() || t.contains("{p}") && c.passer.is_empty() || t.contains("{o}") && c.other.is_empty() || t.contains("{y}") && s.yards == 0;
        if missing || used.contains(&t) || out.iter().any(|p| p.handle == h) {
            continue;
        }
        used.push(t);
        out.push(Post { handle: h, text: filled(t, c, s, score) });
    }
    out
}

/// What is written about a play, if anything.
pub fn about(s: &Snap, c: &Cast, rng: &mut Rng) -> Vec<Post> {
    let more = |rng: &mut Rng, lo: usize, hi: usize| lo + (rng.next_u64() % (hi - lo + 1) as u64) as usize;
    let n = match s.weight() {
        0 => (rng.f32() < 0.09) as usize,
        1 => more(rng, 1, 2),
        2 => more(rng, 2, 4),
        _ => more(rng, 6, 9),
    };
    let lists: &[&[&str]] = match s.end {
        End::Touchdown if s.pass => &[TD_PASS],
        End::Touchdown => &[TD_RUN],
        End::PickSix => &[PICK_SIX, PICK],
        End::Picked => &[PICK],
        End::Lost => &[LOST],
        End::Kept => &[KEPT],
        End::Sack => &[SACK],
        End::Dropped => &[DROP],
        End::Safety => &[SAFETY],
        End::Flag => return Vec::new(),
        _ if s.stopped => &[STOPPED],
        _ if s.yards >= 20 && s.pass => &[BIG_CATCH],
        _ if s.yards >= 15 => &[BIG_RUN],
        _ if s.first || s.yards >= 8 => &[GOOD],
        _ => &[SMALL],
    };
    draw(rng, lists, n, c, s, "")
}

/// What everybody writes about play `k` of a game, the same whenever it is asked for; `name`: somebody's last name.
/// With what comes after it, if it was the last one of the half (`next`: the play after it) or of the game.
pub fn heard(l: &League, game: u32, clubs: [u8; 2], k: usize, s: &Snap, next: Option<Option<&Snap>>) -> Vec<Post> {
    let mut rng = Rng::stream(((game as u64) << 12) | k as u64, "crowd");
    let name = |u: Uid| if u == NONE || u as usize >= l.people.len() { "" } else { l.p(u).last.as_str() };
    let own = s.side as usize & 1;
    let [us, them] = [clubs[own], clubs[1 - own]].map(|c| title(&CLUBS[c as usize].name));
    let c = Cast { ball: name(s.ball), passer: name(s.passer), other: name(if s.other != NONE { s.other } else { s.stop }), us: &us, them: &them };
    let mut out = about(s, &c, &mut rng);
    let score = format!("{} {} {} {}", title(&CLUBS[clubs[0] as usize].name), s.score[0], title(&CLUBS[clubs[1] as usize].name), s.score[1]);
    match next {
        Some(None) => out.extend(pause(&score, true, &c, &mut rng)),
        Some(Some(n)) if s.quarter < 3 && n.quarter >= 3 => out.extend(pause(&score, false, &c, &mut rng)),
        _ => {}
    }
    out
}

fn title(s: &str) -> String {
    s.chars().enumerate().map(|(i, c)| if i == 0 { c } else { c.to_ascii_lowercase() }).collect()
}

/// At the half, and when it is over; `score`: "KITES 14 YAKS 10".
pub fn pause(score: &str, over: bool, c: &Cast, rng: &mut Rng) -> Vec<Post> {
    let s = Snap { quarter: 2, left: 0.0, side: 0, down: 1, togo: 10, at: 25, yards: 1, pass: false, passer: 0, ball: 0, stop: 0, other: 0, end: End::Tackled, score: [0; 2], first: false, stopped: false };
    draw(rng, &[if over { OVER } else { HALF }], 5, c, &s, score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_loud_when_something_happens() {
        let c = Cast { ball: "Marlowe", passer: "Pace", other: "Orr", us: "Kites", them: "Yaks" };
        let snap = |end, yards| Snap { quarter: 2, left: 10.0, side: 0, down: 2, togo: 8, at: 40, yards, pass: true, passer: 1, ball: 2, stop: 3, other: 3, end, score: [0; 2], first: yards >= 8, stopped: false };
        let mean = |s: Snap| (0..200).map(|k| about(&s, &c, &mut Rng(k)).len()).sum::<usize>() as f32 / 200.0;
        assert!(mean(snap(End::Tackled, 3)) < 0.2 && mean(snap(End::Touchdown, 40)) > 5.5);
        for k in 0..300 {
            for end in [End::Touchdown, End::Picked, End::PickSix, End::Lost, End::Sack, End::Dropped, End::Tackled, End::Kept, End::Safety] {
                let l = about(&snap(end, 12), &c, &mut Rng(k));
                assert!(l.iter().all(|p| !p.text.contains('{') && p.text.is_ascii()), "{l:?}");
            }
        }
    }
}
