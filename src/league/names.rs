//! What people, towns and schools are called. Nobody real: names are put together by chance from what is common in a
//! lot of places, and the schools and towns are made up.

use russet_core::components::Rng;

const WOMEN: [&str; 84] = ["Ada", "Aisha", "Alba", "Amara", "Anika", "Ari", "Astrid", "Bea", "Bianca", "Bo", "Carmen", "Cleo", "Dalia", "Dani", "Dee", "Delphine", "Della", "Edda", "Elif", "Esme", "Etta", "Farah", "Fern", "Frankie", "Freya", "Gemma", "Gia", "Greta", "Hana", "Hattie", "Hope", "Ida", "Ines", "Ingrid", "Iris", "Isla", "Jada", "Jo", "Joss", "June", "Kaia", "Keiko", "Kendra", "Kit", "Lana", "Leila", "Lena", "Lola", "Lou", "Luz", "Maeve", "Malia", "Mara", "Maxine", "Mika", "Mina", "Naomi", "Nell", "Nia", "Noor", "Odette", "Opal", "Paz", "Petra", "Pilar", "Priya", "Quinn", "Ramona", "Rhea", "Rita", "Rosa", "Roz", "Saoirse", "Selma", "Shay", "Sloane", "Tamsin", "Tess", "Uma", "Vera", "Wren", "Yara", "Zadie", "Zora"];
const MEN: [&str; 84] = ["Abel", "Amos", "Andre", "Anton", "Arlo", "Asa", "Ash", "Beau", "Bram", "Cal", "Cyrus", "Dante", "Darius", "Deke", "Desmond", "Dev", "Dov", "Eamon", "Eli", "Elton", "Emeka", "Enzo", "Ezra", "Felix", "Finn", "Flint", "Gage", "Gideon", "Gus", "Hal", "Hank", "Hugo", "Idris", "Ike", "Isaac", "Ivo", "Jace", "Jamal", "Jasper", "Jonah", "Jude", "Kai", "Kenji", "Khalil", "Knox", "Kofi", "Lars", "Leo", "Linus", "Luca", "Mack", "Malik", "Marlon", "Mateo", "Milo", "Moses", "Nate", "Nico", "Noel", "Oakley", "Omar", "Oren", "Oscar", "Otis", "Pax", "Quincy", "Rafe", "Remy", "Rhys", "Rio", "Roman", "Rufus", "Sal", "Santiago", "Silas", "Sol", "Tariq", "Theo", "Tobin", "Tyrell", "Uri", "Vance", "Wes", "Zeke"];
const LAST: [&str; 180] = ["Abara", "Acosta", "Adeyemi", "Aldana", "Ames", "Andrade", "Arroyo", "Ashby", "Ayers", "Baptiste", "Barlow", "Bass", "Beck", "Bellamy", "Benoit", "Bexley", "Bishop", "Blackwood", "Blaise", "Boone", "Bowden", "Brandt", "Briggs", "Brisco", "Buckner", "Burke", "Cade", "Calder", "Calloway", "Cardenas", "Carver", "Castillo", "Chandra", "Choi", "Cisse", "Clay", "Cobb", "Colt", "Conte", "Cordova", "Crane", "Crews", "Cross", "Dalton", "Danjuma", "Darby", "Dawes", "Delacroix", "Delgado", "Denton", "Diallo", "Dietrich", "Dillard", "Dixon", "Doyle", "Drake", "Duarte", "Dufort", "Eastman", "Ekwueme", "Ellery", "Espinoza", "Fairfax", "Farouk", "Fenn", "Finch", "Fontaine", "Foley", "Fraser", "Frost", "Gaines", "Galindo", "Garrick", "Gentry", "Gill", "Glover", "Grady", "Granger", "Graves", "Greer", "Guerra", "Haddad", "Hale", "Halloran", "Hardin", "Hargrove", "Hart", "Hayashi", "Heller", "Hendry", "Holloway", "Hooper", "Horne", "Hsu", "Huang", "Hyde", "Ibarra", "Ito", "Jansen", "Jarrett", "Joubert", "Kane", "Kapoor", "Katz", "Keita", "Kemp", "Kessler", "Kincaid", "Kirby", "Knight", "Koroma", "Kovacs", "Lacroix", "Lamont", "Langford", "Larkin", "Laurent", "Leung", "Lockhart", "Lofton", "Lowe", "Lujan", "Mabry", "Maddox", "Mancini", "Marlowe", "Mbeki", "McCall", "McCrae", "Mendez", "Mercer", "Mills", "Monk", "Montoya", "Moreau", "Mosley", "Nakano", "Nash", "Navarro", "Ndiaye", "Nolan", "Novak", "Obi", "Ochoa", "Okafor", "Oduya", "Orr", "Osei", "Pace", "Park", "Parrish", "Patel", "Penn", "Petrov", "Pike", "Pryor", "Quarles", "Ramires", "Rawls", "Reyes", "Rhodes", "Ridley", "Rourke", "Rowe", "Rusk", "Salazar", "Sato", "Sawyer", "Shaw", "Sorensen", "Stroud", "Sutter", "Tanaka", "Thorne", "Toure", "Tran", "Underhill", "Vance", "Vega", "Whitlock"];
const TOWNS: [&str; 40] = ["Alder Flats", "Ashgrove", "Bayou Vert", "Beacon Hill", "Black Rapids", "Blue Mesa", "Brackwater", "Canyon Wells", "Cedar Fork", "Cold Harbor", "Copper Bend", "Coral Point", "Dry Creek", "Dunmore", "East Palisade", "Elk Prairie", "Ferris", "Fort Lowe", "Glass Lake", "Granite Pass", "Gull Island", "Hollow Pine", "Iron Ridge", "Juniper", "Kettle Falls", "Larkspur", "Lone Oak", "Marrow Bay", "Millbrook", "North Haven", "Orchard Park", "Pepper Hill", "Quarry Town", "Red Clay", "Saltmarsh", "Sawtooth", "Silver Run", "Stillwater Gap", "Tidewater", "Wichita Bluff"];
const SCHOOLS: [&str; 28] = ["Alder State", "Bayou Tech", "Beacon University", "Blue Mesa State", "Brackwater College", "Canyon A&T", "Cedar Valley", "Coastal Tech", "Copper State", "Dunmore College", "Eastern Prairie", "Fort Lowe Poly", "Glass Lake", "Granite State Tech", "Great Basin", "Gulf Southern", "Highland Union", "Iron Ridge", "Lakeshore", "Lone Oak A&M", "Marrow Bay", "Midland State", "North Haven", "Pacific Union", "Red Clay State", "Saltmarsh Tech", "Tidewater", "Western Mesa"];

pub fn one<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    list[(rng.next_u64() % list.len() as u64) as usize]
}

/// A first and a last name.
pub fn person(rng: &mut Rng, woman: bool) -> (String, String) {
    (one(rng, if woman { &WOMEN } else { &MEN }).into(), one(rng, &LAST).into())
}

pub fn town(rng: &mut Rng) -> String {
    one(rng, &TOWNS).into()
}

pub fn school(rng: &mut Rng) -> String {
    one(rng, &SCHOOLS).into()
}
