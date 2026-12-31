//! What people, towns and schools are called. Nobody real: names are put together by chance from what is common in a
//! lot of places, and the schools and towns are made up.

use russet_core::components::Rng;
use serde::{Deserialize, Serialize};

const WOMEN: [&str; 448] = [
    "Abena", "Ada", "Adaeze", "Adele", "Adira", "Agatha", "Agnes", "Aiko", "Aileen", "Ailsa", "Aisha", "Akira", "Alana",
    "Alba", "Alina", "Alma", "Alondra", "Althea", "Amani", "Amara", "Amaya", "Amber", "Amelie", "Amina", "Anais",
    "Anika", "Anneliese", "Annika", "Anoushka", "Antonia", "Anwen", "Anya", "April", "Ari", "Aria", "Ariadne",
    "Ariella", "Asha", "Asia", "Aspen", "Astrid", "Atieno", "Aurelia", "Aurora", "Autumn", "Ayaan", "Ayana", "Ayesha",
    "Azalea", "Bea", "Beatrix", "Beatriz", "Belen", "Belinda", "Bernadette", "Bessie", "Bettina", "Bianca", "Birdie",
    "Blair", "Blessing", "Bo", "Bonnie", "Brianna", "Bridget", "Brielle", "Bronwyn", "Brooke", "Calla", "Camila",
    "Camille", "Candace", "Carmen", "Caroline", "Carys", "Cassandra", "Cassia", "Catalina", "Cecily", "Celeste",
    "Charlotte", "Cherry", "Chiara", "Chioma", "Chloe", "Cindy", "Clara", "Claudette", "Clementine", "Cleo", "Clover",
    "Colette", "Constance", "Cora", "Coral", "Cordelia", "Corinne", "Dagny", "Daisy", "Dalia", "Dani", "Danica",
    "Daphne", "Darlene", "Dee", "Deirdre", "Delia", "Delilah", "Della", "Delphine", "Denise", "Desiree", "Destiny",
    "Dina", "Dinah", "Dixie", "Dolores", "Dominique", "Dorothea", "Dulce", "Dunya", "Ebony", "Edda", "Eden", "Edith",
    "Eileen", "Elaine", "Elena", "Eleni", "Elif", "Eliza", "Elodie", "Eloise", "Elsie", "Elspeth", "Ember", "Emilia",
    "Emmeline", "Enid", "Erika", "Esme", "Esperanza", "Esther", "Etta", "Eugenia", "Eunice", "Eva", "Evangeline",
    "Fabiola", "Farah", "Fatima", "Faye", "Felicity", "Fern", "Fiona", "Flora", "Frances", "Francesca", "Frankie",
    "Freya", "Frida", "Gabriela", "Galina", "Gemma", "Genevieve", "Georgia", "Gertrude", "Gia", "Gillian", "Ginger",
    "Giselle", "Gloria", "Grace", "Greta", "Guadalupe", "Gwen", "Haley", "Halima", "Hana", "Hannah", "Harlow",
    "Harriet", "Hattie", "Hazel", "Heather", "Heidi", "Helena", "Henrietta", "Hester", "Hilda", "Holly", "Honey",
    "Honor", "Hope", "Ida", "Ilaria", "Ilse", "Imogen", "Indira", "Ines", "Ingeborg", "Ingrid", "Iona", "Irene", "Iris",
    "Isabela", "Isla", "Ivy", "Jacinta", "Jacqueline", "Jada", "Jade", "Jamila", "Janelle", "Janet", "Jasmine",
    "Jeanette", "Jo", "Joan", "Joelle", "Johanna", "Jolene", "Josephine", "Joss", "Judith", "June", "Juniper", "Kaia",
    "Kalani", "Kamala", "Karina", "Katarina", "Katya", "Keiko", "Keisha", "Kendra", "Kerstin", "Khadija", "Kiara",
    "Kimi", "Kimora", "Kit", "Lakshmi", "Lana", "Lara", "Latoya", "Laurel", "Lavinia", "Leandra", "Leila", "Leilani",
    "Lena", "Lenora", "Leona", "Leticia", "Lidia", "Lila", "Lilith", "Linnea", "Liv", "Lola", "Lorelei", "Lorena",
    "Lottie", "Lou", "Louisa", "Lucia", "Luciana", "Lulu", "Lupe", "Luz", "Lydia", "Mabel", "Mackenzie", "Madeleine",
    "Maeve", "Magda", "Mahalia", "Makeda", "Malaika", "Malia", "Manon", "Mara", "Marcela", "Margot", "Marguerite",
    "Mariam", "Marigold", "Marisol", "Marlene", "Marta", "Matilda", "Maura", "Maxine", "Mei", "Melody", "Mercy",
    "Meredith", "Mika", "Mila", "Mildred", "Millie", "Mina", "Minerva", "Mireille", "Miriam", "Moira", "Molly",
    "Monique", "Nadine", "Nala", "Naledi", "Naomi", "Nasreen", "Natasha", "Nayeli", "Nell", "Neve", "Nia", "Nicolette",
    "Nikita", "Nina", "Noemi", "Nola", "Noor", "Nova", "Octavia", "Odette", "Oksana", "Olive", "Oona", "Opal", "Orla",
    "Paloma", "Pamela", "Patience", "Paz", "Pearl", "Peggy", "Penelope", "Petra", "Philippa", "Phoebe", "Pilar",
    "Polina", "Poppy", "Portia", "Priya", "Queenie", "Quinn", "Rachel", "Rafaela", "Ramona", "Raven", "Reina", "Rhea",
    "Rhiannon", "Rita", "Rochelle", "Romy", "Rosa", "Rosalie", "Rosalind", "Rosemary", "Rowena", "Roxanne", "Roz",
    "Ruby", "Ruth", "Sabine", "Sade", "Sakura", "Salma", "Samara", "Saoirse", "Sapphire", "Sasha", "Saskia", "Selena",
    "Selma", "Serena", "Shanelle", "Shanice", "Shauna", "Shay", "Shirin", "Sienna", "Signe", "Simone", "Siobhan",
    "Sloane", "Sofia", "Soledad", "Solveig", "Soraya", "Stella", "Sunniva", "Sunny", "Susannah", "Svetlana", "Sylvie",
    "Tabitha", "Talia", "Tallulah", "Tamika", "Tamsin", "Tasha", "Tatiana", "Tess", "Thandiwe", "Thea", "Thelma",
    "Tiana", "Tierney", "Tilda", "Tova", "Trinity", "Tuesday", "Uma", "Ursula", "Valentina", "Valeria", "Venus", "Vera",
    "Verity", "Vesna", "Violet", "Vivian", "Wanda", "Wilhelmina", "Willow", "Winifred", "Winona", "Wren", "Xiomara",
    "Yael", "Yara", "Yasmin", "Yolanda", "Yuki", "Yvette", "Zadie", "Zahra", "Zaina", "Zelda", "Zora", "Zoya", "Zuri",
];
const MEN: [&str; 538] = [
    "Aaron", "Abdul", "Abel", "Abraham", "Abram", "Ade", "Adebayo", "Adrian", "Ahmed", "Aidan", "Akeem", "Alaric",
    "Alasdair", "Albert", "Alden", "Alejandro", "Alfonso", "Alistair", "Alonzo", "Amadou", "Amari", "Ambrose", "Amir",
    "Amos", "Anatole", "Anders", "Andre", "Angus", "Ansel", "Antoine", "Anton", "Apollo", "Aquiles", "Archie", "Aris",
    "Arlo", "Armand", "Armando", "Arnold", "Arturo", "Asa", "Ash", "Atticus", "August", "Aurelio", "Axel", "Bakari",
    "Barnaby", "Bartholomew", "Basil", "Bastian", "Baxter", "Beau", "Benedict", "Benjamin", "Benji", "Bernard", "Bilal",
    "Bjorn", "Blaine", "Booker", "Boone", "Boris", "Boyd", "Bradley", "Bram", "Brant", "Brennan", "Brock", "Bruno",
    "Bryson", "Buddy", "Buster", "Byron", "Caesar", "Cal", "Caleb", "Callum", "Calvin", "Cannon", "Carlos", "Caspian",
    "Cassius", "Cedar", "Cedric", "Chance", "Chester", "Chidi", "Clarence", "Clark", "Claude", "Clay", "Clement",
    "Clifford", "Clint", "Clyde", "Cody", "Colby", "Cole", "Colt", "Conrad", "Cooper", "Corey", "Cormac", "Cornelius",
    "Cosmo", "Craig", "Cruz", "Curtis", "Cuthbert", "Cyrus", "Dale", "Dallas", "Damian", "Damon", "Dante", "Darius",
    "Darnell", "Dashiell", "Davion", "Davis", "Dawit", "Dawson", "Deandre", "Declan", "Deke", "Demetrius", "Denver",
    "Denzel", "Derrick", "Deshawn", "Desmond", "Dev", "Dewey", "Dexter", "Diego", "Dimitri", "Dmitri", "Dominic",
    "Donovan", "Dorian", "Douglas", "Dov", "Drake", "Duke", "Duncan", "Dustin", "Dwayne", "Dylan", "Eamon", "Earl",
    "Edgar", "Edison", "Edmund", "Eduardo", "Efren", "Einar", "Eldon", "Eli", "Elias", "Elijah", "Ellis", "Elmer",
    "Elton", "Emeka", "Emil", "Emiliano", "Emmanuel", "Emmett", "Enoch", "Enzo", "Ephraim", "Erik", "Ernest", "Ernesto",
    "Errol", "Esteban", "Ethan", "Eugene", "Evander", "Everett", "Ezra", "Fabian", "Faisal", "Farid", "Felix", "Fergus",
    "Fernando", "Finn", "Finnian", "Fitz", "Fletcher", "Flint", "Floyd", "Forrest", "Foster", "Francisco", "Frank",
    "Franklin", "Frederick", "Gabriel", "Gage", "Gareth", "Garland", "Garrett", "Gaspard", "Gavin", "Genaro", "Gerald",
    "Geronimo", "Gideon", "Gilbert", "Giovanni", "Glenn", "Grady", "Graham", "Grant", "Gregor", "Griffin", "Gunnar",
    "Gus", "Gustavo", "Hakeem", "Hal", "Hamish", "Hank", "Harlan", "Harold", "Harvey", "Hassan", "Hayden", "Heath",
    "Hector", "Henrik", "Herman", "Holden", "Homer", "Horace", "Howard", "Hudson", "Hugo", "Humberto", "Ian", "Ibrahim",
    "Idris", "Ignacio", "Ignatius", "Igor", "Ike", "Isaac", "Isaiah", "Ishaan", "Israel", "Ivan", "Ivo", "Jabari",
    "Jace", "Jackson", "Jamal", "Jamar", "Jaroslav", "Jarrett", "Jasper", "Javier", "Jaylen", "Jedidiah", "Jensen",
    "Jermaine", "Jerome", "Jesse", "Joachim", "Joaquin", "Joel", "Jonah", "Jonas", "Jordan", "Jorge", "Joshua",
    "Josiah", "Juan", "Jude", "Julian", "Julius", "Kai", "Kaleb", "Kamal", "Kareem", "Kasper", "Keanu", "Keegan",
    "Keith", "Kellan", "Kelvin", "Kendrick", "Kenji", "Khalil", "Kieran", "Killian", "Kingsley", "Kiran", "Knox",
    "Kofi", "Kurt", "Kwame", "Kwesi", "Lachlan", "Lamar", "Lamont", "Landon", "Lars", "Laurent", "Lawrence", "Leander",
    "Lennox", "Leo", "Leonard", "Leonidas", "Leopold", "Leopoldo", "Leroy", "Levi", "Lincoln", "Linus", "Lionel",
    "Lloyd", "Lorenzo", "Luca", "Lucian", "Lucius", "Lucky", "Ludwig", "Luther", "Mack", "Magnus", "Mahmoud", "Malachi",
    "Malcolm", "Malik", "Manuel", "Marcel", "Marcus", "Marlon", "Marques", "Marshall", "Martin", "Mason", "Mateo",
    "Matthias", "Maurice", "Maximo", "Maxwell", "Mekhi", "Melvin", "Merrick", "Micah", "Miguel", "Miles", "Milo",
    "Mohamed", "Moises", "Montgomery", "Mordecai", "Moses", "Murray", "Mustafa", "Napoleon", "Nasir", "Nate",
    "Nathaniel", "Naveen", "Nehemiah", "Neil", "Nestor", "Nico", "Nigel", "Nikolai", "Noah", "Noel", "Nolan", "Oakley",
    "Obadiah", "Olaf", "Oleg", "Olufemi", "Omar", "Omari", "Oren", "Orlando", "Oscar", "Osman", "Oswald", "Otis",
    "Otto", "Owen", "Pablo", "Pascal", "Patrick", "Pavel", "Pax", "Paxton", "Pedro", "Percy", "Philip", "Phineas",
    "Pierre", "Porter", "Preston", "Prince", "Quentin", "Quincy", "Quinton", "Rafael", "Rafe", "Raheem", "Raj", "Ralph",
    "Ramon", "Randolph", "Rasheed", "Raul", "Ravi", "Raymond", "Reggie", "Reginald", "Remy", "Reuben", "Rex", "Rhys",
    "Ricardo", "Rio", "Ripley", "Rocco", "Roderick", "Rodrigo", "Rogelio", "Rohan", "Roland", "Roman", "Ronan", "Rowan",
    "Royce", "Ruben", "Rudy", "Rufus", "Rupert", "Russell", "Sal", "Salvador", "Samir", "Samson", "Sanjay", "Santiago",
    "Santino", "Saul", "Sawyer", "Seamus", "Sebastian", "Sergei", "Seth", "Shane", "Sherman", "Sidney", "Silas",
    "Simeon", "Slade", "Sol", "Solomon", "Spencer", "Stanley", "Stefan", "Stellan", "Sterling", "Stuart", "Sven",
    "Sylvester", "Takeshi", "Tariq", "Tate", "Tavares", "Teddy", "Terrell", "Terrence", "Tevin", "Thaddeus", "Thatcher",
    "Theo", "Titus", "Tobias", "Tobin", "Tomas", "Torsten", "Travis", "Tremaine", "Trent", "Trevor", "Tristan",
    "Tucker", "Tyrell", "Tyson", "Ulrich", "Ulysses", "Uri", "Uriah", "Vance", "Vaughn", "Vernon", "Vikram", "Viktor",
    "Vincent", "Virgil", "Vito", "Vladimir", "Walker", "Wallace", "Walter", "Warren", "Waylon", "Wendell", "Wes",
    "Wesley", "Weston", "Wilfred", "Willard", "Winfred", "Winston", "Woodrow", "Wyatt", "Xander", "Xavier", "Yannick",
    "Yosef", "Yousef", "Yusuf", "Zachary", "Zander", "Zeb", "Zeke", "Zion",
];
/// Those that are anybody's.
const ANY: [&str; 137] = [
    "Addison", "Alex", "Angel", "Ari", "Ash", "Ashton", "Aspen", "Avery", "Azure", "Bailey", "Banks", "Bay", "Blake",
    "Blue", "Bowie", "Briar", "Brook", "Cameron", "Campbell", "Casey", "Charlie", "Cody", "Corey", "Cypress", "Dakota",
    "Dallas", "Darcy", "Devin", "Dorian", "Drew", "Echo", "Eden", "Ellis", "Ember", "Emerson", "Emery", "Ever", "Fable",
    "Finley", "Frankie", "Gray", "Greer", "Hadley", "Harley", "Harper", "Haven", "Hollis", "Indigo", "Jackie", "Jamie",
    "Jay", "Jesse", "Jett", "Jules", "Juno", "Kai", "Kendall", "Kerry", "Kit", "Kyle", "Lake", "Lane", "Lennon",
    "Lennox", "Lex", "Linden", "Lior", "Logan", "London", "Lou", "Lyric", "Marley", "Marlowe", "Max", "Merritt",
    "Micah", "Milan", "Monroe", "Morgan", "Navy", "Nico", "Noel", "North", "Oakley", "Ocean", "Onyx", "Pat", "Payton",
    "Perry", "Phoenix", "Quinn", "Rain", "Ramsey", "Raven", "Reagan", "Reese", "Remi", "Riley", "Rio", "Ripley",
    "River", "Robin", "Rory", "Rowan", "Sage", "Sam", "Sasha", "Scout", "Shay", "Shiloh", "Sidney", "Skye", "Skyler",
    "Sol", "Sparrow", "Star", "Sterling", "Stevie", "Storm", "Sutton", "Tatum", "Taylor", "Teagan", "Terry", "Toby",
    "Toni", "Tracy", "Tristan", "Tyler", "Val", "Vale", "West", "Winter", "Wren", "Zen", "Zephyr", "Zion",
];
const LAST: [&str; 1011] = [
    "Abara", "Abbott", "Abdi", "Abernathy", "Abernethy", "Achebe", "Ackerman", "Acosta", "Adair", "Adeyemi", "Adkins",
    "Adler", "Afolabi", "Agnew", "Aguilar", "Agyeman", "Ahmadi", "Aiken", "Akande", "Akintola", "Alarcon", "Albright",
    "Alcantara", "Alcott", "Aldana", "Alder", "Aldridge", "Alston", "Alvarado", "Amadi", "Amador", "Ambrose", "Ames",
    "Anaya", "Anderssen", "Andrade", "Angelou", "Ansah", "Appiah", "Applewhite", "Aquino", "Arbuckle", "Arce", "Archer",
    "Armand", "Arroyo", "Asante", "Ashby", "Ashworth", "Atkins", "Atwood", "Avalos", "Avery", "Ayala", "Ayers",
    "Babatunde", "Bachman", "Badger", "Baird", "Bakshi", "Baldwin", "Ballard", "Bandele", "Banerjee", "Banks",
    "Baptiste", "Barboza", "Barclay", "Barlow", "Barnes", "Barrera", "Barrientos", "Barron", "Bass", "Bassett",
    "Batista", "Bauer", "Baxter", "Beauchamp", "Beaumont", "Becerra", "Beck", "Beckett", "Bellamy", "Bello", "Belmont",
    "Benitez", "Bennett", "Benoit", "Berger", "Bergstrom", "Bernal", "Berry", "Bertrand", "Bexley", "Bhatt", "Bianchi",
    "Birch", "Bishop", "Bjorkman", "Blackburn", "Blackwood", "Blaise", "Blanchard", "Blaylock", "Bloom", "Blythe",
    "Bodine", "Bolton", "Bonner", "Booker", "Boone", "Booth", "Boswell", "Bouchard", "Boucher", "Bowden", "Bowman",
    "Boyle", "Braddock", "Bradshaw", "Brandt", "Bravo", "Brennan", "Brewer", "Bridges", "Briggs", "Brightwell",
    "Brisco", "Bristow", "Brooks", "Broussard", "Brubaker", "Bruno", "Bryant", "Buchanan", "Buckley", "Buckner",
    "Burdette", "Burgess", "Burke", "Burnett", "Butler", "Bynum", "Byrd", "Caballero", "Cabrera", "Cade", "Calder",
    "Caldwell", "Callahan", "Calloway", "Camara", "Campos", "Cannon", "Cantrell", "Cardenas", "Carlisle", "Carmichael",
    "Carney", "Carrillo", "Carter", "Cartwright", "Carver", "Cassidy", "Castellano", "Castillo", "Cavanaugh",
    "Chakraborty", "Chamberlain", "Chambers", "Chandler", "Chandra", "Chapman", "Chase", "Chaudhry", "Chavez", "Chen",
    "Childs", "Choi", "Christensen", "Chukwu", "Cisneros", "Cisse", "Clay", "Clayborne", "Clemens", "Clifton", "Cobb",
    "Coffey", "Colby", "Coleman", "Collier", "Colt", "Combs", "Conley", "Connolly", "Conte", "Contreras", "Conway",
    "Cooley", "Cooper", "Copeland", "Cordero", "Cordova", "Cormier", "Cortez", "Costello", "Coulter", "Covington",
    "Craft", "Crane", "Craven", "Crawford", "Crews", "Crosby", "Cross", "Crowder", "Crowe", "Cruz", "Culpepper",
    "Cunningham", "Curry", "Dahl", "Dalton", "Daniels", "Danjuma", "Danso", "Darby", "Darden", "Daugherty", "Davenport",
    "Dawes", "Dawson", "Decker", "Deering", "Dejesus", "Delacroix", "Delaney", "Delarosa", "Delgado", "Demir",
    "Dempsey", "Denton", "Desai", "Devereaux", "Dhillon", "Diallo", "Diaz", "Dickerson", "Dietrich", "Dillard", "Dixon",
    "Dobbs", "Dogan", "Dominguez", "Donnelly", "Dorsey", "Doucet", "Dougherty", "Dove", "Doyle", "Drake", "Driscoll",
    "Drummond", "Duarte", "Dubois", "Dudley", "Dufort", "Dugan", "Dunbar", "Duncan", "Dupree", "Durant", "Durham",
    "Eason", "Easterling", "Eastman", "Eaton", "Eberhardt", "Echols", "Edmonds", "Ekwueme", "Eldridge", "Ellery",
    "Elliott", "Elmore", "Emerson", "Endo", "Engel", "Eriksen", "Escobar", "Espinoza", "Esposito", "Estrada",
    "Everhart", "Ezeudu", "Fairchild", "Fairfax", "Falk", "Farmer", "Farouk", "Farrell", "Faulkner", "Favre", "Feldman",
    "Fenn", "Fenwick", "Ferguson", "Fernandez", "Ferrari", "Fields", "Figueroa", "Finch", "Fischer", "Fitzgerald",
    "Fitzpatrick", "Fleming", "Fletcher", "Flood", "Flores", "Fofana", "Foley", "Fontaine", "Forde", "Forsythe",
    "Foster", "Fournier", "Fox", "Franco", "Fraser", "Freeman", "Fritz", "Frost", "Fry", "Fuentes", "Fujimoto",
    "Fukuda", "Fuller", "Gaines", "Galindo", "Gallagher", "Gallardo", "Galloway", "Gamble", "Garcia", "Garland",
    "Garrick", "Garrison", "Gaspard", "Gauthier", "Gebre", "Gentile", "Gentry", "Gibbs", "Gill", "Gillespie", "Gilmore",
    "Glover", "Goddard", "Goldberg", "Gomez", "Gonzalez", "Goode", "Goodwin", "Gordon", "Gould", "Grady", "Granados",
    "Granger", "Grant", "Graves", "Greco", "Greenfield", "Greer", "Griffith", "Grimes", "Grove", "Guerra", "Guerrero",
    "Guidry", "Gupta", "Guthrie", "Gutierrez", "Hackett", "Haddad", "Hadley", "Haines", "Hale", "Halloran", "Hamilton",
    "Hammond", "Hancock", "Hanley", "Hanna", "Hansen", "Harada", "Hardin", "Hardy", "Hargrove", "Harlan", "Harmon",
    "Harper", "Harrington", "Hart", "Hartley", "Hassan", "Hatcher", "Hawkins", "Hawthorne", "Hayashi", "Hayes",
    "Hayward", "Heath", "Hebert", "Heller", "Henderson", "Hendricks", "Hendrix", "Hendry", "Hernandez", "Herrera",
    "Hidalgo", "Higgins", "Hightower", "Hinton", "Hirsch", "Hobbs", "Hoffman", "Holbrook", "Holiday", "Holloway",
    "Hood", "Hooper", "Hopkins", "Horne", "Horowitz", "Horton", "Horvat", "Hough", "Houston", "Howell", "Hsu", "Huang",
    "Hubbard", "Huff", "Hume", "Humphrey", "Hurst", "Hussein", "Hutchins", "Hyde", "Ibarra", "Idowu", "Iglesias",
    "Ikeda", "Ingram", "Irving", "Irwin", "Islam", "Ito", "Ivanov", "Iyer", "Jackson", "Jacobsen", "Jaeger", "Jain",
    "Jamison", "Jansen", "Jaramillo", "Jarrett", "Javier", "Jefferson", "Jensen", "Jimenez", "Jimmerson", "Jolly",
    "Joshi", "Joubert", "Juarez", "Jung", "Kamara", "Kaminski", "Kane", "Kang", "Kapoor", "Katz", "Kaufman", "Keating",
    "Keita", "Kelleher", "Keller", "Kelley", "Kemp", "Kendall", "Kennard", "Kenyatta", "Kerr", "Kessler", "Khan",
    "Kilgore", "Kim", "Kimura", "Kincaid", "King", "Kingston", "Kirby", "Kirkland", "Kirkpatrick", "Klein", "Knight",
    "Kobayashi", "Koch", "Kone", "Koroma", "Kovac", "Kovacs", "Kowalski", "Kramer", "Krause", "Kruger", "Kumar",
    "Kurtz", "Kuznetsov", "Lachance", "Lacroix", "Lambert", "Lamont", "Lancaster", "Landry", "Lane", "Lang", "Langford",
    "Langston", "Larkin", "Larsen", "Latham", "Laurent", "Lawson", "Lazarus", "Leblanc", "Ledford", "Lee", "Lehman",
    "Lennon", "Leone", "Leung", "Levine", "Lightfoot", "Lin", "Lindgren", "Lindholm", "Livingston", "Locke", "Lockhart",
    "Lofton", "Logan", "Lombardi", "Long", "Lopez", "Love", "Lovelace", "Lowe", "Lozano", "Lucero", "Lujan", "Luna",
    "Lund", "Lynch", "Mabry", "Macdonald", "Mack", "Mackenzie", "Maddox", "Madrigal", "Magana", "Mahoney", "Maldonado",
    "Malhotra", "Malone", "Mancini", "Mansour", "Marchetti", "Marin", "Marino", "Marks", "Marlowe", "Marquez", "Marsh",
    "Marshall", "Martinez", "Mason", "Massey", "Mathis", "Matsuda", "Matthews", "Maxwell", "Mayer", "Mayfield", "Mbaye",
    "Mbeki", "McAllister", "McBride", "McCabe", "McCall", "McCallister", "McClain", "McCoy", "McCrae", "McDaniel",
    "McFadden", "McGrath", "McIntyre", "McKay", "McKinney", "McLeod", "McMillan", "McNair", "McQueen", "Meadows",
    "Medina", "Mehta", "Mejia", "Melendez", "Mendes", "Mendez", "Mendoza", "Mensah", "Mercado", "Mercer", "Merritt",
    "Merriweather", "Meyer", "Middlebrook", "Middleton", "Mifune", "Milligan", "Mills", "Miranda", "Mitchell",
    "Mizrahi", "Monk", "Monroe", "Montoya", "Moon", "Mooney", "Morales", "Moreau", "Moreno", "Mori", "Morrison",
    "Morrow", "Mosley", "Moss", "Moura", "Moyo", "Mueller", "Mullins", "Murphy", "Mustafa", "Myers", "Nair", "Nakamura",
    "Nakano", "Nash", "Navarro", "Ndiaye", "Ndlovu", "Neal", "Nelson", "Nesbitt", "Nevarez", "Newell", "Newton",
    "Nguyen", "Nichols", "Nielsen", "Nightingale", "Nixon", "Nkosi", "Noble", "Nolan", "Novak", "Nunez", "Nwosu",
    "Oakes", "Obi", "Obrien", "Ochoa", "Oconnor", "Odell", "Odom", "Oduya", "Ogawa", "Ogden", "Okafor", "Okeke",
    "Okonkwo", "Okoye", "Oliveira", "Olmos", "Olsen", "Onishi", "Onyango", "Orozco", "Orr", "Ortega", "Osborne", "Osei",
    "Osman", "Osullivan", "Overstreet", "Owens", "Ozturk", "Pace", "Pacheco", "Page", "Paige", "Palacios", "Papadakis",
    "Pappas", "Park", "Parker", "Parrish", "Patel", "Patterson", "Payne", "Pearce", "Peck", "Pedersen", "Pena", "Penn",
    "Pennington", "Peralta", "Perkins", "Petersen", "Petrov", "Petty", "Pham", "Phan", "Phelps", "Pickett", "Pierce",
    "Pike", "Pineda", "Pinto", "Pittman", "Ponce", "Pope", "Porter", "Posey", "Potts", "Powell", "Prescott", "Prince",
    "Pritchard", "Pruitt", "Pryor", "Quarles", "Quinlan", "Quinn", "Quintana", "Quintero", "Rafferty", "Raines",
    "Ramires", "Ramos", "Ramsey", "Rand", "Randall", "Ransom", "Rao", "Rasmussen", "Rawls", "Raymond", "Redd", "Reddy",
    "Redmond", "Reese", "Reid", "Reyes", "Reynolds", "Rhee", "Rhodes", "Rice", "Richards", "Richter", "Ridley", "Riggs",
    "Rios", "Rivera", "Roach", "Robles", "Rocha", "Rockwell", "Rodriguez", "Rojas", "Roman", "Romero", "Rosales",
    "Rose", "Rosen", "Ross", "Rossi", "Roth", "Rourke", "Rousseau", "Rowe", "Rowland", "Royal", "Ruffin", "Ruiz",
    "Rusk", "Russo", "Rutledge", "Ryder", "Sadler", "Saito", "Salazar", "Saldana", "Salinas", "Samuels", "Sanchez",
    "Sandoval", "Sands", "Santana", "Santiago", "Santos", "Sato", "Saunders", "Savage", "Sawyer", "Schaefer",
    "Schaffer", "Schmidt", "Schneider", "Schroeder", "Schultz", "Schwartz", "Sellers", "Serrano", "Sesay", "Sewell",
    "Seymour", "Shah", "Sharma", "Shaw", "Shelton", "Shepherd", "Sheridan", "Shields", "Short", "Silva", "Simmons",
    "Sinclair", "Singh", "Sinha", "Skinner", "Slater", "Sloan", "Snow", "Snyder", "Solis", "Solomon", "Song",
    "Sorensen", "Sosa", "Soto", "Sparks", "Spears", "Spencer", "Stafford", "Stanton", "Stark", "Steele", "Stein",
    "Stephens", "Sterling", "Stevenson", "Stokes", "Stone", "Storm", "Strickland", "Strong", "Stroud", "Suarez",
    "Sullivan", "Summers", "Sutherland", "Sutter", "Suzuki", "Swanson", "Sweeney", "Sylla", "Takahashi", "Takeda",
    "Talbot", "Tanaka", "Tang", "Tanner", "Tapia", "Tate", "Tavares", "Terrell", "Thibodeaux", "Thompson", "Thorne",
    "Thornton", "Tillman", "Tolbert", "Toledo", "Torres", "Toure", "Townsend", "Tran", "Traore", "Trent", "Trevino",
    "Trujillo", "Tucker", "Turner", "Tyler", "Underhill", "Underwood", "Upshaw", "Uribe", "Vail", "Valdez", "Valencia",
    "Valenti", "Valentine", "Vance", "Vandenberg", "Varela", "Vargas", "Vasquez", "Vaughn", "Vega", "Velasco",
    "Velazquez", "Velez", "Venable", "Vickers", "Vila", "Villanueva", "Vogel", "Vogt", "Wade", "Wagner", "Walden",
    "Walker", "Wallace", "Walton", "Wang", "Ward", "Warner", "Washburn", "Watanabe", "Waters", "Watkins", "Watts",
    "Weatherspoon", "Weaver", "Webster", "Weiss", "Weller", "Wells", "West", "Westbrook", "Wexler", "Whaley", "Wheeler",
    "Whitaker", "White", "Whitfield", "Whitlock", "Wiggins", "Wilder", "Wiley", "Wilkes", "Wilkins", "Willoughby",
    "Winchester", "Winfield", "Winslow", "Wolfe", "Wong", "Woodard", "Woodruff", "Woods", "Worthy", "Wright", "Wu",
    "Wyatt", "Yamamoto", "Yang", "Yates", "Yeager", "Yildiz", "Yoon", "York", "Young", "Yu", "Zamora", "Zapata",
    "Zavala", "Zeller", "Zhang", "Zhou", "Ziegler", "Zimmerman",
];
const TOWNS: [&str; 40] = ["Alder Flats", "Ashgrove", "Bayou Vert", "Beacon Hill", "Black Rapids", "Blue Mesa", "Brackwater", "Canyon Wells", "Cedar Fork", "Cold Harbor", "Copper Bend", "Coral Point", "Dry Creek", "Dunmore", "East Palisade", "Elk Prairie", "Ferris", "Fort Lowe", "Glass Lake", "Granite Pass", "Gull Island", "Hollow Pine", "Iron Ridge", "Juniper", "Kettle Falls", "Larkspur", "Lone Oak", "Marrow Bay", "Millbrook", "North Haven", "Orchard Park", "Pepper Hill", "Quarry Town", "Red Clay", "Saltmarsh", "Sawtooth", "Silver Run", "Stillwater Gap", "Tidewater", "Wichita Bluff"];
const SCHOOLS: [&str; 28] = ["Alder State", "Bayou Tech", "Beacon University", "Blue Mesa State", "Brackwater College", "Canyon A&T", "Cedar Valley", "Coastal Tech", "Copper State", "Dunmore College", "Eastern Prairie", "Fort Lowe Poly", "Glass Lake", "Granite State Tech", "Great Basin", "Gulf Southern", "Highland Union", "Iron Ridge", "Lakeshore", "Lone Oak A&M", "Marrow Bay", "Midland State", "North Haven", "Pacific Union", "Red Clay State", "Saltmarsh Tech", "Tidewater", "Western Mesa"];

pub fn one<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    list[(rng.next_u64() % list.len() as u64) as usize]
}

/// How somebody is spoken of ([`Own::says`]), and which way a name of theirs leans.
pub const SHE: &str = "She/her";
pub const HE: &str = "He/him";
pub const THEY: &str = "They/them";

/// Whose names somebody has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of {
    Women,
    Men,
    Anybody,
}
impl From<bool> for Of {
    fn from(woman: bool) -> Of {
        if woman { Of::Women } else { Of::Men }
    }
}
fn list(of: Of) -> &'static [&'static str] {
    match of {
        Of::Women => &WOMEN,
        Of::Men => &MEN,
        Of::Anybody => &ANY,
    }
}

/// A first and a last name.
pub fn person(rng: &mut Rng, of: impl Into<Of>) -> (String, String) {
    (one(rng, list(of.into())).into(), one(rng, &LAST).into())
}

/// How somebody is spoken of of whom only their body is known. (Dice of its own.)
pub fn spoken(seed: u64, woman: bool) -> &'static str {
    let u = Rng::stream(seed, "says").f32();
    match (woman, u) {
        (_, u) if u < 0.12 => THEY,
        (true, u) if u < 0.95 => SHE,
        (false, u) if u < 0.95 => HE,
        (true, _) => HE,
        (false, _) => SHE,
    }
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

/// What only some have before their name, and how often (in all of those who have anything).
const BEFORE: [(&str, f32); 12] = [("Dr.", 3.0), ("Big", 3.0), ("Lil", 2.0), ("Capt.", 1.5), ("Sgt.", 1.5), ("Rev.", 1.0), ("Prof.", 1.0), ("Sir", 1.0), ("Lady", 1.0), ("St.", 0.5), ("Count", 0.5), ("Coach", 0.5)];
/// And after it.
const AFTER: [(&str, f32); 7] = [("Jr.", 5.0), ("II", 1.6), ("III", 2.4), ("IV", 0.8), ("V", 0.2), ("Sr.", 0.5), ("Esq.", 0.2)];

/// Middle names and the like for somebody new. (With dice of its own: nobody else comes out differently for it.)
pub fn own(seed: u64, first: &str, of: impl Into<Of>, says: &str) -> Own {
    let of = of.into();
    let mut rng = Rng::stream(first.bytes().fold(seed, |h, b| h.wrapping_mul(131) + b as u64), "names");
    let mut other = || loop {
        let n = one(&mut rng, list(of));
        if n != first {
            return n.to_string();
        }
    };
    let (middle, second) = (other(), other());
    let (a, b, c) = (rng.f32(), rng.f32(), rng.f32());
    let born = birthday(rng.next_u64());
    let mut some = |often: f32, list: &[(&str, f32)]| {
        let (u, mut v) = (rng.f32(), rng.f32() * list.iter().map(|x| x.1).sum::<f32>());
        if u < often { list.iter().find(|x| { v -= x.1; v <= 0.0 }).unwrap_or(&list[0]).0.to_string() } else { String::new() }
    };
    // (A name is handed on to sons, mostly; both are rare.)
    let prefix = some(0.022, &BEFORE);
    let suffix = some(if says == SHE { 0.012 } else { 0.085 }, &AFTER);
    let _ = c;
    Own {
        prefix: if prefix == "Sir" && says == SHE { "Dame".into() } else if prefix == "Lady" && says != SHE { "Lord".into() } else { prefix },
        middle: if a < 0.72 { middle } else { String::new() },
        // (Only short ones are put together.)
        second: if b < 0.07 && first.len() + second.len() < 13 { second } else { String::new() },
        suffix,
        born,
        says: says.into(),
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

    /// Whatever a name can have, somebody has, and most have little of it.
    #[test]
    fn some_names_are_longer_than_others() {
        let all: Vec<Own> = (0..20_000u64).map(|k| own(k, "Kit", Of::Anybody, spoken(k, k % 2 == 0))).collect();
        let share = |f: &dyn Fn(&Own) -> bool| all.iter().filter(|o| f(o)).count() as f32 / all.len() as f32;
        assert!((0.015..0.03).contains(&share(&|o| !o.prefix.is_empty())));
        assert!((0.03..0.07).contains(&share(&|o| !o.suffix.is_empty())));
        assert!((0.03..0.08).contains(&share(&|o| !o.second.is_empty())));
        assert!((0.68..0.76).contains(&share(&|o| !o.middle.is_empty())));
        assert!((0.10..0.14).contains(&share(&|o| o.says == THEY)));
        assert!(BEFORE.iter().all(|b| b.0 == "Lady" || all.iter().any(|o| o.prefix == b.0)) && AFTER.iter().all(|a| all.iter().any(|o| o.suffix == a.0)));
        assert!(!all.iter().any(|o| o.prefix == "Sir" && o.says == SHE));
    }

    #[test]
    fn names_are_plain_and_nobody_is_there_twice() {
        for list in [&WOMEN[..], &MEN, &LAST, &ANY] {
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
