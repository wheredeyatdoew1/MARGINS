//! The night somebody is chosen: whether they are in the building or at home, who is with them, how they take it, and
//! what everybody says. Made out of who they are and nothing else, so the same pick always goes the same way.

use super::founding::Step;
use super::people::{Person, Uid, Voice};
use super::{League, Pick};
use crate::crew::{Look, SKIN, Suit};
use crate::stage::CLUBS;
use russet_core::components::Rng;

/// How somebody takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feel {
    /// A nod, and up.
    Still,
    /// Knew it all along.
    Cool,
    /// Off the seat before it is over.
    Burst,
    /// Has to hold their face for a moment.
    Tears,
    /// One fist.
    Fist,
    /// For whoever is watching.
    Show,
    /// Hears it, and doesn't believe it.
    Shock,
}

/// Somebody who came along.
#[derive(Debug, Clone)]
pub struct Friend {
    /// "my mom"
    pub who: &'static str,
    pub look: Look,
    pub suit: Suit,
}

#[derive(Debug, Clone)]
pub struct Night {
    pub uid: Uid,
    pub club: u8,
    pub pick: Pick,
    /// Counted from the first one of all.
    pub n: u32,
    /// They wait at home.
    pub home: bool,
    /// Only the main part of it is shown.
    pub short: bool,
    pub feel: Feel,
    pub friends: Vec<Friend>,
    /// Who speaks for the club: their name, what they are, what they look like.
    pub voice: (String, &'static str, Look),
    /// What they say, one after the other, and then what whoever was chosen says.
    pub calls: Vec<String>,
    pub says: Vec<String>,
    /// Which of those is about their unit.
    pub unit: usize,
    pub seed: u64,
}

type Each = [&'static [&'static str]; 5];

// (By voice: hedging, blunt, brash, steady, hot.)
const WITH: Each = [
    &["I want to thank {who}. I would have stayed in bed today, honestly.", "Thank you to {who}. They said this would happen. I said please don't say that out loud.", "I'm holding {whose} hand and I don't think I can let go yet. Thank you.", "{Who} is asleep, I think. {Who} said wake me if it happens. It happened.", "I owe {who} an apology. I bet against this."],
    &["{Who} drove me to every practice there was. That's it. That's the thank you.", "Thank {who}. Not me.", "{Who} knows. I don't have to say it.", "{Who} sat through every bad game. That counts.", "Ask {who}. I was always going to be here."],
    &["First of all, {who}: I told you. I TOLD you.", "Shout out to {who}, the only one who believed it as loud as I did.", "{Who} is getting a house. I'm saying it on camera so I can't take it back.", "{Who} has been telling the whole street since I was six. Turns out that wasn't lying, that was early.", "Put the camera on {who}. That's where I get it from."],
    &["None of this starts without {who}. Everything I do out there has their name on it too.", "I had good people around me. {Who} most of all. Thank you.", "{Who} worked two jobs so I could work on one thing. I won't forget what that cost.", "{Who} never missed a game. Not one. So this one is ours.", "There were winters when {who} kept me going and never said a word about it. I noticed."],
    &["{Who}! {Who}! WE DID IT! I can't even talk right now!", "I promised {who} I wouldn't cry. Look at me. LOOK at me!", "Everything, everything, everything is because of {who}. I love you so much!", "{Who} is CRYING! I'm crying! The camera person is crying!", "Do you know how many times {who} told me to calm down? NOT TODAY!"],
];
const ALONE: Each = [
    &["It's just me here. I didn't tell anybody, in case it didn't happen.", "I practiced this in the mirror and now I can't remember any of it. Thank you, I think?", "Sorry. Nobody else is here, so you're the first to see me like this.", "I set out two chairs, so it wouldn't look like this. It looks like this."],
    &["Nobody here. I like it quiet.", "Did it alone. Doing the next part with a team.", "No speech. Thank you.", "Just me and the noise next door."],
    &["I sent everybody home. A moment like this, you want the whole couch.", "You're looking at the party. I'm the party.", "I don't need a crowd. They come later.", "I told everybody to watch it at home. That's called ratings."],
    &["The people who got me here know who they are. I'll call every one of them tonight.", "It's quiet in here, and that's fine. I wanted to hear it properly.", "I'd like to thank the ones who couldn't be here. They'd have liked this.", "There's an empty seat here for somebody. They know."],
    &["I'm all by myself and I'm screaming and the neighbors are going to call somebody!", "There's nobody to hug! Can I hug the camera? I'm hugging the camera!", "I ran around the block already. Twice. Nobody's here, I had to tell a dog!", "Is this LIVE? Hi! I'm alone! I'm fine! I'm so FINE!"],
];
const TOWN: Each = [
    &["Nobody from {town} ever gets this far. I keep waiting for somebody to say there's been a mistake.", "They took a chance on me at {school}. I hope I was worth it. I think I was.", "I left {town} with one bag and a spare arm. I still have the bag.", "At {school} they asked me what my plan was. I didn't have one. This is better."],
    &["{town}. Look it up.", "{school} taught me one thing. Show up.", "Cold in {town}. Loud in here. I'll manage.", "{school}. Best four years. Moving on."],
    &["{town} is going to need a sign. A big one. With my face.", "{school} is retiring my locker. They don't know it yet.", "They named a sandwich after me in {town}. Now they'll have to charge more for it.", "{school} had a good team before me. I'm told. I never asked."],
    &["There are kids in {town} up past their bedtime for this. Go to sleep. Then get to work.", "Four in the morning at {school}, every day, in the cold. This is what that was for.", "Everybody at {school} knows what the first bus sounds like. I took it for four years.", "In {town} you fix what you have. I'd like to bring some of that with me."],
    &["{town}! Everybody in {town}! TURN YOUR LIGHTS ON!", "I got cut in my first year at {school}! CUT! And look at where I'm standing!", "{school}! We lost by forty in my first game! FORTY! AND I'M HERE!", "Somebody in {town} owes me a LOT of money right now! You know who you are!"],
];
const HEAD: Each = [
    &["It's heavier than I thought. And it's really mine? I can keep it?", "Look at the paint. I'm afraid to touch it.", "Can it hear me? Hi. It's me. Sorry about the last four years.", "I'm going to scratch it. I know I'm going to scratch it.", "I had a whole thing prepared about this and it's just gone. It's so shiny."],
    &["Good paint. Won't stay that way.", "We're not done, me and this one.", "Looks mean. Good.", "It had dents. I'll put them back.", "That's my number on there. Works for me."],
    &["Look at us. No, really. Take a second and look at us.", "It was always going to look good. In these colors it's almost unfair.", "Somebody is going to hang a picture of this on a wall. Several somebodies.", "You painted it in your colors, I know. From today they're ours.", "Careful with that. It's worth more than it was a minute ago."],
    &["I built the first arm of this unit with my own hands. Seeing it in these colors means more than I can say.", "This is the last time it will be this clean. I plan to earn every scratch.", "Somebody painted this by hand. I'd like to meet them and say thank you.", "We learned to walk together, this unit and me. Now look at the two of us.", "It's lighter than I remember, or I'm standing straighter."],
    &["LOOK AT IT! Look at the PAINT! Hey! Hey, buddy! We made it!", "I've been staring at bare metal for four years! FOUR YEARS! And now it's THIS!", "It SMELLS like paint! That's the best smell in the WORLD!", "Nobody touch it! Okay, you can touch it! EVERYBODY touch it!", "I'm never putting this down! I'm going to SLEEP with it on!"],
];
const BARE: Each = [
    &["We've been sitting here all day, the two of us. It hasn't said much either.", "It's never had any paint on it. I didn't want to get its hopes up.", "I told it first. I know that's strange. It felt right.", "I keep apologizing to it for the leg. Now somebody can fix the leg.", "It's missing a panel. I put tape there. I hope that's not a problem."],
    &["It gets its color tomorrow. I get to work tomorrow.", "Bare metal still hits.", "Found it in a ditch. Look at it now.", "It's ugly. It works. Same as me.", "No paint, no problem. Paint's fine too."],
    &["Say goodbye to the grey. Next time you see this one, you'll need sunglasses.", "Every scrap on this unit came out of that yard. Best looking thing on this street, after me.", "You see grey. I see a legend with its coat off.", "I turned down a silver one for this. I have an eye.", "It's going to need a bigger garage. We both are."],
    &["I put this unit together on this floor, piece by piece. It has waited as long as I have.", "It's been grey its whole life. Tomorrow it wears something that means something.", "Every part in it was somebody else's once. It runs like it was always one thing.", "We fixed the knee last night, just in case. I'm glad we did.", "I used to do my homework leaning on its leg."],
    &["You hear that? You're getting PAINT! They're going to PAINT you!", "I slept next to this thing so nobody would take it! And now we both have a home!", "It moved! Did you see that? It KNOWS! It knows we got picked!", "I built this out of a WASHING MACHINE! And it's going to the league!", "No more tape! NO MORE TAPE! We're getting real parts!"],
];
const LATE: Each = [
    &["I'd stopped counting the names. I thought the call was somebody selling something.", "I made peace with it an hour ago. Now I have to undo all that.", "I was about to turn the light off. I'm really glad I'm bad at going to bed.", "Is there a prize for waiting? No? This is fine. This is great."],
    &["{n} names before mine. I wrote them down.", "Late. Fine. I'm still here.", "Waited longer for a bus.", "{n} chances to be smart. One club was."],
    &["{n} mistakes tonight. I'll be meeting every one of them.", "They saved the best for when everybody had gone to bed.", "Good things come to those who wait. I'm the good thing. They waited.", "{n} picks. Somebody's going to lose their job over that."],
    &["It doesn't matter when your name is called. It matters what they say about it in five years.", "I'm not upset about the wait. The wait is why I'm any good.", "Down here nobody hands you anything. I've trained for that my whole life.", "The list ends, and then the work starts. For all of us at the same time."],
    &["{n} picks! I sat through {n} PICKS! I'm not even mad! I'm so mad!", "Every single one that passed on me, I hope you've got a good memory, because I DO!", "I ate TWO dinners waiting for this! I was going to start on a THIRD!", "They said late rounds! I said ANY round! I'd have come for FREE! Don't tell them that!"],
];
const OLD: Each = [
    &["Everybody starts at nothing, they said. I already know how to do that part.", "At {age} you don't expect a phone call. Not a good one."],
    &["{age} years old. Still not done.", "New shirt. Same job."],
    &["They put every player in the world in one room, and somebody pointed at me. Of course they did.", "At {age} I'm like the good furniture. You keep it."],
    &["A new league, a clean floor. Somebody has to be first through the door every day. That can be me.", "I've been through enough to know what this is worth."],
    &["A whole new league! And I'm IN it! Day one! DAY ONE!", "{age} and I feel like I'm twelve! Don't write that down! Write that down!"],
];
const LAST: Each = [
    &["So, {city}, I'll try not to make you regret it.", "I'll see you soon, {city}. I hope that's all right.", "I've never been to {city}. I hear it's nice. I'd have said yes anyway.", "Thank you, {nick}. I'll bring snacks. I don't know why I said that.", "Tell {city} I'm a slow starter. And then I'm not."],
    &["{city}. When do we start?", "See you Monday.", "Send me the playbook.", "{nick}. Good. Let's work.", "That's all. Turn the camera off."],
    &["{city}, clear your Sundays. The {nick} have arrived, and I brought them.", "To everybody who has to play the {nick} now: sorry. Not really.", "Print the shirts, {city}. Print more than you think.", "The {nick} just got a lot harder to look away from.", "I hope {city} likes noise."],
    &["To {city}: I'll be the first one in, and I'll leave the place better than I found it.", "The {nick} got somebody who works. That's a promise I know how to keep.", "{city}, you'll know me by the second week. Judge me then.", "I don't have big words for {city}. I'll have good Sundays.", "To the {nick}: thank you for the trust. I'll carry it carefully."],
    &["{city}, I'm going to run through a WALL for you! Show me the wall!", "LET'S GO {NICK}! Let's go, let's go, let's GO!", "{NICK}! {NICK}! {NICK}! Say it with me!", "When's the first game? Is it tomorrow? CAN it be tomorrow?", "{city}! I don't know where that IS but I'm on my WAY!"],
];

const FAMILY: [(&str, &str, u8); 9] = [("my mom", "my mom's", 1), ("my dad", "my dad's", 0), ("my sister", "my sister's", 1), ("my brother", "my brother's", 0), ("my grandma", "my grandma's", 1), ("my best friend", "my best friend's", 2), ("my old coach", "my old coach's", 2), ("my cousin", "my cousin's", 2), ("my uncle", "my uncle's", 0)];

fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
fn calm(t: &str) -> String {
    t.split(' ').map(|w| capital(&w.to_lowercase())).collect::<Vec<_>>().join(" ")
}

pub fn feel(p: &Person) -> Feel {
    use Feel::*;
    // (By their numbers in [`super::people::CHARACTERS`].)
    [Still, Still, Cool, Cool, Burst, Fist, Tears, Fist, Show, Still, Shock, Fist][p.character as usize % 12]
}

/// How it goes when this club has just chosen them, as the `n`th of all.
pub fn night(l: &League, uid: Uid, pick: Pick, n: u32) -> Night {
    let p = l.p(uid);
    let seed = l.seed ^ (uid as u64) << 20 ^ (l.year as u64) << 44;
    let mut rng = Rng::stream(seed, "night");
    let first = l.step_is(Step::Draft) || l.founding.is_none() && pick.year == 1 && !p.prospect && p.drafted[0] == 0;
    let own = l.you == Some(pick.owner);
    // (Those who are sure to go early are asked to come.)
    let home = rng.f32() < match pick.round { 1 => 0.36, 2 => 0.70, _ => 0.86 };
    let short = pick.round > 1 && !own;
    let many = if home { [0, 0, 1, 1, 2, 2, 3] } else { [1, 2, 2, 2, 3, 3, 3] }[(rng.next_u64() % 7) as usize];
    let mut all: Vec<usize> = (0..FAMILY.len()).collect();
    super::shuffle(&mut all, &mut rng);
    let plain: [[u8; 3]; 8] = [[92, 98, 126], [150, 92, 88], [206, 196, 176], [84, 116, 104], [66, 64, 84], [184, 150, 92], [120, 88, 132], [176, 184, 198]];
    let friends: Vec<Friend> = all.into_iter().take(many).map(|k| {
        let (who, _, sex) = FAMILY[k];
        let woman = match sex { 0 => false, 1 => true, _ => rng.f32() < 0.5 };
        let own = p.look.skin as i32 + (rng.next_u64() % 3) as i32 - 1;
        let skin = if k >= 5 && k != 7 { rng.next_u64() as u8 % SKIN.len() as u8 } else { own.clamp(0, SKIN.len() as i32 - 1) as u8 };
        let mut look = Look::fresh(rng.next_u64(), woman, (rng.next_u64() % 3) as u8, skin);
        // (Nobody comes to this in a headset.)
        (look.gear, look.cut) = (3, [2, 3, 4, 5, 4, 2][look.cut as usize % 6]);
        if matches!(k, 0 | 1 | 4 | 6 | 8) {
            // (Hair somebody of their age might have.)
            (look.tint, look.dip) = (if k == 4 { 6 } else { [0, 1, 2, 7][(rng.next_u64() % 4) as usize] }, 0);
        }
        let c = |rng: &mut Rng| plain[(rng.next_u64() % 8) as usize];
        Friend { who, look, suit: Suit([c(&mut rng), c(&mut rng), c(&mut rng)]) }
    }).collect();
    let club = &CLUBS[pick.owner as usize % CLUBS.len()];
    let staff = &l.club(pick.owner).staff;
    let speaker = &staff[if rng.f32() < 0.6 { 0 } else { 1 }.min(staff.len() - 1)];
    let hash = speaker.name().bytes().fold(7u64, |h, b| h.wrapping_mul(131) + b as u64);
    let mut look = Look::fresh(hash, speaker.woman, (hash % 3) as u8, (hash / 7 % 8) as u8);
    (look.gear, look.cut, look.made) = (3, 5, 1);
    let (city, nick, name) = (calm(&club.town), calm(&club.name), p.said());
    let nth = |n: u32| format!("{n}{}", match (n % 10, n % 100 / 10) { (_, 1) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" });
    let which = if first { format!("With the {} pick of the very first draft", nth(n)) } else { format!("With the {} pick in the season {} draft", nth(n), pick.year) };
    let pos = p.pos.name().to_lowercase();
    let from = if home { if p.town.is_empty() { "Good evening, wherever you are.".to_string() } else { format!("Good evening to {}.", p.town) } } else { ["Come on up.", "Come and get what is yours.", "Get up here."][(rng.next_u64() % 3) as usize].to_string() };
    // (Some never went to a college; and some don't say where they are from.)
    let of = if p.school.is_empty() { String::new() } else { format!(", {}", p.school) };
    let calls = if short {
        vec![format!("{which}, the {nick} select {name}, {pos}{of}.")]
    } else {
        vec![format!("{which}, the {city} {nick} select..."), format!("{name}! {}{of}. {from}", capital(&pos))]
    };
    // What they say to it.
    let v = p.voice();
    let k = [Voice::Hedging, Voice::Blunt, Voice::Brash, Voice::Steady, Voice::Hot].iter().position(|x| *x == v).unwrap_or(3);
    // (One line after the other for all who talk like this, so that a night doesn't repeat itself before it has to.)
    let before = l.draft.taken.iter().take(n.saturating_sub(1) as usize).filter(|t| l.p(**t).voice() == v).count();
    let round = Rng::stream(l.seed ^ (l.year as u64) << 9, "lines").next_u64() as usize;
    let pick_ = |e: &Each| e[k][(round / (e[k].len() + k) + before) % e[k].len()].to_string();
    let thanks = pick_(if friends.is_empty() { &ALONE } else { &WITH });
    let middle = if first && p.age > 24 { pick_(&OLD) } else if n > 14 && !first { pick_(&LATE) } else { pick_(&TOWN) };
    let unit = pick_(if home { &BARE } else { &HEAD });
    let last = pick_(&LAST);
    let (who, whose) = friends.first().map_or(("everybody", "everybody's"), |f| (f.who, FAMILY.iter().find(|x| x.0 == f.who).map_or("", |x| x.1)));
    let fill = |t: String| (if p.school.is_empty() { t.strip_prefix("{school}").map_or_else(|| t.clone(), |r| format!("My school{r}")).replace("{school}", "my school") } else { t }).replace("{who}", who).replace("{Who}", &capital(who)).replace("{whose}", whose).replace("{town}", if p.town.is_empty() { "home" } else { &p.town }).replace("{school}", &p.school).replace("{city}", &city).replace("{nick}", &nick).replace("{NICK}", &nick.to_uppercase()).replace("{n}", &(n - 1).to_string()).replace("{age}", &p.age.to_string());
    let says: Vec<String> = if short { vec![unit, last] } else { vec![thanks, middle, unit, last] }.into_iter().map(fill).collect();
    Night { uid, club: pick.owner, pick, n, home, short, feel: feel(p), friends, voice: (speaker.name(), speaker.role.name(), look), calls, unit: says.len() - 2, says, seed }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::league::DRAFT;

    /// A whole draft, and nobody is left without words: nothing that still has to be filled in, nothing too long for the
    /// screen, and some are at home, some alone.
    #[test]
    fn everybody_has_something_to_say() {
        let mut l = League::found(31);
        while l.week < DRAFT {
            l.advance();
        }
        let mut all = Vec::new();
        while l.draft_goes_on() {
            let (pick, u) = l.draft_pick(None).unwrap();
            all.push(night(&l, u, pick, l.draft.taken.len() as u32));
        }
        let mut b = League::with(9, crate::league::shape::shaped(0), true);
        (0..2).for_each(|_| b.founds());
        for _ in 0..60 {
            let (pick, u) = b.draft_pick(None).unwrap();
            all.push(night(&b, u, pick, b.draft.taken.len() as u32));
        }
        for n in &all {
            for t in n.calls.iter().chain(&n.says) {
                assert!(!t.contains('{') && t.is_ascii() && t.len() < 170, "{t}");
            }
            assert!(!n.says.is_empty() && !n.voice.0.is_empty());
        }
        let count = |f: &dyn Fn(&Night) -> bool| all.iter().filter(|n| f(n)).count();
        assert!(count(&|n| n.home) > 10 && count(&|n| !n.home) > 10);
        assert!(count(&|n| n.home && n.friends.is_empty()) > 2 && count(&|n| n.friends.len() > 1) > 10);
        assert!(count(&|n| n.short) > 0 && count(&|n| !n.short) > 0);
    }
}
