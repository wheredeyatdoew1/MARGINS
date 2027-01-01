//! What there is to tell about somebody of a club's staff: where they come from, what they say on their first day, what
//! they have won since, and what they write down after a game. All of it is made from what is kept of the league, and its
//! dice come from who they are: turning back to an old page always reads the same.

use super::notebook::{Page, starts};
use super::people::Pos;
use super::staff::{Coach, ROLES, Role, STICKS};
use super::{League, week_name};
use crate::traits;
use russet_core::components::Rng;

/// A list for each voice, in the order of [`super::people::Voice`].
type Each = [&'static [&'static str]; 5];

/// What they say when they put the pen down...
const HELLO: Each = [
    &["I read it twice and I still think you meant somebody else. But I signed, so. Hi.", "Is this the right line? It's the right line. Good. Then I guess I work here.", "I had a speech. It was in my other jacket."],
    &["Signed. Where's the film?", "That's done. Let's not waste the light.", "I don't need an office. I need a list of who shows up early."],
    &["Remember this pen. It'll be in a glass case.", "You got me cheap and we both know it.", "Take the picture now, I look like this for free today only."],
    &["Thank you for having me. I don't take it lightly.", "I've wanted to do this in a place like this for a long time.", "Good people built this. I'd like to add to it, not start over."],
    &["YES. Okay. Okay! Sorry. I've been holding that in since the parking lot!", "I didn't sleep. I drew plays on the hotel curtains. I'll pay for the curtains!", "Is that my desk?? That's MY DESK."],
];
/// ... what they are here to do, by their job ({belief}: what they believe in, {nick}: the club)...
const JOB: [[&str; 5]; 5] = [
    ["I'll find you players nobody has heard of, and I'll be the one who worries about them.", "I pick the people. You judge the people. Judge me in three years.", "Every other manager in this league just got a little nervous. As they should.", "A roster is a promise. I only make the ones I can keep.", "I'm going to call EVERYBODY. I'm going to call people who retired!"],
    ["I'm not here to shout. I'm fairly sure I'm not able to.", "We hit, we tackle, we go home. That's the program.", "The {nick} are going to be a problem, and I'm going to enjoy every second of it.", "We'll be better in week ten than in week one. That's all I ask of anybody.", "I want eleven maniacs on the field and me on the sideline, being the twelfth!"],
    ["I have some ideas for the offense. Some of them are even legal.", "We'll move the ball. Ugly is fine.", "Points. Lots of them. Bring a calculator.", "Give the ball to people in space and give the credit to the line. It isn't complicated.", "I've got a play where everybody is a receiver! It doesn't work yet! IT WILL!"],
    ["Defense is mostly being afraid of the right things. I can teach that.", "They don't score, they don't win.", "Quarterbacks are going to see me in their dreams.", "Everybody does their job, and nobody has to be a hero.", "I want to hear that hit from the PARKING LOT!"],
    ["People leave the room when the kicks are on. I notice every time.", "Three yards here, three yards there. That's a game.", "The best team in this building is mine. They just don't know yet.", "One play in six is ours. I'd like to win all of those.", "I'm going to fake a punt on our own ten! Not today! But SOMEDAY!"],
];
/// ... and how they leave it.
const BYE: Each = [
    &["That's everything I wrote down.", "Please don't clap. Thank you."],
    &["That's it.", "Back to work."],
    &["You may now panic, everybody else.", "No further questions. There weren't any? Even better."],
    &["Let's get started.", "I'll see everybody at six."],
    &["LET'S GO!", "I'm going to run a lap! Does this building have a lap?"],
];

/// What came before, by where they were ([`super::staff`]).
const BEFORE: [(&str, &str); 8] = [
    ("COLLEGE COACH", "They spent years on college fields, where half the roster leaves every spring and the other half forgets the playbook over the summer."),
    ("FORMER PLAYER", "They played, until a knee and a unit gave out in the same week. The unit was repaired."),
    ("POSITION COACH", "They worked their way up one position at a time and can still tell from the sound of a hit whose feet were wrong."),
    ("SCOUT", "They used to drive between small towns with a folding chair in the trunk, watching people nobody else was watching."),
    ("ANALYST", "They came in through the numbers. The first report they ever wrote was forty pages long and one person read it. That person hired them."),
    ("FILM ROOM", "They started in the film room, without a window, and by their own account they'd still be there if nobody had asked."),
    ("HIGH SCHOOL COACH", "They coached at a high school, taught two other subjects, and drove the bus."),
    ("ROBOTICS LAB", "They built units before they ever coached one, and are still the first to open a hatch when something rattles."),
];
/// And what working with them is like, by temperament.
const LIKE: [&str; 8] = [
    "Nobody has ever changed their mind, though many have left the room thinking so.",
    "Their door is open, mostly because somebody is always standing in it.",
    "They answer a question a day later, with a chart.",
    "They have been known to throw a plan away on the way from the tunnel to the bench.",
    "People who worked for them once tend to work for them again.",
    "They have never once asked whether somebody is having a good day.",
    "They write three versions of everything and send the fourth.",
    "In all these years nobody has seen them run.",
];

fn pick<'a>(rng: &mut Rng, l: &[&'a str]) -> &'a str {
    l[(rng.next_u64() % l.len() as u64) as usize]
}
fn low(t: &str) -> String {
    super::names::cased(&t.to_lowercase())
}

/// What is written about them, unless somebody has written something else.
pub fn bio(c: &Coach) -> String {
    if !c.bio.is_empty() {
        return c.bio.clone();
    }
    let was = BEFORE.iter().find(|b| b.0 == c.before).map_or("", |b| b.1);
    let from = if c.town.is_empty() { String::new() } else { format!(" from {}", low(&c.town)) };
    format!("{}, {}{from}, {} years in the game. {was} {}", format!("{} {}", c.first, c.last).trim_end(), c.age, c.years, LIKE[c.nature as usize % 8])
}

/// What somebody says on their first day: two or three things, one after the other.
pub fn speech(l: &League, club: u8, k: usize) -> Vec<String> {
    let c = &l.club(club).staff[k];
    let v = c.voice() as usize;
    let mut rng = Rng::stream(c.number(), "speech");
    let mut out = vec![pick(&mut rng, HELLO[v]).to_string()];
    let believes = match c.role {
        Role::Manager => format!("I believe in one thing: {}.", c.belief().name.to_lowercase()),
        _ => format!("If you want to know what it'll look like: {}.", c.belief().name.to_lowercase()),
    };
    out.push(if rng.f32() < 0.45 { believes } else { JOB[k.min(4)][v].replace("{nick}", &low(&l.nick(club))) });
    if rng.f32() < 0.5 {
        out.push(pick(&mut rng, BYE[v]).to_string());
    }
    out
}

/// Something they can point to: when, what, and whether it is a large one.
#[derive(Debug, Clone, PartialEq)]
pub struct Feat {
    pub when: String,
    pub what: String,
    pub large: bool,
}

/// What there is on their wall: how every season went since they came, what they have won, and which of those they look
/// after have won something meanwhile. The newest first.
pub fn feats(l: &League, club: u8, k: usize) -> Vec<Feat> {
    let c = &l.club(club).staff[k];
    let mut out: Vec<(u32, u32, Feat)> = Vec::new();
    let nth = |n: usize| format!("{n}{}", match (n % 10, n % 100 / 10) { (_, 1) => "TH", (1, _) => "ST", (2, _) => "ND", (3, _) => "RD", _ => "TH" });
    for t in l.times(club).into_iter().filter(|t| t.year >= c.since) {
        let when = format!("SEASON {}", t.year);
        let more = if t.champion { "" } else if t.until == super::FINAL { ", LOST THE FINAL" } else if t.until > 0 { ", MADE THE PLAYOFFS" } else { "" };
        let what = if t.now { format!("{} SO FAR, {}", t.row.text(), nth(t.place)) } else { format!("{}, {} OF {}{more}", t.row.text(), nth(t.place), t.of) };
        out.push((t.year, 0, Feat { when, what, large: false }));
    }
    for n in &c.honors {
        out.push((n.year, 3, Feat { when: format!("SEASON {}", n.year), what: n.text.clone(), large: true }));
    }
    // (Of those they work with every day; a manager and a head coach have all of them.)
    let theirs = |p: Pos| match c.role { Role::Manager | Role::Head => true, r => p.unit() == r as usize - Role::Offense as usize };
    for s in l.past.iter().filter(|s| s.year >= c.since) {
        for (what, u) in s.honors.iter().filter(|h| h.1 != 0) {
            let p = l.p(*u);
            if theirs(p.pos) && p.career.iter().any(|y| y.year == s.year && y.club == club) {
                out.push((s.year, 1, Feat { when: format!("SEASON {}", s.year), what: format!("{}: {}", p.name(), what), large: false }));
            }
        }
    }
    out.sort_by_key(|f| std::cmp::Reverse((f.0, f.1)));
    let mut out: Vec<Feat> = out.into_iter().map(|f| f.2).collect();
    // What they came with.
    let mut rng = Rng::stream(c.number(), "before");
    let old = match c.before.as_str() {
        "COLLEGE COACH" => ["TWO CONFERENCE TITLES IN COLLEGE", "COLLEGE COACH OF THE YEAR, ONCE", "TOOK A SMALL COLLEGE TO THE LAST EIGHT"],
        "FORMER PLAYER" => ["PLAYED ELEVEN SEASONS, STARTED IN NINE", "CAPTAIN FOR FOUR YEARS", "STILL HOLDS A CLUB RECORD, DEPENDING ON WHO COUNTS"],
        "POSITION COACH" => ["FOUR OF THEIR PEOPLE BECAME STARTERS", "SEVEN YEARS IN THE SAME ROOM", "WROTE THE DRILL EVERYBODY ELSE USES"],
        "SCOUT" => ["FOUND A STARTER IN THE LAST ROUND, TWICE", "SAW 300 GAMES IN ONE YEAR", "WAS RIGHT ABOUT A QUARTERBACK EVERYBODY LAUGHED AT"],
        "ANALYST" => ["BUILT THE MODEL TWO CLUBS STILL USE", "PREDICTED A FINAL TO THE POINT", "TALKED A HEAD COACH INTO GOING FOR IT"],
        "FILM ROOM" => ["WATCHED EVERY SNAP OF SIX SEASONS", "NOTICED THE STANCE THAT GAVE A DEFENSE AWAY", "HAS A COUCH WITH THEIR NAME ON IT"],
        "HIGH SCHOOL COACH" => ["THREE STATE TITLES", "ONE SEASON WITHOUT A LOSS", "SENT FIVE PEOPLE TO THIS LEAGUE"],
        _ => ["HOLDS A PATENT ON A KNEE", "BUILT THE UNIT A CHAMPION WORE", "TAUGHT A ROBOT TO FALL PROPERLY"],
    };
    let n = 1 + (c.years > 8) as usize + (rng.f32() < 0.3) as usize;
    let first = (rng.next_u64() % 3) as usize;
    out.extend((0..n.min(3)).map(|i| Feat { when: "BEFORE".into(), what: old[(first + i) % 3].into(), large: false }));
    out
}

const WON: Each = [
    &["We won. I checked the board twice before I shook hands.", "It worked. I don't fully know why, and I'd like to.", "A win. I'll find something wrong with it by morning."],
    &["Won.", "Good. Next.", "Beat {foe}. Not by enough."],
    &["Out-coached them before breakfast.", "{foe} will be changing their signals this week. All of them.", "I'd shake my own hand if I could."],
    &["A good day. The room earned it, not me.", "What we did on Wednesday showed up on the day.", "Won, and nobody played outside themselves."],
    &["WE WON. I lost my voice, my cap and one shoe.", "I hugged somebody from {foe}. By accident. I think.", "I'm writing this on the bus because I can't sit still at home."],
];
const LOST: Each = [
    &["We lost. It's in my notes from Tuesday that we would. I hoped I was wrong.", "Lost. I've rewritten the third quarter four times now.", "Maybe it's the plan. Maybe it's me. I'll look at the plan first."],
    &["Lost. Soft.", "Beaten where we shouldn't be. That gets fixed or people do.", "No."],
    &["The plan was perfect. It'd be nice if somebody had read it.", "{foe} got away with one. Enjoy it.", "I refuse to learn from this."],
    &["We lost, and I'd make most of the same calls again. Not all of them.", "Told them it's one game. Told myself too.", "They were better today. That's allowed. Twice isn't."],
    &["I kicked a cooler. The cooler is fine. My foot isn't.", "HOW. How do you. No. I'm going for a walk.", "I said things to the wall of this office that the wall didn't deserve."],
];
const DREW: Each = [&["A tie. I have no page for that."], &["Tie. Useless."], &["They were lucky to get a tie."], &["Level. We take it and go on."], &["A TIE?? I wore the lucky socks for a TIE??"]];

/// What each of them looks at after a game, by their job.
const LOOKS: [&[&str]; 5] = [
    &["Two phone calls about people who aren't ours. Yet.", "The cap is a wall and I keep walking into it.", "Watched the other bench more than the game. There's somebody over there I'd like.", "The owner asked how I felt about it. I said 'long term'.", "Got a list of names from a friend. Threw half of it away."],
    &["Fourth down in the second half is still in my head.", "Had to use a time out because two of us were looking at two different cards.", "Told the coordinators to sort it out between themselves. They did, which worries me.", "Walked the field an hour early. It helps.", "Practice was quiet on Thursday. The good kind of quiet, I think."],
    &["The run opened up when we stopped forcing it.", "We had the deep one twice and threw it once.", "Too many plays on the sheet. Cutting it by a third.", "Third and short should be boring. It wasn't.", "Drew something on a napkin at lunch. It goes in on Wednesday."],
    &["We blitzed on third down and somebody was open. Somebody is always open.", "Nobody talked in the secondary. They'll talk this week.", "The front got there. The rest of us have to hold up half a second longer.", "Missed tackles: more than I'll write down here.", "They ran the same thing at us four times until we saw it."],
    &["Nobody will ever mention the kick that pinned them at the four. I just did.", "Coverage was a step late. One step is a touchdown some day.", "Holder, snapper, kicker. Three people, one second. It's beautiful when it works.", "Asked for ten more minutes in practice. Got four.", "The wind in that building changes at the fifteen. I've written it down."],
];
const WORKS: &[&str] = &["{name} stayed late again. {trait_} is coming, slowly.", "Spent an hour with {name} on {trait_}. It's not the hands, it's the head.", "{name} asked a good question about {trait_}. First one in {weeks}.", "If {name} gets {trait_} right, that's a different player. I keep saying that.", "{name} did it wrong nine times and right once. The once was something."];
const MANAGER: [&[&str]; 3] = [
    &["Upstairs left me alone this week. I like it that way.", "Had a coffee with the manager. An actual coffee."],
    &["The manager asked for numbers. I sent numbers.", "A short meeting upstairs. Shorter than the last one."],
    &["Overruled again. I've stopped keeping count. I haven't.", "The manager looks at me the way one looks at a lease that's running out.", "I've started taking my pictures off the wall. Just to dust them."],
];
const LIFE: &[&str] = &[
    "Slept on the office couch. The couch won.", "Third coffee before seven.", "My plant is dead. It was plastic.", "Forgot what day it was. It was the day I'd forgotten to call home.", "Somebody ate my lunch. I know who, by the angle of the bite.",
    "Lost my whistle. Found another whistle. Not mine.", "The heating in here has two settings: no, and Tuesday.", "Went for a walk and drew a play on a fogged window.", "Reading glasses on my head, looking for my reading glasses.", "Somebody asked for a picture. I held the camera.",
];

/// Their pages: one for each game since they came, the newest first.
pub fn notes(l: &League, club: u8, k: usize) -> Vec<Page> {
    let c = &l.club(club).staff[k];
    l.every_game(club).into_iter().filter(|g| g.year >= c.since).rev().map(|g| {
        let mut rng = Rng::stream(c.number() ^ ((g.year as u64) << 20 | (g.week as u64) << 8 | g.foe as u64), "coach");
        let v = c.voice() as usize;
        let foe = format!("the {}", low(&l.nick(g.foe)));
        let how = match g.score[0].cmp(&g.score[1]) { std::cmp::Ordering::Greater => &WON, std::cmp::Ordering::Less => &LOST, _ => &DREW };
        let mut text = vec![pick(&mut rng, how[v]).replace("{foe}", &foe)];
        text.push(pick(&mut rng, LOOKS[k.min(4)]).to_string());
        // (Whom they work with is only known of now.)
        if g.year == l.year && !c.projects.is_empty() && rng.f32() < 0.6 {
            let q = c.projects[(rng.next_u64() % c.projects.len() as u64) as usize];
            if q.weeks + g.week >= l.week && l.people.iter().any(|p| p.uid == q.uid) {
                let t = c.works.get((rng.next_u64() % c.works.len().max(1) as u64) as usize).map_or("AWARENESS", |t| traits::NAMES[*t as usize % traits::COUNT]);
                let weeks = if q.weeks == 1 { "a week".to_string() } else { format!("{} weeks", q.weeks.max(2)) };
                text.push(pick(&mut rng, WORKS).replace("{name}", &low(&l.p(q.uid).short())).replace("{trait_}", &t.to_lowercase()).replace("{weeks}", &weeks));
            }
        }
        if g.year == l.year && k > 0 && rng.f32() < 0.30 {
            text.push(pick(&mut rng, MANAGER[if c.stands > 0.62 { 0 } else if c.stands > 0.40 { 1 } else { 2 }]).to_string());
        } else if rng.f32() < 0.45 {
            text.push(pick(&mut rng, LIFE).to_string());
        }
        let r = if g.score[0] > g.score[1] { "W" } else if g.score[0] < g.score[1] { "L" } else { "T" };
        Page { when: format!("SEASON {}, {}", g.year, week_name(g.week)), what: format!("{r} {}-{} AGAINST {}", g.score[0], g.score[1], l.nick(g.foe).to_uppercase()), text: text.iter().map(|t| starts(t)).collect(), mood: [0.0; 3] }
    }).collect()
}

/// What somebody of the staff puts first, in words.
pub fn puts_first(c: &Coach) -> String {
    match c.role {
        Role::Manager => { let l = c.belief().likes; if l.is_empty() { "WHOEVER IS WORTH MORE THAN THEY COST".into() } else { l.iter().map(|p| p.name()).collect::<Vec<_>>().join(", ") } }
        Role::Head => { let l: Vec<&str> = c.builds.iter().map(|g| super::staff::GROUPS[*g as usize % super::staff::GROUPS.len()]).collect(); if l.is_empty() { "WHOEVER IS THERE".into() } else { l.join(", ") } }
        _ => c.works.iter().map(|t| traits::NAMES[*t as usize % traits::COUNT]).collect::<Vec<_>>().join(", "),
    }
}

const _: usize = STICKS;
const _: [Role; 5] = ROLES;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crew::CUTS;
    use crate::league::staff::{OFFICES, POSES};

    /// Everybody on a staff has a look, a place and something to say from the first day, and more to show with every
    /// season; none of it has holes in it, and the looks stay what they are when a league is kept.
    #[test]
    fn everybody_on_a_staff_is_somebody() {
        // (The largest league there is.)
        let mut l = (0..12).map(|k| League::with(12, crate::league::shape::shaped(k), false)).max_by_key(|l| l.clubs.len()).unwrap();
        let mut cuts = [0; CUTS.len()];
        let (mut offices, mut poses) = ([0; OFFICES.len()], [0; POSES.len()]);
        let fine = |t: &str| assert!(!t.contains('{') && t.is_ascii() && !t.is_empty(), "{t}");
        for c in 0..l.clubs.len() as u8 {
            for k in 0..5 {
                let s = l.club(c).staff[k].clone();
                (cuts[s.looks().cut as usize], offices[s.sits_in()], poses[s.stands_like()]) = (cuts[s.looks().cut as usize] + 1, offices[s.sits_in()] + 1, poses[s.stands_like()] + 1);
                let says = speech(&l, c, k);
                assert!((2..=3).contains(&says.len()));
                says.iter().for_each(|t| { fine(t); assert!(t.len() < 130, "{t}") });
                fine(&bio(&s));
                assert!(feats(&l, c, k).iter().any(|f| f.when == "BEFORE") && notes(&l, c, k).is_empty());
            }
        }
        println!("{} clubs, cuts {cuts:?} offices {offices:?} poses {poses:?}", l.clubs.len());
        assert!(offices.iter().all(|n| *n > 0) && poses.iter().filter(|n| **n > 0).count() > 9 && cuts[6] > 20 && cuts[7] > 20);
        let was = l.club(3).staff[1].looks();
        while l.year < 2 {
            l.advance();
        }
        while l.week < 4 {
            l.advance();
        }
        let mut all = 0;
        for c in 0..l.clubs.len() as u8 {
            for k in 0..5 {
                let n = notes(&l, c, k);
                all += n.len();
                assert!(n == notes(&l, c, k));
                n.iter().flat_map(|p| &p.text).for_each(|t| fine(t));
                feats(&l, c, k).iter().for_each(|f| fine(&f.what));
            }
        }
        assert!(all > 1000, "{all}");
        // (Whoever won it all has that on the wall, unless they were let go right after.)
        let y = &l.past[0];
        assert!(l.club(y.champion).staff.iter().any(|s| s.honors.iter().any(|h| h.text == "CHAMPION")));
        // Somebody who is changed stays that way.
        l.clubs[3].staff[1].look = crate::crew::Look { hair: 9, made: 1, ..was };
        l.clubs[3].staff[1].office = 6;
        let kept: League = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert!(kept.club(3).staff[1].looks().hair == 9 && kept.club(3).staff[1].sits_in() == 5);
    }
}
