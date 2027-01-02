//! A channel's own show about the week that is over: who says what, in which order and in which voice, what stands on the
//! screen beside them, which plays are shown again, and whom they talk to. Made from what really happened; the same week on
//! the same channel is always the same show.

use super::channels::{Channel, MOST, OFTEN, Voice};
use super::people::{Person, Uid};
use super::press::{did, nick, wrong};
use super::record::{End, Snap};
use super::{FINAL, Game, Kind, League, Stage, talk, week_name};
use crate::stage::CLUBS;
use russet_core::components::Rng;

/// What is to be seen while something is said.
#[derive(Debug, Clone, PartialEq)]
pub enum Scene {
    /// The name of the show.
    Title,
    /// Both at the desk, this one talks.
    Desk(usize),
    /// The same one from near by.
    Close(usize),
    /// A play of a game, again: which game, and the number of the play.
    Play(u32, usize),
    /// Somebody of a club answers, in front of the channel's wall; `true`: they are asked just now.
    Player(Uid, bool),
    /// Somebody of a staff at their desk: which club, and which of them.
    Coach(u8, u8),
    /// The name of the channel, and good night.
    End,
}

/// What stands on the large screen behind them, or beside them.
#[derive(Debug, Clone, PartialEq)]
pub enum Card {
    Sign,
    /// How a game ended.
    Score(u32),
    /// Somebody and their numbers.
    Person(Uid, Vec<(String, String)>),
    /// Who stands where.
    Table(Vec<(u8, String)>),
    /// What comes next.
    Next(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub scene: Scene,
    pub card: Card,
    /// What this part of the show is called.
    pub part: &'static str,
    /// Who talks: their name, and what they are.
    pub who: String,
    pub what: String,
    pub text: String,
    /// How it is put.
    pub voice: Voice,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    pub channel: usize,
    pub year: u32,
    /// The week it is about.
    pub week: u32,
    pub items: Vec<Item>,
    /// What it is about, in a few words each.
    pub heads: Vec<String>,
}

type Each = [&'static [&'static str]; 5];
// {W} who won, {L} who lost, {S} the score, {N} a number, {P} somebody, {D} what they did, {F} what there is to hold against
// them, {C} the channel, {H} the show, {A} the one beside them, {T} a club, {K} the week.
const HELLO: Each = [
    &["Good evening, and welcome to {H}. It was a full week, so we'll take it from the top.", "Hello, and thank you for being here. This is {H}. {A} is with me, and there is a lot to go through."],
    &["WELCOME to {H}! What a week! I have been waiting for this chair since the last whistle!", "This is {H}, I am awake, {A} is awake, and somebody is about to get yelled about! Let's go!"],
    &["Good evening. This is {H}. Some of what we're about to show you was hard to watch. We watched it anyway.", "Welcome to {H}. If your team lost this week, you may want to sit down. If it won, you may want to hear how badly."],
    &["Welcome to {H}, the only show that has never been nominated for anything. {A} is here, against medical advice.", "Hello and good evening. This is {H}. We have highlights, we have guests, we have one working microphone."],
    &["Welcome to {H}. We went through every snap of the week, and the numbers don't agree with the noise. Let's start.", "Good evening. This is {H}. {A} brought a chart. I brought a bigger chart."],
];
const CLOSE: Each = [
    &["{W} over {L}, {S}. It came down to the last few minutes, and the {W} handled them a little better.", "We start with a close one. The {W} beat the {L}, {S}. Either of them could have had it."],
    &["{W}, {L}, {S}! My heart! I stood the whole fourth quarter! I am still standing in spirit!", "How about THIS one! The {W} take it, {S}! The {L} were right there! RIGHT there!"],
    &["The {W} beat the {L}, {S}, and I would not frame that one. Both teams tried to give it away. The {L} tried harder.", "{S}. The {W} got out with a win they'll be embarrassed about by Wednesday."],
    &["The {W} beat the {L}, {S}. Close game. My neighbor knocked on the wall twice, and my neighbor likes football.", "{W} {S} over the {L}. It was so close they had to check twice which coach gets to look smug."],
    &["The {W} beat the {L}, {S}. A game like that turns on two or three snaps, and we can show you which ones.", "{S} for the {W}. Play it ten times and the {L} win about half of them. They don't get to play it ten times."],
];
const FAR: Each = [
    &["The {W} beat the {L}, {S}. It was under control early, and it stayed there.", "A clear one now: {W} {S} over the {L}. There isn't much to argue about."],
    &["The {W} ran them OFF the field! {S}! I felt that one from here!", "{S}! That's not a score, that's a statement! The {W} did whatever they wanted!"],
    &["{S}. The {L} showed up in the legal sense. That's all I can give them.", "The {W} won by {N}, and the {L} should apologize to everybody who bought a ticket."],
    &["The {W} beat the {L}, {S}. At halftime somebody in the stands started doing their taxes.", "{S} for the {W}. The {L} are asking if anybody saw which way the season went."],
    &["{W} by {N}. They were ahead on almost every drive, so the score is about right.", "{S}. When the margin is {N}, you can stop looking for the one play. It was most of them."],
];
const UPSET: Each = [
    &["And the one few people saw coming: the {W} beat the {L}, {S}.", "The {L} were supposed to win this. The {W} won it, {S}, and they earned it."],
    &["NOBODY picked this! NOBODY! The {W} beat the {L}, {S}! I love this sport!", "Stop everything! The {W}! Over the {L}! {S}! Tell your friends, tell your enemies!"],
    &["The {L} lost to the {W}, {S}. Read that again slowly if you work for the {L}.", "{S}, {W}. A good team doesn't lose that game. So maybe we should stop calling the {L} one."],
    &["The {W} beat the {L}, {S}. Somewhere a man who bet his couch is sitting on the floor.", "{W} over {L}, {S}. Our own prediction was so wrong we've deleted the tape. And the intern."],
    &["The {L} went in as the clear favorite and lost, {S}. Unlikely things happen. This one happened to them.", "{S} for the {W}. Our model gave them little chance, and I'd like to say the model is sorry."],
];
const LOOK: Each = [
    &["Have a look at this play.", "This is the one I'd keep. Let's see it again."],
    &["Roll it! ROLL IT!", "Watch this! Are you watching? Watch!"],
    &["Now watch what the defense does here. Or doesn't.", "Somebody will see this clip in a meeting on Monday, and they won't enjoy it."],
    &["Let's go to the tape. We still call it tape. Nobody knows why.", "Please enjoy this next play responsibly."],
    &["Here's the snap that moved the game the most.", "By our count this one play was worth more than the whole quarter before it."],
];
const PRAISE: Each = [
    &["{P} had {D}. That is a good day for anybody.", "I thought {P} was the calmest one out there: {D}."],
    &["{P}! {D}! Put that on a wall!", "Can we talk about {P}? {D}! That's a monster! A polite monster!"],
    &["{P} had {D}, and I have nothing bad to say, which annoys me.", "Fine. {P} was good. {D}. Do it again next week and I'll learn to spell the name."],
    &["{P} had {D}. I had soup. We all contribute.", "{D} for {P}. I asked for an autograph and got the unit's serial number."],
    &["{P}: {D}. That is well above what that position usually brings in.", "Write it down: {P}, {D}. It held up on film, too."],
];
const BLAME: Each = [
    &["It was a hard day for {P}: {F}. It happens, and there is another one next week.", "{P} would like some of that back. {F}."],
    &["What was {P} DOING out there? {F}! I had to leave the room!", "{F}! From {P}! Somebody hide the remote from me!"],
    &["Let's not dance around it. {P}: {F}. That lost them the game.", "{F}. If I'm the {L}, I ask {P} one question, and I don't smile while I do."],
    &["{P}: {F}. The unit has asked to be listed under a different pilot.", "{F} for {P}. In fairness, the grass was also against it."],
    &["{P}: {F}. You lose most games in which somebody does that.", "Look at {P}'s line: {F}. Take it out, and this is a different game."],
];
const AGREES: Each = [
    &["I see it the same way. They did the simple things, and they did them for the whole game.", "I'd be careful with one week. But yes, I liked it."],
    &["YES! Thank you! That's what I've been saying since breakfast!", "I'm with you! I'm so with you I might stand up!"],
    &["You're being kind. I thought it was worse than that, and I was sober.", "No. I don't buy it. Show me that in three weeks."],
    &["I agree, and I'd like it noted, because it won't happen again.", "I was going to say that, but I was busy eating the props."],
    &["The numbers back that up, which is rare for something {A} says.", "On third down it's even clearer. That's where they were won and lost."],
];
const TO_PLAYER: Each = [
    &["We talked to {P} after the game.", "{P} took a minute for us."],
    &["And guess who we GOT! {P}!", "We ran after {P} until they stopped! Listen to this!"],
    &["We asked {P} to explain that. To their credit, they came.", "{P} sat down with us. We didn't bring easy questions."],
    &["{P} agreed to talk to us. Their agent is looking into how that happened.", "Here's {P}, who thought this was a different show."],
    &["{P} walked us through it.", "We put the numbers in front of {P}. Here's the answer."],
];
const TO_COACH: Each = [
    &["{P} of the {T} let us into the office.", "We also heard from the {T}. Here is {P}."],
    &["Straight to the boss! {P} of the {T}!", "We knocked on the door of the {T} until {P} opened it!"],
    &["Somebody has to answer for it, so we asked {P} of the {T}.", "{P} runs the {T}. We asked what exactly that means at the moment."],
    &["We visited {P} of the {T}. The coffee was terrible, and they know it.", "{P} of the {T} gave us five minutes and a look."],
    &["{P} of the {T} has seen the same film we have.", "We went through it with {P} of the {T}."],
];
/// What a coach says: having won, and having lost.
const WON: Each = [
    &["We prepared for that, and then we did what we prepared. I'm pleased. We start again tomorrow.", "I told them afterwards to enjoy it until midnight. Then it's over."],
    &["I'm proud of every single one of them! Did you hear that locker room?", "That is how we play! That's who we are! Put it on the door!"],
    &["We won, and I still have two pages of things I didn't like. They'll hear all of them.", "A win covers a lot. It doesn't cover the third quarter."],
    &["I'd love to take the credit, so I will.", "We drew that up on a napkin. I still have the napkin. It's going in a frame."],
    &["We won the line, and we won the ball. When you do both, the rest is arithmetic.", "We changed one thing at halftime. I won't tell you which. It's in the film."],
];
const LOST: Each = [
    &["They were better today. We'll look at it together and get back to work.", "It stings, and it should. I still believe in this group."],
    &["I am FURIOUS, and I'm trying to be polite about it!", "We do not play like that here! Not here! That ends this week!"],
    &["That was not acceptable, and it starts with me. Some jobs are open on Monday.", "I've seen practices with more effort. I've told them so."],
    &["On the bright side, the bus was on time.", "I thought the coin toss went really well."],
    &["Three snaps decided it, and we lost all three. I know why on two of them.", "We were fine until we were behind and had to throw. So: don't be behind."],
];
const TABLE: Each = [
    &["That leaves the standings like this. The {T} are in front, {N}.", "A look at the table: the {T} lead at {N}, and there's a lot of season left."],
    &["Look at the TOP of that table! The {T}! {N}!", "The {T} are FLYING! {N}! Who stops them? I'm asking! Who?"],
    &["The {T} are on top at {N}. Enjoy the view. I have questions about who they've played.", "{N} for the {T}. Everybody below them, please explain yourselves."],
    &["The {T} lead at {N}. Everybody else is participating.", "Here's the table. If you can't find your team, keep scrolling down. Further."],
    &["The {T} are first at {N}, and the points they score and allow say that's fair.", "{N} puts the {T} first. The gap behind them is smaller than it looks."],
];
const NEWS: Each = [
    &["Away from the field: {P}"], &["BREAKING! Well, it broke on Tuesday! {P}"], &["And then there's this. {P} Make of it what you will."], &["In news that surprised at least one person: {P}"], &["One move worth noting. {P}"],
];
const NEXT: Each = [
    &["Next week: {W} against {L}. I lean towards the {W}, but not by much.", "I'm looking forward to {W} and {L}. I'd take the {W}."],
    &["Next week! {W}! {L}! Clear your schedule! I'm taking the {W}, and I'm taking them LOUDLY!", "You do NOT want to miss {W} and {L}! The {W} win it! Write it down!"],
    &["Next week it's {W} and {L}. The {W} should win. If they don't, we'll be here, and we won't be nice.", "{W}, {L}. Somebody has to win it. I expect the {W} to be less bad."],
    &["Next week: {W} against {L}. I pick the {W}. I've been wrong nine times in a row, so congratulations to the {L}.", "{W} and {L} play next week. My cat picked the {W}. My cat is ahead of me this season."],
    &["Next week: {W} against {L}. We have the {W} at {N} percent.", "{W} against {L}. The model says {N} percent for the {W}. {A} says a feeling. We'll see."],
];
const BYE: Each = [
    &["That's our time. Thank you for watching {C}. Good night.", "From {A} and me, thank you. Take care of each other."],
    &["That's IT! That's the show! We'll be back, and we'll be LOUDER!", "Good NIGHT, everybody! This was {H} on {C}!"],
    &["That was {H}. It could have been better. So could your team. Good night.", "We're done here. Some of you have work to do. You know who you are."],
    &["That was {H} on {C}. Turn off the lights when you leave. They charge us for those.", "Good night from {C}. If you liked the show, tell somebody. If not, tell them it was a different channel."],
    &["That's {H}. Every number you've heard tonight has been checked. Some of them twice. Good night.", "Thank you for watching {C}. Small samples, everybody. Good night."],
];
const LOVES: [&str; 3] = ["And how about the {T}? I know, I know. But how about them?", "I won't hear a word against the {T} on this show. Not one.", "The {T} are the best run club in this league, and I say that with no bias at all."];

/// Whether something is a play one can look at again and would want to.
fn worth(s: &Snap) -> bool {
    s.end != End::Flag && !s.kicked() && s.weight() > 2
}

fn upset(g: &Game) -> bool {
    g.played.as_ref().is_some_and(|q| g.winner().is_some_and(|w| { let o = q.odds.home; (if w == g.home { o } else { 1.0 - o }) < 0.38 }))
}

/// How much there is to say about a game.
fn much(l: &League, k: usize, g: &Game) -> f32 {
    let Some(q) = &g.played else { return 0.0 };
    let by = q.score[0].abs_diff(q.score[1]) as f32;
    let loves = l.channels[k].persona.loves.is_some_and(|c| g.has(c));
    10.0 - by.min(12.0) * 0.5 + upset(g) as u32 as f32 * 5.0 + (l.carried(g) == Some(k)) as u32 as f32 * 4.0 + loves as u32 as f32 * 4.0 + (g.stage != Stage::Regular) as u32 as f32 * 20.0 + l.you.is_some_and(|c| g.has(c)) as u32 as f32 * 2.0
}

fn who(p: &Person) -> String {
    format!("{}{}", p.short(), p.club.map_or(String::new(), |c| format!(" of the {}", nick(c))))
}

struct Writes<'a> {
    l: &'a League,
    c: &'a Channel,
    rng: Rng,
    items: Vec<Item>,
    /// What was said already: nothing twice in a show.
    used: Vec<&'static str>,
    /// Who talks next.
    by: usize,
}
impl Writes<'_> {
    fn picks(&mut self, v: Voice, list: &'static Each) -> &'static str {
        let of = list[v as usize];
        let n = of.len();
        let from = (self.rng.next_u64() % n as u64) as usize;
        let t = (0..n).map(|i| of[(from + i) % n]).find(|t| !self.used.contains(t)).unwrap_or(of[from]);
        self.used.push(t);
        t
    }
    fn fills(&self, t: &str, by: usize, with: &[(&str, &str)]) -> String {
        let mut out = t.to_string();
        let show = title(&self.c.show);
        let (chan, other) = (title(&self.c.name), self.c.anchors[1 - by].name.split(' ').next().unwrap_or("").to_string());
        for (k, v) in with.iter().copied().chain([("H", show.as_str()), ("C", chan.as_str()), ("A", other.as_str())]) {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        // (What is put in at the front of a sentence begins with a capital.)
        let mut up = true;
        out.chars().map(|c| { let r = if up && c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c }; if c.is_alphanumeric() { up = false } else if matches!(c, '.' | '!' | '?') { up = true } r }).collect()
    }
    /// One of the two says one of these.
    fn says(&mut self, part: &'static str, scene: impl FnOnce(usize) -> Scene, card: Card, list: &'static Each, with: &[(&str, &str)]) {
        let by = self.by;
        let c = self.c;
        let v = c.voice(by, &mut self.rng);
        let t = self.picks(v, list);
        let text = self.fills(t, by, with);
        self.items.push(Item { scene: scene(by), card, part, who: self.c.anchors[by].name.clone(), what: [title(&self.c.show), title(&self.c.name)][by].clone(), text, voice: v });
    }
}

/// "THE WIRE ROOM" as it is said.
pub fn title(t: &str) -> String {
    t.split(' ').enumerate().map(|(i, w)| if i > 0 && matches!(w, "THE" | "AND" | "OF" | "A") { w.to_lowercase() } else if w.len() <= 4 && w != "THE" && w.chars().all(|c| !"AEIOU".contains(c)) { w.to_string() } else { w.chars().take(1).chain(w.to_lowercase().chars().skip(1)).collect() }).collect::<Vec<_>>().join(" ")
}

impl League {
    /// Whether a channel has a show about a week of this year: it has to be over, and it isn't on every week.
    pub fn has_show(&self, k: usize, week: u32) -> bool {
        let Some(c) = self.channels.get(k) else { return false };
        // (Weeks after the season have no games.)
        week < self.week && week <= FINAL && self.founding.is_none() && self.games.iter().any(|g| g.year == self.year && g.week == week && g.played.is_some())
            && (week == FINAL || Rng::stream(self.seed ^ ((self.year as u64) << 20) ^ ((week as u64) << 8) ^ k as u64, "airs").f32() < OFTEN[c.often as usize % 4].1)
    }
    /// The weeks a channel has shows about, the latest first.
    pub fn shows_of(&self, k: usize) -> Vec<u32> {
        let mut w: Vec<u32> = self.games.iter().filter(|g| g.year == self.year).map(|g| g.week).collect();
        w.sort_unstable();
        w.dedup();
        w.into_iter().rev().filter(|w| self.has_show(k, *w)).collect()
    }
}

/// The show of a channel about a week.
pub fn show(l: &League, k: usize, week: u32) -> Option<Show> {
    if !l.has_show(k, week) {
        return None;
    }
    let c = &l.channels[k];
    let mut w = Writes { l, c, rng: Rng::stream(l.seed ^ ((l.year as u64) << 24) ^ ((week as u64) << 8) ^ k as u64, "show"), items: Vec::new(), used: Vec::new(), by: 0 };
    let mut heads = Vec::new();
    let mut games: Vec<&Game> = l.games.iter().filter(|g| g.year == l.year && g.week == week && g.played.is_some()).collect();
    games.sort_by(|a, b| much(l, k, b).total_cmp(&much(l, k, a)).then(a.id.cmp(&b.id)));
    games.truncate(3);
    w.items.push(Item { scene: Scene::Title, card: Card::Sign, part: "", who: String::new(), what: String::new(), text: week_name(week), voice: Voice::Calm });
    w.says("TONIGHT", Scene::Desk, Card::Sign, &HELLO, &[]);
    let mut talked = Vec::new();
    for (n, g) in games.iter().enumerate() {
        let Some(q) = &g.played else { continue };
        let win = g.winner().unwrap_or(g.home);
        let lose = g.foe(win);
        let (a, b) = (q.score[g.side(win)], q.score[g.side(lose)]);
        let (by, score) = (a - b.min(a), format!("{a} to {b}"));
        let (wn, ln, nn) = (nick(win), nick(lose), by.to_string());
        let with = [("W", wn.as_str()), ("L", ln.as_str()), ("S", score.as_str()), ("N", nn.as_str())];
        let part = ["GAME OF THE WEEK", "AROUND THE LEAGUE", "ALSO PLAYED"][n];
        heads.push(format!("{} {a}, {} {b}", CLUBS[win as usize].name, CLUBS[lose as usize].name));
        w.by = n % 2;
        w.says(part, Scene::Close, Card::Score(g.id), if upset(g) { &UPSET } else if by >= 15 { &FAR } else { &CLOSE }, &with);
        // The best of it again: the play that did the most, and of the first game two of them.
        let mut plays: Vec<(usize, &Snap)> = q.snaps.iter().enumerate().filter(|(_, s)| worth(s)).collect();
        plays.sort_by_key(|(i, s)| (std::cmp::Reverse(s.weight() * 100 + s.yards.unsigned_abs()), *i));
        plays.truncate(if n == 0 { 2 } else { 1 });
        plays.sort_by_key(|p| p.0);
        for (i, (at, _)) in plays.iter().enumerate() {
            if i == 0 {
                w.says(part, Scene::Desk, Card::Score(g.id), &LOOK, &with);
            }
            w.items.push(Item { scene: Scene::Play(g.id, *at), card: Card::Score(g.id), part, who: String::new(), what: String::new(), text: String::new(), voice: Voice::Calm });
        }
        // Who did it, or whose fault it was; the other one has an opinion.
        w.by = 1 - w.by;
        let star = l.p(q.star);
        let line = q.lines.get(&q.star).copied().unwrap_or_default();
        let goat = l.p(q.goat);
        let bad = q.lines.get(&q.goat).copied().unwrap_or_default();
        let harsh = c.persona.critic as f32 * 0.22 > w.rng.f32();
        let hold = wrong(&bad);
        if harsh && q.goat != 0 && !hold.is_empty() {
            let name = goat.short();
            w.says("UNDER THE LAMP", Scene::Close, Card::Person(q.goat, figures(goat, &hold)), &BLAME, &[with[0], with[1], ("P", &name), ("F", &hold)]);
        } else if q.star != 0 {
            let (name, what) = (who(star), did(&line));
            w.says("PLAYER OF THE GAME", Scene::Close, Card::Person(q.star, figures(star, &what)), &PRAISE, &[with[0], with[1], ("P", &name), ("D", &what)]);
        }
        w.by = 1 - w.by;
        if n == 0 || w.rng.f32() < 0.4 {
            w.says(part, Scene::Desk, Card::Score(g.id), &AGREES, &with);
        }
        // Somebody of the first game answers for it, and a coach of the second.
        if n == 0 {
            let all = talk::heard(l, g);
            let pick = all.iter().find(|s| s.good != harsh).or(all.first()).filter(|s| !s.asked.is_empty());
            if let Some(s) = pick {
                let p = l.p(s.uid);
                let name = who(p);
                w.says("IN THEIR OWN WORDS", Scene::Desk, Card::Person(s.uid, figures(p, &s.why)), &TO_PLAYER, &[("P", &name)]);
                for a in s.asked.iter().take(2) {
                    let card = Card::Person(s.uid, figures(p, &s.why));
                    w.items.push(Item { scene: Scene::Player(s.uid, true), card: card.clone(), part: "IN THEIR OWN WORDS", who: a.by.into(), what: title(&c.name), text: a.q.clone(), voice: Voice::Calm });
                    w.items.push(Item { scene: Scene::Player(s.uid, false), card, part: "IN THEIR OWN WORDS", who: p.said(), what: format!("{}, {}", title(p.pos.name()), p.club.map_or("Free agent".into(), nick)), text: a.a.clone(), voice: if s.good { Voice::Loud } else { Voice::Harsh } });
                }
                talked.push(s.uid);
                w.by = 1;
                w.says("IN THEIR OWN WORDS", Scene::Close, Card::Person(s.uid, figures(p, &s.why)), &AGREES, &with);
            }
        } else if n == 1 {
            let club = if harsh { lose } else { win };
            let coach = &l.club(club).staff[1.min(l.club(club).staff.len() - 1)];
            let (name, t) = (format!("{} {}", coach.role.name().to_lowercase(), title(&coach.name())), nick(club));
            w.says("THE COACH'S OFFICE", Scene::Desk, Card::Score(g.id), &TO_COACH, &[("P", &name), ("T", &t)]);
            let v = [Voice::Harsh, Voice::Funny, Voice::Calm, Voice::Loud, Voice::Calm, Voice::Numbers, Voice::Calm, Voice::Numbers][coach.nature as usize % 8];
            let says = w.picks(v, if club == win { &WON } else { &LOST });
            w.items.push(Item { scene: Scene::Coach(club, 1), card: Card::Score(g.id), part: "THE COACH'S OFFICE", who: title(&coach.name()), what: format!("{}, {t}", title(coach.role.name())), text: says.into(), voice: v });
        }
    }
    // Whose side they are on.
    if let Some(t) = c.persona.loves.filter(|t| (*t as usize) < l.clubs.len()) {
        let line = LOVES[(w.rng.next_u64() % 3) as usize].replace("{T}", &nick(t));
        let by = w.by;
        w.items.push(Item { scene: Scene::Close(by), card: Card::Table(table(l)), part: "THE STANDINGS", who: c.anchors[by].name.clone(), what: title(&c.show), text: line, voice: Voice::Loud });
        w.by = 1 - by;
    }
    if week <= l.rules.weeks() && let Some(top) = l.table().first().copied() {
        let (t, n) = (nick(top.club), top.text());
        w.says("THE STANDINGS", Scene::Desk, Card::Table(table(l)), &TABLE, &[("T", &t), ("N", &n)]);
        w.by = 1 - w.by;
    }
    // What else there was: the largest move of that week.
    if let Some(x) = l.wire.iter().rev().filter(|x| x.year == l.year && x.week == week).find(|x| matches!(x.kind, Kind::Trade | Kind::Fired | Kind::Hired | Kind::Rule)) {
        let t = said(l, &x.text);
        let card = if x.uid != 0 { Card::Person(x.uid, figures(l.p(x.uid), "")) } else { Card::Sign };
        w.says("LEAGUE NEWS", Scene::Close, card, &NEWS, &[("P", &t)]);
        w.by = 1 - w.by;
    }
    // And what comes next.
    let mut next: Vec<&Game> = l.games.iter().filter(|g| g.year == l.year && g.week == week + 1 && g.played.is_none()).collect();
    next.sort_by_key(|g| (l.carried(g) != Some(k), (l.odds(g.home, g.away).home * 100.0 - 50.0).abs() as i32, g.id));
    if let Some(g) = next.first() {
        let o = l.odds(g.home, g.away).home;
        let (fav, dog, pct) = if o >= 0.5 { (g.home, g.away, o) } else { (g.away, g.home, 1.0 - o) };
        let (a, b, n) = (nick(fav), nick(dog), format!("{:.0}", pct * 100.0));
        w.says("NEXT WEEK", Scene::Desk, Card::Next(g.id), &NEXT, &[("W", &a), ("L", &b), ("N", &n)]);
        w.by = 1 - w.by;
    }
    w.by = 0;
    w.says("GOOD NIGHT", Scene::Desk, Card::Sign, &BYE, &[]);
    w.items.push(Item { scene: Scene::End, card: Card::Sign, part: "", who: String::new(), what: String::new(), text: c.motto.clone(), voice: Voice::Calm });
    let _ = (w.l, MOST, talked);
    Some(Show { channel: k, year: l.year, week, items: w.items, heads })
}

/// A line of the wire, as it is said: not in capitals.
fn said(l: &League, t: &str) -> String {
    let mut out = String::new();
    let names: Vec<String> = l.people.iter().filter(|p| t.contains(&p.name())).map(|p| p.said()).collect();
    // (A place in words, not in letters.)
    let t = super::people::ALL.iter().fold(t.to_string(), |t, p| t.replace(&format!(" {} ", p.short()), &format!(" {} ", p.name())));
    for s in t.split_inclusive(['.', ':']) {
        let low = s.to_lowercase();
        let lead = low.len() - low.trim_start().len();
        out.push_str(&low[..lead]);
        out.extend(low[lead..].chars().take(1).flat_map(|c| c.to_uppercase()));
        out.extend(low[lead..].chars().skip(1));
    }
    for n in names.iter().cloned().chain((0..l.clubs.len() as u8).map(nick)) {
        out = out.replace(&n.to_lowercase(), &n);
    }
    out.trim().to_string()
}

fn table(l: &League) -> Vec<(u8, String)> {
    l.table().iter().take(6).map(|r| (r.club, r.text())).collect()
}

/// What stands beside somebody's picture.
fn figures(p: &Person, did: &str) -> Vec<(String, String)> {
    let mut out = vec![("POSITION".to_string(), p.pos.name().to_string()), ("AGE".into(), p.age.to_string())];
    if !did.is_empty() {
        out.push(("THIS GAME".into(), did.to_uppercase()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_of_shows() {
        let mut l = League::found(12);
        while l.new_channel() {}
        l.channels[1].persona.loves = Some(3);
        let (mut shows, mut quiet, mut plays, mut talks, mut coaches) = (0, 0, 0, 0, 0);
        for _ in 0..7 {
            l.advance_week();
            let w = l.week - 1;
            for k in 0..MOST {
                let Some(s) = show(&l, k, w) else { quiet += 1; continue };
                shows += 1;
                assert!(s == show(&l, k, w).unwrap() && s.items.len() >= 10 && !s.heads.is_empty());
                assert!(s.items[0].scene == Scene::Title && s.items.last().unwrap().scene == Scene::End);
                for i in &s.items {
                    assert!(i.text.is_ascii() && !i.text.contains(['{', '}']) && !i.text.contains("  ") && !i.text.replace("...", "").contains(".."), "{i:?}");
                    match i.scene {
                        Scene::Play(g, n) => { plays += 1; assert!(worth(&l.game(g).unwrap().played.as_ref().unwrap().snaps[n])) }
                        Scene::Player(..) => talks += 1,
                        Scene::Coach(..) => coaches += 1,
                        _ => {}
                    }
                }
                if std::env::var("SHOW").is_ok() && w == 5 {
                    println!("\n==== {} on {} ({})", l.channels[k].show, l.channels[k].name, l.channels[k].persona.says());
                    s.items.iter().for_each(|i| println!("[{}] {:?}\n   {} ({}): {}", i.part, i.scene, i.who, i.what, i.text));
                }
            }
        }
        assert!(shows > 15 && quiet > 8 && plays > shows && talks > shows && coaches * 2 > shows, "{shows} shows, {quiet} without, {plays} plays, {talks} answers, {coaches} coaches");
        assert_eq!(title("THE WIRE ROOM"), "The Wire Room");
    }
}
