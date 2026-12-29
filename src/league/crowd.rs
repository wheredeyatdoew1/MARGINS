//! What people write on their phones while a match goes on. Not a broadcaster's voice: they are casual, unhinged,
//! bitter, devoted or heartbroken, and every one of them is about the play that has just happened. How many there are
//! says as much as what they say: most plays get nothing, and a touchdown sets all of them off.

use super::League;
use super::people::Uid;
use super::record::{End, Kick, NONE, Snap};
use crate::kicks;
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
const PICK_SIX: &[&str] = &["{o} ALL THE WAY BACK. ALL. THE. WAY.", "pick six. {p} chasing {o} down the sideline is going to be in my dreams", "{p} just threw a touchdown to the wrong team", "{o} HOUSE CALL. someone check on {u} fans", "points. for them. from {p}. okay.", "i have never seen {o} run that fast in my LIFE"];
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
const OUT: &[&str] = &[
    "caught it. beautifully. in the wrong zip code", "{b} caught that with both feet on the wrong side of the paint", "great catch {b}. now do it on the field", "INCOMPLETE?? oh. oh yeah no that foot is way out", "{p} led {b} right into the water coolers", "the sideline is undefeated against {b}",
    "{b} needed one more blade of grass", "that is a catch in the stands", "{b} hung on to it and it doesn't even matter. art", "somebody tell {b} how wide the field is", "he had it!! he just didn't have it HERE",
];
const MISSED_HIM: &[&str] = &["{p} threw that to a version of {b} from another timeline", "incomplete. {b} looked at {p}. {p} looked at the grass", "{b} and {p} are reading different books", "who was that for {p}", "that ball had a nice life. short, but nice"];
const KNOCKED: &[&str] = &["{o} got a hand in there. barely legal. loved it", "{o} said no", "{b} had it for a blink and {o} took it personally", "{o} with the fingertips. pay him in cash", "that's not on {b}, {o} was IN his jersey"];
const LONG_GOAL: &[&str] = &["{f} YARDS. {f}. {b} has a cannon for a shin", "{b} from {f} and it would have been good from the parking lot", "whatever {b}'s leg is made of, buy the company", "{f} yarder. {b} didn't even watch it land", "{b} hit that so hard the ball filed a complaint"];
const GOAL: &[&str] = &["{b} good from {f}. boring. beautiful. boring", "three is three. thank you {b}", "{b} is the only adult on this team", "{f} yards, right down the middle, {b} back to sitting alone on the bench", "{u} settle for three and i have settled for {u}"];
const WINNER: &[&str] = &["{b} AT THE BUZZER. NOBODY TOUCH ME", "{b} FROM {f} WITH THE CLOCK DYING ARE YOU SERIOUS", "KICKERS ARE PEOPLE TOO. {b} FOREVER", "i was on the floor before it even cleared the bar", "name the stadium after {b}. name the street. name the dog", "{t} fans put your coats on"];
const MISS: &[&str] = &["{b} missed it. from {f}. i could have missed it from {f} for free", "wide. of course. of COURSE it's wide", "{b} kicked that at a bird", "you had ONE job {b}. one. it's in the name", "no good. nobody look at {b}. everybody look at {b}", "{u} drove all that way for {b} to do that"];
const DOINK: &[&str] = &["DOINK", "off the post. OFF THE POST. i heard it from here", "{b} hit a pole that is four inches wide. on purpose you'd call that talent", "the post is {t}'s best defender today", "doink. my least favorite sound and i own a parrot"];
const CHOKED: &[&str] = &["{b} had the whole game on that foot. and then he didn't", "to win it. from {f}. no. no no no", "somebody go stand next to {b} please, he's a person", "{t} fans are hugging strangers over a miss", "i'm walking home. i live nine hours away"];
const BLOCK: &[&str] = &["BLOCKED BLOCKED BLOCKED", "{o} ATE THAT KICK", "{o} got a paw up and the whole building shook", "{b} kicked it straight into {o}. thud. art", "{u} special teams should be arrested", "who was blocking {o}. show me the film. no, don't"];
const PUNT: &[&str] = &["PUNT. {f} yards. i'm crying it's so beautiful", "the hang time on {b}. frame it", "a crisp {f} yard punt. this is what the sport is about", "{b} flipped the field and not one of you clapped", "people say punting is giving up. people are wrong. {b}, {f} yards", "do you hear that. that's leather. that's {b}"];
const DEEP: &[&str] = &["DOWNED INSIDE THE TEN. {b} IS AN ARTIST", "{b} put that to sleep on the goal line. {t} live there now", "coffin corner. {b}. chef's kiss. call the museum"];
const BACK: &[&str] = &["{o} brings it back {y} and almost more", "{o} with the ball in space is a public hazard", "{y} yards on the return. {u} coverage was on a coffee break", "one shoe tackle from the house. {o} is SO fast"];
const HOUSE: &[&str] = &["{o} TOOK IT TO THE HOUSE", "ALL THE WAY BACK. {o}. ALL. THE. WAY.", "nobody touched {o}. eleven people had one job", "never kick to {o}. never. write it down. tattoo it", "{o} ran past the kicker so fast {b} caught a cold", "special teams TOUCHDOWN and i have dropped my nachos"];
const OURS: &[&str] = &["THEY GOT IT BACK. THEY GOT IT BACK", "{u} BALL AGAIN I AM LEVITATING", "that ball bounced like it was on {u}'s payroll", "{t} just stood there and looked at it. it's a BALL. pick it UP", "everything i own is on the floor. {u} ball"];
const ASTRAY: &[&str] = &["kicked it out of bounds. the field is right there {b}. it's huge", "{b} missed the entire field", "free yards from {b}. how kind"];
const TWO: &[&str] = &["THEY WENT FOR TWO AND GOT IT", "two!! give that coach a raise and a nap", "{b} for two. i have no voice left", "go for two every time. every time. {u} get it"];
const NOT_TWO: &[&str] = &["went for two. got none. math is cruel", "just KICK it", "{t} stuffed the two and i felt that in my wallet", "chasing points {u}. chasing points and catching nothing"];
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
    t.replace("{b}", c.ball).replace("{p}", c.passer).replace("{o}", c.other).replace("{u}", c.us).replace("{t}", c.them).replace("{y}", &s.yards.abs().to_string()).replace("{f}", &s.far.to_string()).replace("{n}", &s.togo.to_string()).replace("{k}", kind).replace("{s}", score)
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
        let missing = t.contains("{b}") && c.ball.is_empty() || t.contains("{p}") && c.passer.is_empty() || t.contains("{o}") && c.other.is_empty() || t.contains("{y}") && s.yards == 0 || t.contains("{f}") && s.far < 1;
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
        End::Touchdown if s.kick == Kick::Two => &[TWO],
        End::Flag => return Vec::new(),
        _ if s.kick == Kick::Two => &[NOT_TWO],
        End::Good if s.at_the_end() => &[WINNER],
        End::Good if s.far >= 45 => &[LONG_GOAL, LONG_GOAL, GOAL],
        End::Good => &[GOAL],
        End::Missed if s.at_the_end() => &[CHOKED, if s.off as u32 == kicks::POST { DOINK } else { MISS }],
        End::Missed if s.off as u32 == kicks::POST => &[DOINK],
        End::Missed => &[MISS],
        End::Blocked => &[BLOCK],
        End::House => &[HOUSE],
        End::Ours => &[OURS],
        End::Astray => &[ASTRAY],
        End::Downed if s.weight() > 0 => &[DEEP],
        End::Back if s.weight() > 0 => &[BACK],
        // (One of them lives for this.)
        _ if s.kick == Kick::Punt && s.far >= 35 && rng.f32() < 0.30 => {
            let mut one = draw(rng, &[PUNT], 1, c, s, "");
            one.iter_mut().for_each(|p| p.handle = "@punt_enjoyer");
            return one;
        }
        _ if s.kicked() => return Vec::new(),
        End::Wide => &[OUT],
        End::Incomplete if s.other != NONE => &[KNOCKED],
        End::Incomplete => &[MISSED_HIM],
        End::Touchdown if s.pass => &[TD_PASS],
        End::Touchdown => &[TD_RUN],
        End::PickSix => &[PICK_SIX, PICK],
        End::Picked => &[PICK],
        End::Lost => &[LOST],
        End::Kept => &[KEPT],
        End::Sack => &[SACK],
        End::Dropped => &[DROP],
        End::Safety => &[SAFETY],
        _ if s.stopped => &[STOPPED],
        _ if s.yards >= 20 && s.pass => &[BIG_CATCH],
        _ if s.yards >= 15 => &[BIG_RUN],
        _ if s.first || s.yards >= 8 => &[GOOD],
        _ => &[SMALL],
    };
    draw(rng, lists, n, c, s, "")
}

/// What everybody writes about play `k` of a game, the same whenever it is asked for.
pub fn heard(l: &League, game: u32, clubs: [u8; 2], k: usize, s: &Snap) -> Vec<Post> {
    let mut rng = Rng::stream(((game as u64) << 12) | k as u64, "crowd");
    let name = |u: Uid| if u == NONE || u as usize >= l.people.len() { "" } else { l.p(u).last.as_str() };
    let own = s.side as usize & 1;
    let [us, them] = [clubs[own], clubs[1 - own]].map(|c| title(&CLUBS[c as usize].name));
    about(s, &Cast { ball: name(s.ball), passer: name(s.passer), other: name(if s.other != NONE { s.other } else { s.stop }), us: &us, them: &them }, &mut rng)
}

/// The same for the half, and for when it is over.
pub fn rests(game: u32, clubs: [u8; 2], score: [u32; 2], over: bool) -> Vec<Post> {
    let mut rng = Rng::stream(((game as u64) << 12) | over as u64, "rests");
    let [us, them] = clubs.map(|c| title(&CLUBS[c as usize].name));
    pause(&format!("{us} {} {them} {}", score[0], score[1]), over, &Cast { ball: "", passer: "", other: "", us: &us, them: &them }, &mut rng)
}

fn title(s: &str) -> String {
    s.chars().enumerate().map(|(i, c)| if i == 0 { c } else { c.to_ascii_lowercase() }).collect()
}

/// At the half, and when it is over; `score`: "KITES 14 YAKS 10".
pub fn pause(score: &str, over: bool, c: &Cast, rng: &mut Rng) -> Vec<Post> {
    let s = Snap { quarter: 2, left: 0.0, side: 0, down: 1, togo: 10, at: 25, yards: 1, pass: false, passer: 0, ball: 0, stop: 0, other: 0, end: End::Tackled, score: [0; 2], first: false, stopped: false, kick: Kick::No, far: 0, off: 0, caller: 0 };
    draw(rng, &[if over { OVER } else { HALF }], 5, c, &s, score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_loud_when_something_happens() {
        let c = Cast { ball: "Marlowe", passer: "Pace", other: "Orr", us: "Kites", them: "Yaks" };
        let snap = |end, yards| Snap { quarter: 2, left: 10.0, side: 0, down: 2, togo: 8, at: 40, yards, pass: true, passer: 1, ball: 2, stop: 3, other: 3, end, score: [0; 2], first: yards >= 8, stopped: false, kick: Kick::No, far: 0, off: 0, caller: 0 };
        let mean = |s: Snap| (0..200).map(|k| about(&s, &c, &mut Rng(k)).len()).sum::<usize>() as f32 / 200.0;
        assert!(mean(snap(End::Tackled, 3)) < 0.2 && mean(snap(End::Touchdown, 40)) > 5.5);
        for k in 0..300 {
            for end in [End::Touchdown, End::Picked, End::PickSix, End::Lost, End::Sack, End::Dropped, End::Wide, End::Incomplete, End::Tackled, End::Kept, End::Safety] {
                let l = about(&snap(end, 12), &c, &mut Rng(k));
                assert!(l.iter().all(|p| !p.text.contains('{') && p.text.is_ascii()), "{l:?}");
            }
            for (kick, end) in [(Kick::Goal, End::Good), (Kick::Goal, End::Missed), (Kick::Point, End::Missed), (Kick::Point, End::Good), (Kick::Goal, End::Blocked), (Kick::Punt, End::Fair), (Kick::Punt, End::Downed), (Kick::Off, End::House), (Kick::Off, End::Back), (Kick::Off, End::Astray), (Kick::Onside, End::Ours), (Kick::Two, End::Touchdown), (Kick::Two, End::Tackled)] {
                let l = about(&Snap { kick, far: 41 + k as i32 % 20, off: k as u8 % 7, quarter: 3 + k as u8 % 2, ..snap(end, 12) }, &c, &mut Rng(k));
                assert!(l.iter().all(|p| !p.text.contains('{') && p.text.is_ascii()), "{l:?}");
            }
        }
    }
}
