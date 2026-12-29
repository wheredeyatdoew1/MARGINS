//! What people, towns and schools are called. Nobody real: names are put together by chance from what is common in a
//! lot of places, and the schools and towns are made up.

use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

const WOMEN: [&str; 297] = [
    "Abena", "Ada", "Adaeze", "Adele", "Agnes", "Aiko", "Aileen", "Aisha", "Akira", "Alba", "Alma", "Althea", "Amara",
    "Amaya", "Amelie", "Amina", "Anais", "Anika", "Anoushka", "Antonia", "Anwen", "April", "Ari", "Ariadne", "Asha",
    "Asia", "Aspen", "Astrid", "Atieno", "Aurelia", "Autumn", "Ayaan", "Ayana", "Azalea", "Bea", "Beatrix", "Beatriz",
    "Belen", "Bettina", "Bianca", "Birdie", "Blessing", "Bo", "Bronwyn", "Brooke", "Calla", "Camila", "Candace",
    "Carmen", "Carys", "Cassia", "Catalina", "Cecily", "Celeste", "Chiara", "Chioma", "Claudette", "Cleo", "Clover",
    "Constance", "Coral", "Cordelia", "Corinne", "Dagny", "Dalia", "Dani", "Daphne", "Dee", "Deirdre", "Della",
    "Delphine", "Denise", "Destiny", "Dina", "Dinah", "Dolores", "Dominique", "Dorothea", "Dunya", "Ebony", "Edda",
    "Elena", "Eleni", "Elif", "Elodie", "Elsie", "Ember", "Emilia", "Enid", "Erika", "Esme", "Esperanza", "Etta",
    "Eunice", "Eva", "Evangeline", "Farah", "Fatima", "Faye", "Fern", "Fiona", "Flora", "Frances", "Frankie", "Freya",
    "Gemma", "Genevieve", "Georgia", "Gia", "Ginger", "Giselle", "Gloria", "Grace", "Greta", "Gwen", "Halima", "Hana",
    "Hannah", "Harriet", "Hattie", "Hazel", "Heidi", "Helena", "Hester", "Hilda", "Holly", "Honor", "Hope", "Ida",
    "Ilaria", "Imogen", "Ines", "Ingrid", "Iona", "Irene", "Iris", "Isla", "Ivy", "Jada", "Jamila", "Janelle",
    "Jasmine", "Jo", "Joan", "Joelle", "Johanna", "Josephine", "Joss", "Judith", "June", "Kaia", "Kamala", "Katya",
    "Keiko", "Keisha", "Kendra", "Kerstin", "Khadija", "Kiara", "Kimi", "Kit", "Lakshmi", "Lana", "Lara", "Latoya",
    "Laurel", "Leila", "Leilani", "Lena", "Leona", "Leticia", "Lidia", "Lila", "Linnea", "Liv", "Lola", "Lorena",
    "Lottie", "Lou", "Lucia", "Lupe", "Luz", "Lydia", "Mabel", "Maeve", "Magda", "Malia", "Manon", "Mara", "Marcela",
    "Margot", "Marisol", "Marlene", "Matilda", "Maxine", "Mei", "Mercy", "Mika", "Mila", "Mina", "Minerva", "Miriam",
    "Moira", "Monique", "Nadine", "Naledi", "Naomi", "Nasreen", "Nell", "Neve", "Nia", "Nicolette", "Noemi", "Nola",
    "Noor", "Octavia", "Odette", "Olive", "Oona", "Opal", "Paloma", "Paz", "Pearl", "Penelope", "Petra", "Phoebe",
    "Pilar", "Portia", "Priya", "Quinn", "Rafaela", "Ramona", "Raven", "Rhea", "Rhiannon", "Rita", "Rochelle", "Romy",
    "Rosa", "Rosalind", "Roxanne", "Roz", "Ruby", "Ruth", "Sabine", "Sade", "Salma", "Saoirse", "Saskia", "Selena",
    "Selma", "Serena", "Shanice", "Shay", "Shirin", "Sienna", "Signe", "Simone", "Sloane", "Soledad", "Soraya",
    "Stella", "Sunniva", "Svetlana", "Sylvie", "Tabitha", "Talia", "Tamsin", "Tasha", "Tess", "Thandiwe", "Thelma",
    "Tilda", "Tova", "Trinity", "Uma", "Ursula", "Valentina", "Vera", "Vesna", "Vivian", "Wanda", "Willow", "Winifred",
    "Winona", "Wren", "Xiomara", "Yael", "Yara", "Yasmin", "Yuki", "Yvette", "Zadie", "Zahra", "Zelda", "Zora", "Zuri",
];
const MEN: [&str; 366] = [
    "Aaron", "Abdul", "Abel", "Abram", "Ade", "Adrian", "Ahmed", "Aidan", "Akeem", "Alasdair", "Alejandro", "Alonzo",
    "Amari", "Ambrose", "Amir", "Amos", "Anders", "Andre", "Angus", "Ansel", "Antoine", "Anton", "Archie", "Aris",
    "Arlo", "Armando", "Arturo", "Asa", "Ash", "August", "Axel", "Bakari", "Barnaby", "Bartholomew", "Basil", "Bastian",
    "Beau", "Benedict", "Benji", "Bilal", "Bjorn", "Blaine", "Boris", "Boyd", "Bram", "Brant", "Brennan", "Bruno",
    "Byron", "Cal", "Caleb", "Callum", "Calvin", "Cannon", "Carlos", "Caspian", "Cassius", "Cedric", "Chance", "Chidi",
    "Clarence", "Clark", "Claude", "Clay", "Clement", "Colby", "Conrad", "Cormac", "Cosmo", "Craig", "Cruz", "Curtis",
    "Cyrus", "Dallas", "Damian", "Damon", "Dante", "Darius", "Dashiell", "Davion", "Dawit", "Deandre", "Declan", "Deke",
    "Demetrius", "Denzel", "Desmond", "Dev", "Dexter", "Diego", "Dimitri", "Dominic", "Donovan", "Dorian", "Dov",
    "Drake", "Duncan", "Dwayne", "Eamon", "Earl", "Edgar", "Edmund", "Eduardo", "Einar", "Eli", "Elias", "Elijah",
    "Ellis", "Elton", "Emeka", "Emil", "Emmett", "Enoch", "Enzo", "Ephraim", "Erik", "Ernesto", "Esteban", "Evander",
    "Everett", "Ezra", "Fabian", "Faisal", "Farid", "Felix", "Fergus", "Fernando", "Finn", "Finnian", "Fletcher",
    "Flint", "Forrest", "Francisco", "Franklin", "Frederick", "Gabriel", "Gage", "Gareth", "Garrett", "Gavin", "Gerald",
    "Gideon", "Giovanni", "Glenn", "Graham", "Grant", "Griffin", "Gunnar", "Gus", "Gustavo", "Hakeem", "Hal", "Hamish",
    "Hank", "Harlan", "Harold", "Harvey", "Hassan", "Hector", "Henrik", "Horace", "Howard", "Hudson", "Hugo", "Ian",
    "Ibrahim", "Idris", "Ignacio", "Igor", "Ike", "Isaac", "Isaiah", "Ivan", "Ivo", "Jabari", "Jace", "Jackson",
    "Jamal", "Jaroslav", "Jarrett", "Jasper", "Javier", "Jaylen", "Jedidiah", "Jerome", "Jesse", "Joaquin", "Joel",
    "Jonah", "Jordan", "Josiah", "Juan", "Jude", "Julian", "Julius", "Kai", "Kaleb", "Kareem", "Kasper", "Keanu",
    "Keegan", "Kellan", "Kendrick", "Kenji", "Khalil", "Killian", "Kingsley", "Kiran", "Knox", "Kofi", "Kwesi",
    "Lachlan", "Lamar", "Lars", "Laurent", "Lawrence", "Leander", "Lennox", "Leo", "Leopold", "Leroy", "Levi",
    "Lincoln", "Linus", "Lionel", "Lloyd", "Lorenzo", "Luca", "Lucian", "Luther", "Mack", "Magnus", "Malachi",
    "Malcolm", "Malik", "Manuel", "Marcel", "Marcus", "Marlon", "Martin", "Mateo", "Matthias", "Maurice", "Maximo",
    "Mekhi", "Micah", "Miguel", "Miles", "Milo", "Mohamed", "Montgomery", "Moses", "Murray", "Nate", "Naveen", "Neil",
    "Nestor", "Nico", "Nigel", "Nikolai", "Noah", "Noel", "Nolan", "Oakley", "Obadiah", "Olaf", "Omar", "Omari", "Oren",
    "Orlando", "Oscar", "Osman", "Otis", "Owen", "Pablo", "Patrick", "Pavel", "Pax", "Percy", "Phineas", "Pierre",
    "Preston", "Quentin", "Quincy", "Rafael", "Rafe", "Raheem", "Raj", "Ramon", "Rasheed", "Raymond", "Reginald",
    "Remy", "Reuben", "Rhys", "Ricardo", "Rio", "Rodrigo", "Rohan", "Roland", "Roman", "Rowan", "Royce", "Ruben",
    "Rufus", "Russell", "Sal", "Samson", "Santiago", "Saul", "Seamus", "Sebastian", "Sergei", "Seth", "Shane", "Silas",
    "Simeon", "Sol", "Solomon", "Stefan", "Stellan", "Sterling", "Sven", "Sylvester", "Takeshi", "Tariq", "Tavares",
    "Terrence", "Thaddeus", "Thatcher", "Theo", "Tobias", "Tobin", "Tomas", "Torsten", "Trevor", "Tristan", "Tyrell",
    "Tyson", "Ulrich", "Uri", "Uriah", "Vance", "Vernon", "Vikram", "Viktor", "Vincent", "Virgil", "Vladimir", "Walker",
    "Walter", "Warren", "Wendell", "Wes", "Wesley", "Weston", "Winston", "Wyatt", "Xander", "Xavier", "Yannick",
    "Yousef", "Yusuf", "Zachary", "Zeke", "Zion",
];
const LAST: [&str; 683] = [
    "Abara", "Abbott", "Abernathy", "Achebe", "Acosta", "Adair", "Adeyemi", "Adkins", "Afolabi", "Agnew", "Aguilar",
    "Ahmadi", "Aiken", "Akande", "Alarcon", "Albright", "Alcott", "Aldana", "Aldridge", "Alvarado", "Amadi", "Amador",
    "Ames", "Anderssen", "Andrade", "Ansah", "Appiah", "Aquino", "Arce", "Archer", "Armand", "Arroyo", "Asante",
    "Ashby", "Atwood", "Avery", "Ayala", "Ayers", "Babatunde", "Bachman", "Baird", "Bakshi", "Baldwin", "Ballard",
    "Banerjee", "Baptiste", "Barclay", "Barlow", "Barrera", "Barrientos", "Barron", "Bass", "Bassett", "Bauer",
    "Beaumont", "Becerra", "Beck", "Beckett", "Bellamy", "Belmont", "Benitez", "Benoit", "Bergstrom", "Bernal", "Berry",
    "Bertrand", "Bexley", "Bhatt", "Birch", "Bishop", "Blackwood", "Blaise", "Blanchard", "Blythe", "Bodine", "Bonner",
    "Booker", "Boone", "Boswell", "Bouchard", "Bowden", "Bowman", "Boyle", "Braddock", "Bradshaw", "Brandt", "Brennan",
    "Bridges", "Briggs", "Brisco", "Bristow", "Brooks", "Broussard", "Brubaker", "Bryant", "Buchanan", "Buckley",
    "Buckner", "Burgess", "Burke", "Burnett", "Byrd", "Caballero", "Cabrera", "Cade", "Calder", "Callahan", "Calloway",
    "Camara", "Cannon", "Cantrell", "Cardenas", "Carmichael", "Carrillo", "Cartwright", "Carver", "Castellano",
    "Castillo", "Cavanaugh", "Chakraborty", "Chambers", "Chandler", "Chandra", "Chaudhry", "Chavez", "Chen", "Choi",
    "Christensen", "Chukwu", "Cisneros", "Cisse", "Clay", "Clayborne", "Cobb", "Coffey", "Colby", "Coleman", "Collier",
    "Colt", "Conley", "Connolly", "Conte", "Contreras", "Conway", "Cooley", "Cordero", "Cordova", "Cormier", "Cortez",
    "Costello", "Coulter", "Covington", "Crane", "Crawford", "Crews", "Cross", "Crowder", "Crowe", "Cruz", "Cunningham",
    "Dalton", "Danjuma", "Danso", "Darby", "Daugherty", "Davenport", "Dawes", "Dawson", "Decker", "Delacroix",
    "Delaney", "Delgado", "Demir", "Dempsey", "Denton", "Desai", "Diallo", "Diaz", "Dietrich", "Dillard", "Dixon",
    "Dobbs", "Dominguez", "Donnelly", "Doucet", "Dougherty", "Doyle", "Drake", "Drummond", "Duarte", "Dubois", "Dudley",
    "Dufort", "Dunbar", "Duncan", "Durant", "Durham", "Eason", "Eastman", "Eaton", "Eberhardt", "Edmonds", "Ekwueme",
    "Eldridge", "Ellery", "Elliott", "Emerson", "Engel", "Eriksen", "Escobar", "Espinoza", "Estrada", "Fairchild",
    "Fairfax", "Falk", "Farouk", "Farrell", "Faulkner", "Feldman", "Fenn", "Ferguson", "Fernandez", "Fields",
    "Figueroa", "Finch", "Fischer", "Fitzgerald", "Fleming", "Flores", "Fofana", "Foley", "Fontaine", "Forsythe",
    "Foster", "Fournier", "Franco", "Fraser", "Frost", "Fuentes", "Fujimoto", "Fuller", "Gaines", "Galindo",
    "Gallagher", "Gallardo", "Galloway", "Garcia", "Garrick", "Garrison", "Gauthier", "Gebre", "Gentry", "Gibbs",
    "Gill", "Gillespie", "Glover", "Goddard", "Gonzalez", "Goodwin", "Gordon", "Gould", "Grady", "Granger", "Graves",
    "Greer", "Griffith", "Grimes", "Guerra", "Guerrero", "Guidry", "Gupta", "Gutierrez", "Haddad", "Haines", "Hale",
    "Halloran", "Hamilton", "Hammond", "Hanley", "Hanna", "Hansen", "Hardin", "Hardy", "Hargrove", "Harmon",
    "Harrington", "Hart", "Hartley", "Hassan", "Hawkins", "Hayashi", "Hayward", "Heath", "Hebert", "Heller",
    "Henderson", "Hendrix", "Hendry", "Herrera", "Hidalgo", "Higgins", "Hinton", "Hobbs", "Hoffman", "Holbrook",
    "Holloway", "Hooper", "Horne", "Horvat", "Houston", "Howell", "Hsu", "Huang", "Hubbard", "Huff", "Humphrey",
    "Hussein", "Hutchins", "Hyde", "Ibarra", "Idowu", "Ingram", "Irwin", "Islam", "Ito", "Ivanov", "Jacobsen", "Jain",
    "Jansen", "Jaramillo", "Jarrett", "Jefferson", "Jensen", "Jimenez", "Joshi", "Joubert", "Juarez", "Kaminski",
    "Kane", "Kapoor", "Katz", "Kaufman", "Keating", "Keita", "Kelleher", "Kelley", "Kemp", "Kendall", "Kennard", "Kerr",
    "Kessler", "Khan", "Kim", "Kincaid", "Kingston", "Kirby", "Kirkland", "Klein", "Knight", "Kobayashi", "Koch",
    "Koroma", "Kovac", "Kovacs", "Kowalski", "Kramer", "Kruger", "Kumar", "Kurtz", "Lachance", "Lacroix", "Lambert",
    "Lamont", "Lancaster", "Landry", "Lang", "Langford", "Larkin", "Larsen", "Latham", "Laurent", "Lawson", "Leblanc",
    "Ledford", "Lennon", "Leung", "Levine", "Lindgren", "Lindholm", "Livingston", "Lockhart", "Lofton", "Lombardi",
    "Lopez", "Lowe", "Lozano", "Lucero", "Lujan", "Lund", "Lynch", "Mabry", "Mackenzie", "Maddox", "Magana", "Mahoney",
    "Maldonado", "Malhotra", "Malone", "Mancini", "Marchetti", "Marino", "Marlowe", "Marquez", "Marsh", "Martinez",
    "Mathis", "Matsuda", "Maxwell", "Mayfield", "Mbeki", "McAllister", "McBride", "McCabe", "McCall", "McClain",
    "McCoy", "McCrae", "McDaniel", "McGrath", "McKay", "McKinney", "Meadows", "Medina", "Mehta", "Mejia", "Melendez",
    "Mendez", "Mendoza", "Mensah", "Mercado", "Mercer", "Merritt", "Meyer", "Middleton", "Milligan", "Mills", "Miranda",
    "Mitchell", "Mizrahi", "Monk", "Monroe", "Montoya", "Morales", "Moreau", "Moreno", "Morrow", "Mosley", "Moss",
    "Moyo", "Mueller", "Mullins", "Murphy", "Nakamura", "Nakano", "Nash", "Navarro", "Ndiaye", "Ndlovu", "Nelson",
    "Newell", "Nguyen", "Nichols", "Nielsen", "Nixon", "Nkosi", "Noble", "Nolan", "Novak", "Nunez", "Obi", "Ochoa",
    "Oconnor", "Odell", "Odom", "Oduya", "Ogden", "Okafor", "Okeke", "Okoye", "Oliveira", "Olsen", "Onyango", "Orr",
    "Ortega", "Osborne", "Osei", "Osman", "Owens", "Ozturk", "Pace", "Pacheco", "Paige", "Palacios", "Papadakis",
    "Pappas", "Park", "Parrish", "Patel", "Patterson", "Pearce", "Pedersen", "Penn", "Peralta", "Perkins", "Petersen",
    "Petrov", "Phan", "Phelps", "Pike", "Pineda", "Pittman", "Ponce", "Porter", "Potts", "Prescott", "Prince",
    "Pritchard", "Pruitt", "Pryor", "Quarles", "Quintana", "Quintero", "Raines", "Ramires", "Ramsey", "Randall", "Rao",
    "Rasmussen", "Rawls", "Reddy", "Reese", "Reyes", "Reynolds", "Rhodes", "Richter", "Ridley", "Riggs", "Rivera",
    "Robles", "Rocha", "Rodriguez", "Rojas", "Romero", "Rosales", "Rosen", "Rossi", "Rourke", "Rousseau", "Rowe",
    "Rowland", "Ruiz", "Rusk", "Rutledge", "Saito", "Salazar", "Salinas", "Samuels", "Sanchez", "Sandoval", "Santana",
    "Santiago", "Sato", "Savage", "Sawyer", "Schaefer", "Schmidt", "Schneider", "Schultz", "Schwartz", "Sellers",
    "Serrano", "Sesay", "Sewell", "Sharma", "Shaw", "Shelton", "Sheridan", "Shields", "Simmons", "Singh", "Sinha",
    "Skinner", "Slater", "Snyder", "Solis", "Solomon", "Sorensen", "Soto", "Spears", "Spencer", "Stafford", "Stanton",
    "Stephens", "Stokes", "Stroud", "Suarez", "Sullivan", "Summers", "Sutherland", "Sutter", "Suzuki", "Swanson",
    "Sweeney", "Takahashi", "Talbot", "Tanaka", "Tanner", "Tate", "Tavares", "Thibodeaux", "Thorne", "Thornton",
    "Torres", "Toure", "Townsend", "Tran", "Traore", "Trevino", "Trujillo", "Tucker", "Turner", "Underhill",
    "Underwood", "Uribe", "Valdez", "Valencia", "Valentine", "Vance", "Vargas", "Vasquez", "Vaughn", "Vega", "Velasco",
    "Velazquez", "Venable", "Vickers", "Vila", "Villanueva", "Vogel", "Wagner", "Walden", "Walker", "Wallace", "Walton",
    "Wang", "Warner", "Watanabe", "Watkins", "Weaver", "Webster", "Weiss", "Weller", "Westbrook", "Wheeler", "Whitaker",
    "Whitfield", "Whitlock", "Wilder", "Wilkes", "Wilkins", "Wong", "Woodard", "Woodruff", "Wright", "Yamamoto",
    "Yates", "Yildiz", "Yoon", "Zamora", "Zapata", "Zavala", "Ziegler", "Zimmerman",
];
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

/// What somebody is called besides a first and a last name, and what else there is to say about them. All of it can be
/// changed, and any of it left empty.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    pub prefix: String,
    /// The other half of a first name: Anna-Marie.
    pub second: String,
    pub middle: String,
    pub suffix: String,
    /// Month and day.
    pub born: [u8; 2],
    /// "She/her"; empty: they.
    pub says: String,
    /// What somebody has written about them; empty: what there is to say anyway.
    pub bio: String,
    /// Which hand is the better one, once it has been settled (else it follows from where they are from).
    pub left: Option<bool>,
}

pub const MONTHS: [&str; 12] = ["JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER"];
const LONG: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Middle names and the like for somebody new. (With dice of its own: nobody else comes out differently for it.)
pub fn own(seed: u64, first: &str, woman: bool) -> Own {
    let mut rng = Rng::stream(first.bytes().fold(seed, |h, b| h.wrapping_mul(131) + b as u64), "names");
    let list: &[&str] = if woman { &WOMEN } else { &MEN };
    let mut other = || loop {
        let n = one(&mut rng, list);
        if n != first {
            return n.to_string();
        }
    };
    let (middle, second) = (other(), other());
    let (a, b, c) = (rng.f32(), rng.f32(), rng.f32());
    Own {
        middle: if a < 0.72 { middle } else { String::new() },
        // (Only short ones are put together.)
        second: if b < 0.06 && first.len() + second.len() < 12 { second } else { String::new() },
        suffix: if woman || c > 0.09 { "" } else if c < 0.05 { "Jr." } else if c < 0.075 { "III" } else { "II" }.into(),
        born: birthday(rng.next_u64()),
        ..Default::default()
    }
}

/// Some day of the year.
pub fn birthday(n: u64) -> [u8; 2] {
    let m = (n % 12) as usize;
    [m as u8 + 1, (n / 12 % (LONG[m] as u64 - (m == 1) as u64)) as u8 + 1]
}
/// "MARCH 14".
pub fn day(d: [u8; 2]) -> String {
    format!("{} {}", MONTHS[(d[0].max(1) as usize - 1) % 12], d[1])
}
/// What somebody has written: "March 14", "14 mar", "3/14", "3 14".
pub fn read_day(t: &str) -> Option<[u8; 2]> {
    let t = t.to_ascii_uppercase();
    let words: Vec<&str> = t.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // (The "TH" of "14TH" says nothing.)
    let number = |w: &str| w.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse::<u8>().ok();
    let month = words.iter().position(|w| w.len() >= 3 && MONTHS.iter().any(|m| m.starts_with(w)));
    let (m, d) = match month {
        Some(k) => (MONTHS.iter().position(|m| m.starts_with(words[k]))? as u8 + 1, words.iter().enumerate().filter(|x| x.0 != k).find_map(|x| number(x.1))?),
        None => (number(words.first()?)?, number(words.get(1)?)?),
    };
    ((1..=12).contains(&m) && (1..=LONG[m as usize - 1]).contains(&d)).then_some([m, d])
}

/// A name as somebody has typed it: with capitals if they gave it none.
pub fn cased(t: &str) -> String {
    let t = t.trim();
    if t.bytes().any(|b| b.is_ascii_uppercase()) {
        return t.into();
    }
    let mut up = true;
    t.chars().map(|c| { let x = if up { c.to_ascii_uppercase() } else { c }; up = !c.is_ascii_alphanumeric() && c != '\''; x }).collect()
}

/// They, them, their, and whether what follows is said of one ("she plays") or as of many ("they play").
pub fn pronouns(says: &str) -> ([String; 3], bool) {
    let low = says.to_ascii_lowercase();
    let mut w = low.split('/').map(str::trim).filter(|w| !w.is_empty());
    let (a, b, c) = (w.next(), w.next(), w.next());
    let known = |s: &str| match s {
        "she" => Some(("her", "her")),
        "he" => Some(("him", "his")),
        "they" => Some(("them", "their")),
        "it" => Some(("it", "its")),
        _ => None,
    };
    let Some(a) = a else { return (["they", "them", "their"].map(String::from), true) };
    let k = known(a);
    let them = b.filter(|_| k.is_none()).or(k.map(|k| k.0)).unwrap_or(a);
    let their = c.or(k.map(|k| k.1)).map_or(format!("{them}s"), String::from);
    ([a.into(), them.into(), their], a == "they")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_birthday_is_read_however_it_is_written() {
        for t in ["March 14", "14 mar", "3/14", "3 14", "MARCH 14TH", "14th of march"] {
            assert_eq!(read_day(t), Some([3, 14]), "{t}");
        }
        for t in ["", "March", "13/40", "2/30", "soon", "April 31"] {
            assert_eq!(read_day(t), None, "{t}");
        }
        assert!((0..5000).all(|n| read_day(&day(birthday(n * 7919))) == Some(birthday(n * 7919))));
    }

    #[test]
    fn names_are_plain_and_nobody_is_there_twice() {
        for list in [&WOMEN[..], &MEN, &LAST] {
            let mut all = list.to_vec();
            all.dedup();
            assert_eq!(all.len(), list.len());
            assert!(list.iter().all(|n| n.is_ascii() && (2..=13).contains(&n.len())));
        }
        assert_eq!((cased("mary-ann o'neil"), cased("DeShawn")), ("Mary-Ann O'neil".into(), "DeShawn".into()));
        assert_eq!(pronouns("She/her"), (["she".into(), "her".into(), "her".into()], false));
        assert_eq!(pronouns("").0[2], "their");
        assert_eq!(pronouns("ze/zir").0, ["ze", "zir", "zirs"].map(String::from));
    }
}
