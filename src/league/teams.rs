//! Where the clubs of a new league come from: a town, a name, three letters, colours that go with the name and with each
//! other, a uniform made of them, a crest, and what they tell about themselves. All of it by chance, none of it at random:
//! what goes together was settled by whoever sews ([`outfit`]).

use super::closet::unlike;
use crate::coats::{Coat, Coats, PARTS};
use crate::forge::{PATTERNS, Paint, Rgb};
use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

/// How a club came into its league: what it is called and wears until somebody changes that.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Came {
    pub town: String,
    pub name: String,
    pub short: String,
    pub paint: Paint,
    /// Which crest ([`crate::brand::SHAPES`]).
    pub crest: u16,
    pub bio: String,
    pub founded: String,
    pub lore: String,
}

/// What a name is about, which says what colours it can have.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Fire, Gold, Leaf, Sea, Sky, Night, Rose, Earth, Steel, Ice, Venom, Any,
}
use Kind::*;

const NAMES: [(Kind, &str); 12] = [
    (Fire, "Embers,Furnaces,Sparks,Matchsticks,Torches,Pyres,Cinders,Phoenixes,Fireflies,Bonfires,Blazers,Smelters,Hot Rods,Dragons,Flares,Chilis,Kilns,Red Foxes,Scorchers,Backdrafts,Brimstones"),
    (Gold, "Lanterns,Honeybees,Noonbells,Marigolds,Trumpets,Golden Rams,Harvesters,Bumblebees,Canaries,Jackpots,Sundials,Dandelions,Wheelhouses,Treasurers,Lemons,Beekeepers,Goldfinches,Amber Room,Doubloons"),
    (Leaf, "Ferns,Thickets,Mossbacks,Crickets,Mantises,Evergreens,Brambles,Clovers,Grasshoppers,Willows,Gardeners,Geckos,Parrots,Pickles,Iguanas,Hedgehogs,Lumberjacks,Sprouts,Artichokes,Tree Frogs,Pine Martens"),
    (Sea, "Tides,Sea Serpents,Breakers,Riptides,Otters,Barnacles,Eels,Lagoons,Narwhals,Harpooners,Mermaids,Seahorses,Dredgers,Undertow,Pelicans,Octopuses,Lighthouses,Manatees,Sea Dogs,Ferrymen,Clams"),
    (Sky, "Cranes,Thunderheads,Swallows,Zephyrs,Balloons,Bluebirds,Cyclones,Gliders,Kingfishers,Weathervanes,Sparrows,Jet Streams,Cloudbreakers,Dirigibles,Skylarks,Propellers,Albatrosses,Barometers,Magpies,High Wires,Gales"),
    (Night, "Midnights,Bats,Ghosts,Moonrakers,Phantoms,Velvets,Sorcerers,Nightjars,Violets,Eclipses,Astronauts,Ravenswood,Sleepwalkers,Constellations,Jesters,Insomniacs,Orchids,Satellites,Banshees,Night Shift"),
    (Rose, "Flamingos,Valentines,Roses,Axolotls,Bubblegums,Corsairs,Peonies,Lipsticks,Cherries,Ballerinas,Salmon,Heartbreakers,Pompoms,Hibiscus,Bandits,Poppies,Pink Slips,Garnets,Crushers,Prawns"),
    (Earth, "Mudlarks,Badlands,Armadillos,Bison,Moles,Potters,Prospectors,Jackrabbits,Mammoths,Bricklayers,Camels,Tumbleweeds,Wild Mules,Plowmen,Bloodhounds,Saddlers,Woodchucks,Ox Drivers,Quarrymen,Hazelnuts,Groundhogs"),
    (Steel, "Hammers,Anvils,Locomotives,Rivets,Gargoyles,Ironclads,Sledges,Boilermakers,Pistons,Wrecking Crew,Freighters,Magnets,Zeppelins,Gravediggers,Turnstiles,Switchmen,Cobblestones,Machinists,Bulldozers,Crowbars"),
    (Ice, "Glaciers,Snowplows,Icebreakers,Polar Bears,Landslides,Frostbites,Snowbirds,Snow Owls,Icicles,Blizzards,Ermines,Skaters,Permafrost,Arctic Foxes,Sleds,Snowmen,White Caps,Lynxes,Woolly Hats,Northerners"),
    (Venom, "Vipers,Toxins,Scorpions,Mambas,Alchemists,Neon,Radioactives,Widows,Tarantulas,Mosquitoes,Swamp Things,Limes,Mad Hatters,Static,Glowworms,Hex,Jellyfish,Chameleons,Voltage"),
    (Any, "Tailors,Bellringers,Pilots,Jugglers,Outlaws,Cartographers,Drummers,Porcupines,Roosters,Goats,Ferrets,Mapmakers,Lamplighters,Tricksters,Commuters,Librarians,Pigeons,Raccoons,Gatecrashers,Stuntmen,Understudies,Moose,Stoats,Ostriches,Locksmiths,Mailmen,Encores,Yetis,Janitors,Marching Band"),
];

const TOWNS: &str = "Alder Point,Amberwick,Ashgrove,Bayhollow,Beacon Falls,Bellweather,Birchmoor,Black Fen,Bluestem,Bramble Hill,Brasswick,Briarcliff Cove,Bridgewater Row,Brinemouth,Brookhaven Flats,Buckthorn,Candlewick,Cedar Hollow,Chalk Ridge,Cherrywood,Clearwell,Cobalt Bay,Cold Harbor,Copper Gulch,Cottonmill,Crabtree,Crescent Dunes,Crosswater,Dappled Vale,Deepford,Dovecote,Driftwood,Dry Creek,Dunmarrow,Eastlight,Ebonvale,Eldermere,Elkhorn Pass,Emberton,Fairwater,Fallowfield,Farrow Bend,Fernside,Flintlock,Foxglove,Freshwater,Galehaven,Garnet Hills,Glasswater,Glenrook,Gooseneck,Granite Fork,Grayling,Greywater,Gull Island,Hammerfield,Harrowgate Mills,Hartsong,Haven Rock,Hazelton Heath,Heathermoor,Highbridge,Hollyhock,Honeywell Green,Hourglass,Indigo Bay,Ivyport,Jasper Falls,Kestrel Rise,Kettleburn,Lakemont Shore,Lantern Hill,Lavender Flats,Limestone,Little Orbit,Lockhaven Pier,Lone Pine Junction,Longshadow,Lowtide,Magnolia Bend,Maplecross,Marrowbone,Meadowlark,Merrow,Millstone,Mirror Lake,Mistral,Moonbrook,Mossgate,Mulberry,Nettlefield,New Dorset,Nightingale,North Quarry,Oakhurst Down,Old Ferry,Orchard Row,Otterburn,Oxbow,Paper Mill,Pebble Beach Road,Pepperidge,Pinecrest,Plumwood,Port Calloway,Port Solace,Prairie Bell,Queensferry Dock,Quietwater,Ravenhill,Red Clay,Riverbend,Rook Harbor,Rosehip,Rust Valley,Saffron Hill,Sagebrook,Saint Orla,Sandpiper,Scarlet Mesa,Seven Bells,Shadow Creek,Silverton Gap,Slatecombe,Snowdrop,Southmarsh,Spindle City,Starling,Steeplechase,Still River,Sugar Hollow,Summerlin Cross,Sycamore,Tallgrass,Tamarack,Tanglewood,Thornbury Gate,Three Kettles,Timberline,Tin Roof,Tumbledown,Upper Lark,Velvet Bay,Vinegar Hill,Violet Springs,Walnut Grove,Waxwing,West Ember,Whistledown,White Heron,Wickerby,Wildwood Lane,Willowbrook,Winterbourne,Wolfram,Woodsmoke,Yarrow,Yellowknoll,Zephyr Cove";

const FOUNDED: [&str; 24] = ["2 January", "17 January", "6 February", "22 February", "9 March", "27 March", "5 April", "19 April", "2 May", "21 May", "8 June", "26 June", "3 July", "24 July", "10 August", "29 August", "7 September", "18 September", "4 October", "25 October", "9 November", "20 November", "6 December", "30 December"];

/// {N}: the name, {T}: the town.
const BIOS: [&str; 30] = [
    "{T} had a stadium before it had a hospital, and nobody there thinks that was the wrong way round.",
    "They have sold out every home game since the roof was fixed. They sold out most of them before that, too.",
    "The {N} play as if somebody told them they couldn't. Somebody in {T} usually has.",
    "A small town with a long memory. Ask about the bad season and you will be told which chair to leave.",
    "Loud at home, polite away, and never on time for either.",
    "The badge came first. The team was put together afterwards, to give the badge something to do.",
    "Half of {T} works for the club. The other half has opinions about how that is going.",
    "They run it when they should throw it and throw it when they should punt it. It works more often than it ought to.",
    "Nobody leaves {T} early on a game day. The road out is one lane, and it belongs to the band.",
    "The {N} have never had the most money. They have always had the best parking.",
    "Every kid in {T} can draw the crest from memory. Some of them do it on things that aren't theirs.",
    "They believe in defense, in soup, and in not talking about last year.",
    "It rains on their practice field and nowhere else. They have stopped asking why.",
    "The stands are steep enough that the last row can read the playbook. They shout suggestions.",
    "Older than the road that leads to them, and about as straight.",
    "They keep the lights on all week in {T}. It scares the visitors, which is what it is for.",
    "A club built out of spare parts, which is also how they build their units.",
    "The {N} don't rebuild. They just get quiet for a while.",
    "{T} is two hours from anywhere, and by the fourth quarter it feels like more.",
    "They wear their colors to weddings. Nobody has ever been asked to change.",
    "The first club in the county to let pilots pick their own music. The last one to regret it.",
    "The whole town learned the snap count. It had to be changed at halftime.",
    "Somebody in {T} is always painting something in these colors. The bridge is on its ninth coat.",
    "They lost their first eleven games and threw a parade for the twelfth. They lost that one as well.",
    "People move to {T} for the quiet and stay for the noise.",
    "Tough to like, tougher to beat, and very good at chess for some reason.",
    "The {N} have a rule against giving up and another one against explaining it.",
    "Their mascot has been ejected more often than any player in the league.",
    "They hand out blankets in the cold and take them back when they are behind.",
    "Nobody expects much of them. They have built a whole trophy room out of that.",
];

const LORES: [&str; 26] = [
    "The name was a misprint on the first ticket. They had four hundred printed and no money for more, so they became the {N}.",
    "There is a locked door under the west stand of {T}. Every new coach is given the key, and so far every one of them has given it back.",
    "The first game was stopped by a wedding that had booked the same field. Both were finished by dark. The couple still has seats.",
    "They were founded by nine neighbors who couldn't agree on anything else. The minutes of that meeting are read out once a year, and they still can't.",
    "A unit walked home on its own after the first defeat, eleven miles, and was waiting at the gate in the morning. Nobody has explained it. It has a plaque.",
    "The ball from their first win is in the wall of the stadium. They know which wall. They do not say.",
    "Their founder said the club would last a week. It is painted over the tunnel, with the number of weeks since.",
    "The colors come from what was left in the paint shop of {T} on a Sunday. By Monday nobody could imagine any others.",
    "Three times they were told to move and three times they moved the sign that said so.",
    "One night the scoreboard showed the final score before kickoff. They won by exactly that, and have never let anybody repair it.",
    "Their first captain played a whole season with a borrowed helmet. It was returned, washed, forty years later, by the captain's granddaughter, who had come to try out.",
    "The river took their first two fields. They built the third one on top of the second and call it home advantage.",
    "They once finished a season with seven players. The other clubs lent them four, and they beat all four clubs.",
    "The bell of the old school rings when they score. The school has been gone for years. The bell was never found.",
    "Before the first kickoff somebody in {T} bet the bakery on them. It is still called the {N} Bakery, and it is still open.",
    "They were the visitors in the longest game there ever was. It ended when the other side went to work.",
    "Every pilot who signs here gets a jar of soil from the first field. Some have planted things in it. One has a tree.",
    "They trained in a train shed, and learned to stop when the wall came. You can still see it in how they tackle.",
    "Their oldest fan has missed one game. It was the one they won by fifty, and nobody in {T} has the heart to stop mentioning it.",
    "The stadium was meant to face the other way. The drawings were held upside down for a year before anybody asked.",
    "They stole their fight song from a soap commercial and were sued for it. They sang it in court. The case was dropped.",
    "When the league first heard of them, they had already printed the schedule with themselves on it.",
    "An old rule says that whoever drops the ball in {T} buys breakfast. The café has never had to advertise.",
    "The founders dug for a well and hit concrete. Under it was half a stadium. They built the other half and asked no more questions.",
    "They have a chair for the best player who ever turned them down. It is the most comfortable one in the building.",
    "On the first day there were more drums than players. The drums are still louder.",
];

/// From how it turns (degrees), how strong and how light it is.
fn ink(h: f32, s: f32, v: f32) -> Rgb {
    let h = h.rem_euclid(360.0) / 60.0;
    let f = |n: f32| { let k = (n + h) % 6.0; v - v * s * k.min(4.0 - k).clamp(0.0, 1.0) };
    [f(5.0), f(3.0), f(1.0)].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}
fn light(c: Rgb) -> f32 {
    (0.30 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32) / 255.0
}

const CREAM: Rgb = [0xff, 0xf6, 0xe2];
const WHITE: Rgb = [0xf6, 0xf7, 0xf9];
const COAL: Rgb = [0x1e, 0x20, 0x26];
const SILVER: Rgb = [0xb9, 0xbf, 0xca];
const BRASS: Rgb = [0xe2, 0xb6, 0x55];

/// The first colour of a club whose name is about that: which way it turns, how strong, how light.
fn first(kind: Kind, rng: &mut Rng) -> (f32, Rgb) {
    let (h, s, v) = match kind {
        Fire => (rng.range(-6.0, 26.0), rng.range(0.74, 0.90), rng.range(0.78, 0.94)),
        Gold => (rng.range(38.0, 52.0), rng.range(0.66, 0.84), rng.range(0.90, 0.98)),
        Leaf => (rng.range(92.0, 158.0), rng.range(0.52, 0.74), rng.range(0.44, 0.74)),
        Sea => (rng.range(172.0, 206.0), rng.range(0.56, 0.84), rng.range(0.52, 0.82)),
        Sky => (rng.range(200.0, 232.0), rng.range(0.44, 0.74), rng.range(0.68, 0.94)),
        Night => (rng.range(242.0, 288.0), rng.range(0.48, 0.70), rng.range(0.36, 0.70)),
        Rose => (rng.range(322.0, 354.0), rng.range(0.50, 0.74), rng.range(0.76, 0.96)),
        Earth => (rng.range(16.0, 36.0), rng.range(0.46, 0.66), rng.range(0.44, 0.70)),
        Steel => (rng.range(205.0, 225.0), rng.range(0.10, 0.22), rng.range(0.28, 0.56)),
        Ice => (rng.range(194.0, 214.0), rng.range(0.10, 0.24), rng.range(0.90, 0.97)),
        Venom => (rng.range(70.0, 98.0), rng.range(0.66, 0.84), rng.range(0.78, 0.92)),
        Any => (rng.range(0.0, 360.0), rng.range(0.55, 0.78), rng.range(0.56, 0.88)),
    };
    (h, ink(h, s, v))
}

/// A second colour that goes with it: across from it, beside it, or one of the metals and neutrals.
fn second(h: f32, base: Rgb, rng: &mut Rng) -> Rgb {
    let (s, v) = (rng.range(0.58, 0.82), rng.range(0.74, 0.95));
    let deep = |h: f32, rng: &mut Rng| ink(h, rng.range(0.55, 0.75), rng.range(0.24, 0.38));
    match rng.next_u64() % 9 {
        0 | 1 => ink(h + 180.0 + rng.range(-16.0, 16.0), s, v),
        2 => ink(h + if rng.f32() < 0.5 { 150.0 } else { 210.0 }, s, v),
        3 => ink(h + if rng.f32() < 0.5 { 42.0 } else { -42.0 }, s, if light(base) > 0.55 { 0.46 } else { 0.96 }),
        // (A deep shade of itself, or of what lies across.)
        4 => deep(h, rng),
        5 => deep(h + 180.0, rng),
        6 => BRASS,
        7 => if light(base) < 0.5 { SILVER } else { COAL },
        _ => if light(base) > 0.62 { ink(h, 0.80, 0.42) } else { CREAM },
    }
}

/// The parts of a uniform, by number ([`PARTS`]).
const HEAD: usize = 0;
const WAIST: usize = 2;
const SHOULDERS: usize = 3;
const UPPER: usize = 4;
const FORE: usize = 5;
const HANDS: usize = 6;
const THIGHS: usize = 7;
const KNEES: usize = 8;
const SHINS: usize = 9;
const FEET: usize = 10;

/// Without a pattern.
const PLAIN: u8 = PATTERNS.len() as u8 - 1;

/// A uniform out of these three: one idea, carried through from head to foot.
fn outfit(base: Rgb, second: Rgb, third: Rgb, dark: Rgb, rng: &mut Rng) -> (u8, Coats) {
    let mut c: Coats = [Coat::NONE; PARTS.len()];
    let pick = |rng: &mut Rng, list: &[u8]| list[(rng.next_u64() % list.len() as u64) as usize];
    let mut on = |parts: &[usize], hue: Rgb, pattern: Option<u8>| parts.iter().for_each(|k| c[*k] = Coat { base: Some(hue), second: (hue == second).then_some(base), pattern: pattern.or(Some(PLAIN)), ..Coat::NONE });
    match rng.next_u64() % 8 {
        // All over, one pattern.
        0 => return (pick(rng, &[0, 1, 3, 4, 8, 10, 11, 15, 25]), c),
        // The pattern above, plain legs in the light colour, socks in the second.
        1 => {
            on(&[WAIST, THIGHS, KNEES], third, None);
            on(&[SHINS, FEET], second, None);
            return (pick(rng, &[3, 4, 9, 10, 11, 12, 14, 23]), c);
        }
        // Head, sleeves and socks in the second colour; the rest plain.
        2 => on(&[HEAD, FORE, HANDS, SHINS], second, None),
        // Head and shoulders dark, the body plain, a stripe down the legs.
        3 => {
            on(&[HEAD, SHOULDERS], dark, None);
            on(&[HANDS, FEET], second, None);
            c[THIGHS] = Coat { pattern: Some(3), ..Coat::NONE };
            c[SHINS] = Coat { pattern: Some(8), ..Coat::NONE };
        }
        // Light below, plain above, with hooped sleeves and socks.
        4 => {
            on(&[WAIST, THIGHS], third, None);
            for k in [UPPER, SHINS] {
                c[k] = Coat { pattern: Some(8), ..Coat::NONE };
            }
            c[FORE] = Coat { base: Some(second), second: Some(base), pattern: Some(PLAIN), ..Coat::NONE };
        }
        // Two halves: the body one colour, arms and legs the other.
        5 => {
            on(&[UPPER, FORE, HANDS, SHINS, FEET], second, None);
            on(&[HEAD], base, None);
            return (pick(rng, &[15, 10, 4, 0, PLAIN]), c);
        }
        // Dark legs under a bright top.
        6 => {
            on(&[WAIST, THIGHS, KNEES, SHINS], dark, None);
            on(&[HANDS, FEET], second, None);
            return (pick(rng, &[11, 14, 4, 23, 10, 6, PLAIN]), c);
        }
        // A texture all over, and the second colour at the ends.
        _ => {
            on(&[HEAD, HANDS, FEET], second, None);
            return (pick(rng, &[2, 7, 13, 16, 17, 18, 19, 20, 21, 22, 24]), c);
        }
    }
    (PLAIN, c)
}

/// All a club wears in these colours.
fn paint(club: usize, kind: Kind, rng: &mut Rng) -> Paint {
    let mut best = None;
    for _ in 0..40 {
        let (h, base) = first(kind, rng);
        let second = second(h, base, rng);
        // The third is the calm one: light on dark clubs, deep on light ones, never either of the other two.
        let deep = ink(h, 0.55, 0.20);
        let third = [CREAM, WHITE, deep, SILVER].into_iter().filter(|c| unlike(*c, second) > 0.20).max_by(|a, b| {
            let of = |c: Rgb| unlike(c, base) + if light(c) > 0.8 { 0.12 } else { 0.0 };
            of(*a).total_cmp(&of(*b))
        }).unwrap_or(WHITE);
        let number = [WHITE, deep, third].into_iter().max_by(|a, b| unlike(*a, base).total_cmp(&unlike(*b, base))).unwrap_or(WHITE);
        let edge = if light(number) > 0.5 { deep } else if unlike(second, number) > 0.3 { second } else { WHITE };
        let (pattern, parts) = outfit(base, second, third, deep, rng);
        let p = Paint { base, second, third, number, edge, dark: deep, pattern, logo: club as u8, figures: (rng.next_u64() % 3 == 0 && unlike(number, base) > 0.60) as u8, parts, bones: None };
        // How well it goes: the two told apart at a glance, a number one can read.
        let good = unlike(base, second).min(0.45) + unlike(number, base).min(0.55) + 0.5 * unlike(third, base).min(0.4);
        if best.as_ref().is_none_or(|b: &(f32, Paint)| good > b.0) {
            best = Some((good, p));
        }
        if unlike(base, second) > 0.24 && unlike(number, base) > 0.42 && unlike(third, base) > 0.24 {
            break;
        }
    }
    best.map(|b| b.1).unwrap_or_else(|| Paint::filed(club, false))
}

/// Three letters of a town that nobody else has.
fn letters(town: &str, taken: &[String]) -> String {
    let up: Vec<char> = town.to_ascii_uppercase().chars().filter(|c| c.is_ascii_alphabetic() || *c == ' ').collect();
    let words: Vec<Vec<char>> = up.split(|c| *c == ' ').map(|w| w.to_vec()).collect();
    let all: Vec<char> = up.iter().copied().filter(|c| *c != ' ').collect();
    let hard: Vec<char> = all.iter().enumerate().filter(|(i, c)| *i == 0 || !"AEIOU".contains(**c)).map(|x| *x.1).collect();
    let mut list: Vec<String> = Vec::new();
    if words.len() > 1 {
        list.push([words[0][0], words[1][0], words[1][1]].iter().collect());
        list.push([words[0][0], words[0][1], words[1][0]].iter().collect());
    }
    list.push(all.iter().take(3).collect());
    list.push(hard.iter().take(3).collect());
    for i in 1..all.len() {
        for j in i + 1..all.len() {
            list.push([all[0], all[i], all[j]].iter().collect());
        }
    }
    // (Nothing somebody would be sorry to wear.)
    const NEVER: &str = "NIG FAG KKK ASS CUM TIT FUK FUC SEX DIK DIC COC COK KOK GAY JEW NAZ SUK SUC PIS HOE POO PEE VAG ANU KYS WTF STD DIE GOD FAT BRA CNT CUN SHT SHI HIV RAP RPE PUS SLT WOP GOK SPC SPI PAK KIK CHI DYK TRN HOR WHR SOB BUM BUT BUB PRN PNS PEN DMN HEL SAT";
    list.into_iter().find(|s| s.len() == 3 && !taken.contains(s) && !NEVER.contains(s.as_str())).unwrap_or_else(|| all.iter().take(3).collect())
}

/// So many clubs, no two of them alike.
pub fn deal(seed: u64, clubs: usize) -> Vec<Came> {
    let mut rng = Rng::stream(seed, "the clubs");
    let mut names: Vec<(Kind, &str)> = NAMES.iter().flat_map(|(k, l)| l.split(',').map(move |n| (*k, n))).filter(|n| n.1.len() <= crate::brand::LONG[1]).collect();
    let mut towns: Vec<&str> = TOWNS.split(',').filter(|t| t.len() <= crate::brand::LONG[0]).collect();
    let mut bios: Vec<&str> = BIOS.to_vec();
    let mut lores: Vec<&str> = LORES.to_vec();
    super::shuffle(&mut names, &mut rng);
    super::shuffle(&mut towns, &mut rng);
    super::shuffle(&mut bios, &mut rng);
    super::shuffle(&mut lores, &mut rng);
    let mut out: Vec<Came> = Vec::new();
    let mut crests: Vec<u16> = (0..crate::brand::SHAPES).collect();
    super::shuffle(&mut crests, &mut rng);
    let mut kinds: Vec<Kind> = Vec::new();
    for c in 0..clubs {
        // Not too many of one kind, so that the league has all colours.
        let most = clubs / 10 + 1;
        let k = names.iter().position(|n| kinds.iter().filter(|k| **k == n.0).count() < if n.0 == Any { 2 * most } else { most }).unwrap_or(0);
        let (kind, name) = names.remove(k);
        kinds.push(kind);
        // As unlike everybody who is there already as it gets in a few tries.
        let near = |p: &Paint| out.iter().map(|o| unlike(p.base, o.paint.base) + 0.45 * unlike(p.second, o.paint.second) + if p.pattern == o.paint.pattern { 0.0 } else { 0.04 }).fold(9.0f32, f32::min);
        let paint = (0..12).map(|_| paint(c, kind, &mut rng)).max_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or_else(|| Paint::filed(c, false));
        let town = towns[c % towns.len()];
        let taken: Vec<String> = out.iter().map(|o| o.short.clone()).collect();
        let says = |t: &str| t.replace("{N}", name).replace("{T}", town);
        out.push(Came {
            town: town.to_uppercase(), name: name.to_uppercase(), short: letters(town, &taken), paint, crest: crests[c % crests.len()],
            bio: says(bios[c % bios.len()]), lore: says(lores[c % lores.len()]),
            founded: { let d = FOUNDED[(rng.next_u64() % 24) as usize]; format!("{d}, {} years before season 1", 18 + rng.next_u64() % 74) },
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Thirty two clubs, none like another, each with colours that go together and letters that can be read.
    #[test]
    fn every_league_has_clubs_of_its_own() {
        let mut names = std::collections::HashSet::new();
        for seed in 0..40 {
            let all = deal(seed, 32);
            for (i, a) in all.iter().enumerate() {
                assert!(a.town.len() <= crate::brand::LONG[0] && a.name.len() <= crate::brand::LONG[1] && a.short.len() == 3, "{a:?}");
                assert!(unlike(a.paint.number, a.paint.base) > 0.34, "{} {:?}", a.name, a.paint);
                assert!(unlike(a.paint.second, a.paint.base) > 0.16, "{} {:?}", a.name, a.paint);
                assert!(all[..i].iter().all(|b| b.name != a.name && b.town != a.town && b.short != a.short && (b.paint.base, b.paint.second) != (a.paint.base, a.paint.second)));
                assert!(!a.bio.contains('{') && !a.lore.contains('{'));
                names.insert(a.name.clone());
            }
        }
        assert!(names.len() > 200, "{}", names.len());
        assert_eq!(deal(7, 32), deal(7, 32));
        assert_ne!(deal(7, 8), deal(8, 8));
    }
}
