# MARGINS

American football where a player is a range, not a number. Every trait has a ceiling and a floor, wanders between them,
and drives a body that is physics from head to foot. Made on the [RUSSET](https://github.com/wheredeyatdoew1/RUSSET-ENGINE)
engine.

The players are robots, seven or eleven to a side, each of parts that hit, weigh and reach as they are drawn, and in each sits a
pilot.

What there is so far: seven against seven and eleven against eleven between any two of 32 clubs, by the rules (four downs, four quarters of five
minutes, two time outs each, kickoffs, punts, field goals, extra points and tries for two).
Nothing is pulled into a hand. A hand that touches takes hold with the strength it has, and whatever pulls harder gets away.

## Build

It is a project of the engine, so it lives inside the engine's folder and shares its build folder:

    git clone https://github.com/wheredeyatdoew1/RUSSET-ENGINE
    cd RUSSET-ENGINE
    git clone https://github.com/wheredeyatdoew1/MARGINS projects/MARGINS
    cd projects/MARGINS
    cargo run --release

A program that is handed on needs the `scenes` folder beside it.

## When something goes wrong

The game writes down what happens (`.russet/margins-logs`, below the folder it is started in): plays, throws and catches,
pictures that took too long and what they were at, and, when it freezes or crashes, where every thread of it stood. F8
puts the last of it into one zip to send; after a crash the menu says so and F8 shows the zip. Nothing is sent by itself.

`margins again TAPE` plays the match in it again, step by step the same, and `margins monkey` looks for trouble with
somebody who presses anything.

## Hand on a build

`project.json` says what the program is, what goes with it (`pack`) and where builds are published. From the engine's folder:

    python3 tools/nvidia.py projects/MARGINS
    python3 tools/publish_project.py projects/MARGINS --exe PATH/margins.exe --note "What is new"

The first line gets NVIDIA's files for DLSS into `nvidia/`, which goes with the program. They are NVIDIA's, under its own licenses
(packed beside them), and so in no repository. On an NVIDIA RTX card SETTINGS, PERFORMANCE, NVIDIA DLSS has them make a full-size
picture out of a smaller one; anywhere else, and without them, the game draws as it does by itself. NVIDIA is to be told before a
game with them in it is sold.

Russet Hub's PROJECTS page and `updater.exe` in the game's folder fetch it from there, with the game open or not.

## Play

It opens with the menu: FRANCHISE, QUICK PLAY and SETTINGS are there, the others say SOON. In QUICK PLAY, 11 ON 11 and 7 ON 7 lead to the versus screen: A and D (or the left stick) change your club, the left and right
arrows (or the right stick) the other's, and so do the arrows on the screen. SPACE kicks off, ESC goes back.

You are one of your own at a time: the passer, then whoever has the ball or is meant to get it; on defence whoever you
switch to. The computer plays everybody else, and yours too if you let it (I).

The mouse turns the view and your player tries to look where you look, as quickly as their feet let them; while they go for
a tackle they look at whoever they go for. C goes through the cameras: behind, broadcast, sideline, first person. Whoever plays
starts behind their player, whoever only watches from the stands: always the same side of them, so one club goes to the right and the
other one to the left.

A match is played in a stadium: about 15,000 people on two tiers, a strip of light all the way round between them with both clubs,
the score and the clock, and three large screens, each with a camera of its own on the game as it is just now. Sun and moon stand
where they would at that hour, and go on with the clock of the game (or of a league with a real one).

| | Xbox | Keyboard |
|---|---|---|
| Run | left stick | W A S D |
| Sprint, churn through a tackle | right trigger | Shift |
| Look | right stick | mouse ([ and ] for slower and faster) |
| Another camera | right stick, pressed | C |
| Juke left, juke right; spin out of a grip | left trigger and right stick, B | Q, E (or the arrows) |
| Hands up and head to the ball, for as long as you hold it | B | left click |
| Hit with the shoulder, near whoever has the ball; run somebody over, with it | left trigger and right stick up | left click |
| Hit low, on defence | left trigger and right stick down | right click |
| Snap | A | Space |
| Another play, before the snap | LB, RB | Q, E |
| All plays, to pick from, before the snap | | X; wheel or A D, W S for the formation, Tab for groups by player, F to flip, Space or a click |
| Closer, further away; in first person how wide you see | | mouse wheel |
| Throw (tap: a bullet, hold: a lob) | A, X, Y, B; RB to the fifth, eleven a side | 1, 2, 3, 4; 5 |
| Kick: hold to load the leg, let go to kick (a tap alone snaps a punt) | A | Space |
| Aim a kick | right stick | mouse |
| Fair catch, while a kick is on its way to you | RB | F |
| Keep the ball instead of handing it over, on a run | LB | Space |
| Stiff arm (at the nearest tackler, with the free hand) | X | right click, R |
| Tuck the ball with both hands; wrap up, or a hand on a pass | RB | F |
| Toss the ball underarm to the nearest ally who isn't ahead of you (it flies, and can be dropped), or to whoever has it next in a drawn play | LB | X |
| Punch at the ball, next to whoever has it | B | X |
| Dive, where you look | A with the ball, X without | T |
| Hurdle, with the ball | Y | Space |
| Jump for the ball | Y | Space |
| Another player, on defence or while the ball is in the air | LB | Tab |
| Time out, while the clock runs after a play | D-pad left | O |
| Wear and tear, and who plays: choose two to change places (from the next play on) | left stick, pressed | B |
| The AI plays your player, on or off | D-pad right | I, or the switch in the upper right corner |
| Play art and everybody's names, for as long as you hold it, before the snap | right trigger | Shift |
| One play forward, worked out in a moment with its clock time, between two plays | D-pad up | Enter |
| Help line, pause | D-pad down, Menu | H, Esc |
| Sound, full screen, back to the menu (paused) | | M, F11, Backspace |
| Settings: graphics, performance, sound, controls, the game (paused, or from the menu) | Y | O |

Eleven a side adds the ground game: runs, passes, fakes and those where it is decided on the way (RPO, ZONE READ). There are 112
plays out of 20 formations, in nine playbooks: sweeps, reverses, options, direct snaps, trick passes. In a franchise a club plays out of
the book its coaches like, until somebody chooses another one (PLAYBOOK on a club's page); in QUICK PLAY you choose yours. On a run the passer hands the ball over by himself and you go with the runner; before that
you can keep it, and on an RPO throw it. The line on the grass is the way the runner is meant to go; where the gap really
is, is up to those who block and those who get off their blocks.

A kick is a foot that hits a ball. The best leg on the field takes it, the bar fills while you load, and just below the top lies
the margin where it is met clean: KICK POWER says how far that carries, KICK ACCURACY how wide the margin is and how much the
aim sways. A mishit wobbles, a post is a post, and a hand in the way blocks it. On fourth down your club suggests the punt or the
posts: Q and E call something else (punt and field goal come after the last play). After a touchdown you kick for one, or call a
play and go for two from the two yard line. On a kickoff Q and E change between deep and onside, which has to go ten yards. Stand
still in your own end zone with a kick for a touchback. Every press kicks: a weak one barely travels, and who never lets go or never
presses sees the kicker go by themself after a while.

After a play you stand in the huddle and nothing is chosen for you; the coach's pick only has a mark in the list. Walk out, and a
card at the top says RUN, RPO, OPTION, PLAY ACTION, PUNT or FIELD GOAL.

PLAYBOOKS (in the menu under CREATION CENTER) is where books are put together and plays are drawn. Press somebody on the field from
above and pull: that is the way they run, or where they go to block if they are set to BLOCKS. MOVE PLAYERS changes where they stand, MOTION where they go before the snap, a right click takes
a route away. Under the field stands whose ball it is: who snaps it to whom, and for everybody who has it after that whether they
run, throw, fake, or hand or toss it on to somebody else. You play as whoever the snap goes to, and go on as whoever gets it next. Whoever RUNS A ROUTE may be thrown to, linemen too; whoever BLOCKS never is.
TRY IT plays it out with everybody in it and shows it from above. What you save lies in `margins-playbooks.json` in the game's own folder.

Those who defend have nineteen calls, man, zone and blitzes. Kicks are called too (X): deep, squib, sky or onside, and on the other side a
wedge, a wall on the left or on the right, a reverse, a rush at a punt or a fair catch.

Everybody gets tired. How much somebody has to run on is rolled at the start of each play, and how much an arm has for
throwing once a half. Every hard knock wears at the part of the body it lands on, by their toughness: scratches, then
bare metal, then burnt patches and sparks. A worn part takes from the traits that need it, mends a little between two plays or gets
worse, and what is worn right through is broken until the match is over: an arm hangs, a leg makes them hop, and
without a head nobody plays on. Eleven attack, eleven others defend, and each position has somebody behind it. (It
all starts over with the next match; in a franchise it stays, shows on the unit wherever it stands, and mends by the day.)

Whoever scores a touchdown celebrates it: thirty four ways, picked by which of twelve personalities they have. Twelve of them go somewhere (a lap,
a belly flop, a bull's charge), and teammates run after them. Teammates come over,
a camera goes in close, and nothing goes on before they are done. After every other play people make of it what it was: those it went
well for are glad and the others are not, in thirty two ways, by who they are and what they had to do with it.

A pilot's page also holds their EXPRESSIONS (a face for each of eight things they can feel, ready made or built from eyes, brows,
mouths, blushes, effects and shaking; the shape of their eyes stays theirs), their SIGNATURE POSE, and their unit's CELEBRATION,
acted out in the garage. While somebody is interviewed in the pilot bay, their best plays of the match run in a small window.
New people have names of up to six parts, and hair, clothes and beards that mostly go with how they are spoken of, but not always.

Before each snap all the plays come up as cards along the bottom, with the coach's pick marked, on defence the covers. The clocks
wait for you, unless the match is played with the FULL clock; SETTINGS says whether they come up by themselves.

Names show with the play art and at no other time: hold Shift before the snap, and the view goes back a little while the routes,
zones and blitzes are on the grass.

ESC is a menu of buttons: resume, the players and their wear, camera, who plays yours, time out, settings, controls, a report, leave.
SETTINGS keeps LIGHTING apart for day, dusk and night, or the same for all three, and lists every key under KEYS.

Every new league makes up its own clubs: town, name, colors, uniforms that go together, and a crest. A PNG or JPEG brought in as a
logo can be turned into a vector, shown beside the picture first. Coaches and general managers have looks, offices, poses and a page of
their own (THE STAFF, ABOUT), and sign one after the other at their desks when a league begins.

Every play is shown again from the snap to the whistle: SPACE goes on, C changes the camera, and V (or Y) opens it as a
theater, where the camera flies wherever you want it. Up close to a robot or the ball it hooks on and goes along.

| In the theater | Xbox | Keyboard |
|---|---|---|
| Fly, up and down | left stick, triggers | W A S D, E and Q |
| Look | right stick | mouse |
| Camera slower, faster | D-pad down, up | 1, 2 |
| Hook on | fly up to it | fly up to it, or left click |
| Let go | B | right click |
| View: free, broadcast, sideline; hooked: along, orbit, first person (robots), third person | X | C |
| Pause | A | Space |
| Back and on through the play; a picture at a time | LB, RB | left and right arrow; comma, period |
| Slow motion | D-pad left, right | down and up arrow |
| From the start | View | R |
| The mouse as an arrow, for the timeline | | Tab |
| Hide everything on the screen | | H |
| Done | Y | V, Esc |

## Franchise

There are three slots, each with a name of its own. A NEW LEAGUE has four shapes to start from and fifteen settings: how
many clubs, halves and divisions, games, byes, who goes on, how long a quarter is, squads, cap, rounds, deadline and more. Its page says which can still be changed
later (in SETTINGS) and which never. DEAL THE SQUADS begins in week one. BUILD IT YOURSELF puts every player and coach into one
room, where anybody can be changed; then the jobs are handed out one after the other, and a first draft fills every squad.

A draft can be watched, simulated, or both. A pick is a few short scenes: the club's speaker at the desk, whoever was chosen as
they hear it (in the building, or at home with their bare unit, whoever came along and a camera crew), the walk, their unit's
head in its new paint, and what they have to say. How they take it and how they talk comes from who they are. SPACE is the next
shot; NEXT PICK, 1X to 4X and SIM THE REST are at the top.

DRAFT CLASS becomes DRAFT ROOM on the day. Once it is opened the draft goes on by itself, whatever page one is on: the scenes in
a window, the clock on them, and the speeds beside it (1X to 4X, FULL SCREEN). Every club has the same time: 2:00 in the first
round, 1:00 after it. The clock runs until a card goes in; then THE PICK IS IN stands in its place for a moment, and the next
club's begins. How soon that is hangs on the pick (how close the best two on a club's list are) and on who sits in the room: an
impulsive manager needs a few seconds, an insecure one nearly all of it, longer still if manager and head coach don't get along.
Nobody waits for a scene: a pick joins the queue along the bottom, whoever is on the stage is seen to the end, and then it is
their turn. Until their name has been called there, the list says THE PICK IS IN. When the show falls too far back it only
announces some of the later ones. Away from the room it goes on in a small window that can be dragged anywhere or closed, and
comes back when it is your pick. You have the same clock, at any speed; when it runs out your staff chooses.

A league of 8 to 32 clubs that runs by itself: every line-up, trade, signing, sacking and draft pick is a club's own. The first
page has the list of all the others on the left. In the middle is the game one looks at, with TODAY'S GAMES below it: choose
one of them and it goes on top. SPECTATE (or PLAY IT) shows the two teams first. UNIFORMS
is what they wear: four for each club, on the two in front, and it says CLASH when they look alike; by itself the away team takes
whatever can be told from the home one. GAME RULES has the length of a quarter, replays, the camera and whether it is played by day, at dusk or at night, and for whoever runs one of
the two, who controls it, who makes substitutions and who calls time outs. LINEUPS has the season so far, who starts and who is out.
KICK OFF puts it on the field, with the pilots and units who play for the clubs that week; QUICK SIM lets it go by in a few seconds, with the ball on its way up and down between the two. ADVANCE DAY and ADVANCE WEEK
ask once more before anything happens. On the right are PICTURE (the playoffs as a bracket, as if the season ended today until they begin, and THE HUNT for a place; a game or a round is simmed from there after a question), MEDIA, what
day it is, and PLAYER MOVES.

A new league can have a LIVE CLOCK (real time, 2x, 4x and faster). Kickoffs are spread over the week, and games are played when
their time comes, whether the program is open or not. The speed only counts between them: a game always takes as long as a game
takes. LIVE SCORES, on the first page, in the schedule and on a game's own page, have the field, the ball and every play as it
happens. TUNE IN puts one of them on the field where it stands, with the same score, clock, down and ball; leave it and it goes on
from there. OTHER LIVE GAMES, in the pause menu, goes straight to another one that is on. During a game a ticker along the lower edge has
the others' scores, and now and then a big play of theirs is shown between two plays (SCORE TICKER and HIGHLIGHT CUTAWAYS in the
settings).

PLAY BY PLAY on a game's page has a REPLAY beside each play, in a game nobody played on the field too: the play is played with real
physics behind the page, again and again, until one try ends the way the book says, and that one is shown. It takes seconds, can be a
few yards off, and now and then nothing fits; then the page says so. What is shown is a real game: that club's stadium, its crowd, the
light of that hour.

SETTINGS lets days go by on their own at one of four speeds. Whoever takes a club over (there, or on the club's own page) plays its games, sets its chart, trades, signs and drafts, and can give it back at any time. Who leaves a game early
gets the rest worked out from there.

A year has ten weeks, semi finals and a final unless its league was set up otherwise (all 32 clubs: eight divisions of four,
seventeen games and a week off, 14 play on), then DRAMA, FREE AGENCY, THE DRAFT and TRAINING CAMP. Traits, moods, contracts,
staff and what a game leaves on a unit carry over from week to week; nobody is ever deleted. Three leagues are kept, in
`.russet/margins-franchise/`, and saved every week.

A club has a general manager, a head coach and three coordinators, each with a temperament. Coaching never makes anybody's best day
better: it only narrows the gap below it, down to what that coordinator can do for anybody, one project at a time and week
after week. Only age moves the best day. How good a coordinator is also decides how well you can see what your own people can
do. THE STAFF has who works on whom, which three traits they put first, and how they get along with the manager, from
INSEPARABLE to BROKEN; who is not backed any longer is let go after the season. Coordinators call the plays of a game, watched or
worked out, and a head coach who doesn't let them does it instead.

TRADES is between any two clubs: pick one, look at their players and picks beside yours, and put up to six on either side. It says
how much they like it, what it does to both caps and what they would also want. Every club's picks for three years, who is on the
block and what was traded are beside it. On a day without games the first page says NO GAME SELECTED, and a game on a later day asks
before it skips any.

Every club has a stadium of its own. STADIUM on its page has turf or real grass (which grows in dirt), ten patterns, the colors of
everything, numbers and how they look, what is in the middle and in the end zones (a word, a city, a picture, a design drawn in the
maker), mirrored or not, and the walls, seats and goal posts, with the stadium itself behind the page by day or by night. Black
crumbs fly from turf, and earth from grass.

MEDIA has the news and, under CHANNELS, up to eight broadcasters who take turns showing the games. Each has a logo (from the logo maker), colors, a studio, two
hosts, four dials for its personality, a team it likes, and a scoreboard of its own: where it is, how it is laid out, its shape, its
paint, and what it shows. Some weeks a channel has a show: two at a desk, the plays of the week again on the field, players before a
microphone and coaches in their office, all of it about the games that were played.

Its OUTLETS are seventeen desks that only know what anybody could (scouting and box scores), what people post, and interviews about
the game that was really played. In a league game posts come up on the left as things happen.

RATINGS on somebody's page shows a range: worst day to best day, and the usual one. The lowest and the highest number it could
be stand on either side. It is blurred at first and
clears up the more they have been seen playing. Below each trait is the mood that steadies it (+) and the one that shakes it (-).
One in nine is left-handed. IDENTITY, under PILOT, has the rest of them: up to five parts of a name, birthday, hometown, college,
pronouns, the hand they throw with and a biography, all of it theirs to change.

Everybody has a page with the garage behind it: their agon unit on its stand, themselves in front, in the club's colors.
CUSTOMIZE changes either; PILOT and AGON UNIT say which: a body, a face, hair, makeup and clothes for the one, seven parts
for the other, the color of its skeleton (six shades from white to black, which goes with them from club to club) and how it
celebrates. Whatever there is to choose from is shown as it would look on them: a small live picture each. Drag to turn them.

What colors they wear is their club's: UNIFORM on the club's page (or TEAM UNIFORM from a player's) is a studio with the club's
best player in it, the pilot on the left and their unit on the right, in HOME, AWAY, ALTERNATE or BLACKOUT. Press one of them to go
up to them. The pilot has three colors, the unit five, a pattern (twenty six) and a kind of numbers; press one of its eleven parts,
and just that part gets colors and a pattern of its own and, if you like, the player's name, the team's name or the number on it.
ESC goes back a step. COLOR WHEEL, below the palette, mixes any color and puts it into the palette; a right click (X on a
controller) deletes one. The palette is yours, for every league (`.russet/margins-colors.txt`).

There are seventeen positions, from halfback and fullback to free safety and punter, 42 to a roster, 36 of them dressed, and a
practice squad of six: whoever is needed is called up from it for one game (three at the most), or for good. DEPTH CHART has all
of them.

ABOUT, beside UNIFORM, is who a club is: its lore, its history, what it has managed, the league's records, and the Hall of
Fame, which the general managers vote on every year after the final. CUSTOMIZE changes its town, name, letters, story, the two colors of its
pages (of every page, for the club you run) and logo:
the first one, a crest in its colors (ten plates, ten patterns, letters in five cuts), one made in the LOGO MAKER, or a square PNG with a transparent background, best 1080 by
1080. IMPORT A LOGO asks for one, dropping it on the window works too, and so does putting it into `.russet/margins-franchise/logos`.
It goes on the units as well: CREST, on a uniform's page, says where (head, chest, back, waist, shoulders, arms, thighs, shins), and with
one part picked also on which side, how large, and a little higher, lower or further over.

The LOGO MAKER puts a logo together from layers: 66 shapes, words in an alphabet of its own, any color, a border; drag, turn and resize
them, several at once with SHIFT or a box around them. LAYERS lists them: drag to reorder, hide, lock, rename, group. Align, space
evenly, flip, copy and paste, zoom with the wheel; CTRL+Z takes a step back. It is kept as an SVG that holds its layers, so it can be opened again and changed.

A unit has seven parts, each in ten makes: STOCK, SLAB, BLADE, CURVE, BRUTE, GUARD, RAPTOR, ACE, DIVA and SIREN, and there are twenty
heads. What a part looks like is what it hits, weighs and reaches with.

W A S D or the left stick choose, SPACE or A does it, Q and E or the shoulders go through the tabs, ESC or B goes back, and the
mouse does all of it, its wheel for lists.

## Rules

A pass is over the moment it touches the ground. A fumble, or a ball thrown or dropped backwards, stays live until somebody
has it. There is one penalty, pass interference: a defender who hits the receiver before the ball is there gives the offence
the spot and a first down; a receiver who pushes off for it costs ten yards. How often it happens is up to intelligence.

Beside your player floats a window with their pilot, live: what they feel shows, each in their own way. The tag next to it
shows the one trait that is asked for most. Its number slips to pieces: the further the trait is from its ceiling and the
wider its gap, the more. After a play it shows the pilot's temper instead.
So has whoever has the ball, and whichever opponent is nearest to them, once they are close. Nobody else.

Both squads stand beside the field, 25 units a side, watching and reacting; the worn ones go into their club's tent one at a
time, and two camera operators a side follow the ball. The pilots sit in pods in the bay under the stands. The bay is shown at the
end of a quarter, at halftime, at the end and now and then between plays (never on the FAST clock); a reporter asks whoever did
the most. The first person camera is the inside of such a pod: dials, the unit's condition, a radar, and a log of every input
that says ERROR when a worn part spoiled it. `margins bay` makes pictures of the bay.

Three referees follow the play: one behind it, one along the sideline, one deep. They signal how it ended and throw the
flag. Nothing can touch them: whoever runs through one goes on, and the referee is a broken picture for as long.

Whoever has the ball at the end mostly just lets go of it. By temper they may throw it into the stand (showy, after a good
play) or at the head of whoever was in the way (hot), who won't like it.

After a play everyone lies there two to three seconds, by how hard they came down, gets up by themselves and shakes it
off. What they are like decides the rest: the hot ones push off whoever lies on them, and shove once they are up.

A runner is down when one of the others brought them down or touches them on the ground. Whoever falls by themselves gets up
and goes on. Whoever holds on slows a runner by their weight: half of it with one hand, all of it with two, by nine tenths at
most; the worse they tackle, the sooner they are shaken off.

A catch at the sideline counts with both feet, or any other part of the body, down inside before anything touches the line. The
better the awareness, the more a receiver does for that: shorter steps, toes that tap or drag. The bar on the back of the hands
lights up as soon as the ball is theirs, and feet count from then on, not before. With the best hands that is as soon as it
touches them, with poor ones it takes half a second, and longer with somebody on them. Until then the ball sits loosely and is
knocked out easily, less so with good ball security, and that is an incomplete pass, not a fumble.

Passes are caught in many ways, judged from how the ball flies: with both hands in front of it, off to one side, clapped between
them from above and below, in a basket, against the body, or with one hand. The trunk turns and bends with it, in a dive too, and how far
somebody reaches depends on how they are built. Teammates see who is about to catch it, go round them and leave the ball alone. Everybody knows which way is the right one; whether it stays in their hands is up to those, and to who is near. A ball that is knocked off its way tumbles and is hard to hold for anybody.

Before a break a receiver may give away where he is going (ROUTE RUNNING); whether the one who covers him reads that right is up
to COVERAGE, and the wrong way costs him steps. Whoever runs with the ball finds holes by BALL CARRIER VISION; what they do about
them is up to their style (patient, downhill or bouncer, by what they are best at) and to INTELLIGENCE.

## Check

    cargo test --profile quick
    cargo run --profile quick -- trials --plays 1000             # tackles by themselves: how they end, no broken bodies
    cargo run --profile quick -- trials --plays 200 --drill 1    # passes
    cargo run --profile quick -- trials --plays 60 --drill 4 --tell 1   # a match by itself, every play in a line
    cargo run --profile quick -- trials --plays 20 --drill 9 --tell 1   # the same with eleven a side
    cargo run --profile quick -- kicks --side 2 --at 65 --plays 24 --tell 1   # kicks and nothing else (1 punts, 2 posts, 3 off, 4 onside) from this yard line
    cargo run --profile quick -- tries --drill 9 --plays 3 --name "REVERSE"   # plays by name, each so many times: whether they go as they are drawn
    cargo run --profile quick -- studio --size 1920x1080         # pictures of the playbooks and of the board
    cargo run --profile quick -- pile                            # fourteen in one heap: milliseconds a frame
    cargo run --profile quick -- lane                            # one robot alone: how fast it starts, stops and cuts, what its feet do
    cargo run --profile quick -- turns                           # what agility makes of turns and jukes
    cargo run --profile quick -- hurdles                         # and of hurdles: how high, and whether it lands on its feet
    cargo run --profile quick -- stick --plays 140               # a stick thrown about: nobody falls over by themselves
    cargo run --profile quick -- film --drill 1 --at 100,160     # pictures without a window (--clubs 2,5: who plays; --cam 1: broadcast, 2: sideline, 3: first person; --on 1: one player from near by; --kick 1,40: a punt from the 40; --theater 1)
    cargo run --profile quick -- front --at 150,330              # and of the menu and the versus screen

    cargo run --profile quick -- league --plays 15 --seed 5      # so many years of a league, in numbers
    cargo run --profile quick -- books --plays 8                 # the same numbers from games really played
    cargo run --profile quick -- pages --plays 8 --seed 5        # pictures of every page of a franchise (--at 21,28: only these)
    cargo run --profile quick -- night --at 900,2400             # and of a league game
    cargo run --profile quick -- recap --seed 7 --plays 2 --at 100,400   # a play of a simulated game, played again (the third large one)
    cargo run --profile quick -- newsroom --seed 7 --plays 1 --at 1,2,4   # parts of a channel's show (998: all of it, as it goes)
    cargo run --profile quick -- draft --seed 5 --at 0,4      # the scenes of these picks (--side 1: a league's first draft)
    cargo run --profile quick -- crew --size 2400x1350           # pilots side by side, their faces and heads

The same seed and the same hands give the same game, bit for bit (`hash` in what `trials` prints).

## Where things are

- `src/traits.rs` the twenty two traits and how they wander; `src/wear.rs` what a match leaves on a robot: tired legs, a tired arm, worn and broken parts; `src/bench.rs` the screen for it; `src/runner.rs` the kinds of runner; `src/body.rs` legs, balance and muscles; `src/moves.rs` turning, stumbles and jukes; `src/grip.rs` hands; `src/fingers.rs` and each of their fingers;
  `src/flight.rs` the ball; `src/catch.rs` how it is caught; `src/rise.rs` getting up; `src/craft.rs` how receivers get open and what defenders do about it, and the flags; `src/temper.rs` what they are like after a play; `src/party.rs` how they celebrate a touchdown; `src/mind.rs` controls and the computer's players; `src/play.rs` the drills and their rules, `src/seven.rs` a match: plays, downs, clock, and what blockers, rushers and passers think; `src/kicks.rs` everything about kicks: who lines up where, the leg, the rules, and what everybody does meanwhile; `src/stage.rs` the clubs and the field with two of them; `src/lane.rs` measures how they run.
- `src/league/` the league and everything about it but its looks: `mod.rs` clubs, calendar, games, saves; `people.rs` pilots and what becomes of them; `staff.rs`; `market.rs` contracts, trades, free agency, the draft; `shape.rs` the rules of a league and its calendar, `founding.rs` how one is built by hand, `closet.rs` a club's uniforms and the rules of a game, `speech.rs` what is said on the night of the draft; `sim.rs` a game worked out; `book.rs` one written down while it is played; `press.rs`, `crowd.rs`, `talk.rs`, `notebook.rs` words; `fixture.rs` a league game on the real field, `live.rs` the clock that runs by itself and the games that are on, `restage.rs` a play out of the book, played until it ends the same way.
- `src/forge.rs` and `src/forge_sets.rs` build units from seven parts (`tools/gen_robots.py` is the same in Python: change both); `src/crew.rs` pilots (bodies, heads, hair, clothes), `mien.rs` and `faces.rs` what their faces do, `clay.rs` what all of that is shaped with, `logos.rs` and `canvas.rs` signs and drawings; `src/cast.rs` who is who on the field.
- `src/brand.rs` what clubs are called and show once somebody has changed that; `src/league/about.rs` their lore, history, records and the Hall of Fame; `src/league/squad.rs` the practice squad; `src/finder.rs` asks the system for a file
- `src/unit.rs` a unit as a model for small live pictures, painted on the processor; `src/decor.rs` the garage, the walls of the versus screen, the studio for uniforms; `src/aura.rs` who stands in the dark behind the menu; `src/stand.rs` makes all of it beside the window's own thread, `src/duel.rs` puts up the versus screen; `src/coats.rs` what each part of a unit can have of its own, and the skeletons; `src/shelf.rs` the small pictures of whatever can be chosen; `src/palette.rs` the colors.
- `src/ground.rs` how a club's field looks: the picture of it and the formula that paints it, one for all clubs; `src/yard.rs` the empty stadium behind `src/office/grounds.rs`, the page where it is changed; `src/steps.rs` what flies from under somebody's feet.
- `src/office/` the pages of a franchise (`home.rs` for the first one and quick games, `before.rs` before a game: the two teams, uniforms, rules, lineups, `bracket.rs` the playoffs, `who.rs` names and everything beside them, `room.rs` the draft room, `pages.rs`, `about.rs` for who a club is, `person.rs`, `bay.rs` for the garage behind it, `wardrobe.rs` for uniforms, `mixer.rs` the palette and its wheel, `shown.rs` things to choose from with a picture each, `setup.rs` for slots, new leagues and hirings), drawn with `pen.rs`; `night.rs` a league game while it is on.
- `src/bowl.rs` the stadium, its people and the grass (all of it only to look at: a match goes the same without it); `src/screens.rs` what its
  screens and the strip show; `src/light.rs` the light of day, dusk and night. The drawn look of builds up to 27 is still in every material (`cel`):
  `round: false` in `light.rs` brings it back on the field.
- `src/draft.rs` the scenes of a draft: its shots, who is in them and the words beside them; `acting.rs` how everybody moves in them, `actor.rs` a pilot's body that can, `sets.rs` the hall, the room to wait in and the homes.
- `src/recap.rs` shows such a play from two cameras, on a page (`src/office/again.rs`) or as a cutaway, on the real field (`src/stage.rs`, `bowl.rs`).
- `src/league/channels.rs` the channels, `src/league/report.rs` what a show is about and who says what; `src/newsroom.rs` the show, `src/studios.rs` the studios, `src/scoreboard.rs` the boards, `src/office/channels.rs` their pages; `src/office/trades.rs` the page for trades.
- `src/settings.rs` everything somebody can set for themselves, and its page; none of it touches the game itself. `MARGINS_SET=Quality=LOW,Rate=ON` sets some for one run.
- `src/ahead.rs` a play worked out without being played; `src/traffic.rs` how they get by each other; `src/pause.rs` the menu behind ESC; `src/marks.rs` shapes and letters of crests and logos, `src/office/maker.rs` the logo maker; `src/trace.rs` pictures into shapes;
  `src/desk.rs` and `src/offices.rs` staff and where they sit; `src/league/teams.rs` clubs nobody has seen before, `src/league/coaches.rs` what there is to say about staff.
- `plays/plays.txt` the plays and the playbooks that come with the game, a line each; `src/design.rs` what a drawn play is, how it is read and how it is played; `src/books.rs` which plays there are and who plays out of which book; `src/studio.rs` where plays are drawn, `src/chalk.rs` how they look on paper, `src/trying.rs` plays them out; `src/calls.rs` the cards before a snap.
- `src/cover.rs` what those who defend play; `src/bring.rs` how kicks go away and come back; `src/toss.rs` laterals, `src/punch.rs` a fist at the ball.
- `src/snap.rs` the ball from the center to the quarterback; `src/idle.rs` what everybody does while nothing happens, and how they stand at the line.
- `src/dash.rs` the one cockpit there is, `src/seat.rs` the pilot in it with both hands on the sticks, `src/cockpit.rs` the view out of it.
- `src/window.rs`, `menu.rs`, `load.rs`, `replay.rs`, `theater.rs`, `pads.rs`, `eye.rs`, `lens.rs`, `ui.rs`, `kit.rs` (typefaces, blocks, bands and the change from one screen to the next: everything is drawn with it), `figure.rs` (a robot as a small picture of its own parts), `sounds.rs` (two recordings that lie with the engine, in `sounds/margins`; without them it is quiet), `steps.rs` what a person sees, hears and holds.
- `scenes/field.ron` and `scenes/clubs/` are written by `tools/gen_field.py`: edit that. Kits come from `clubs/clubs.json`.
- `tools/gen_robots.py` the modular robot players: parts, poses, club paint, and the boxes and weights they play with. Who
  plays is `SQUAD` in `tools/gen_field.py`. It writes `scenes/robots.ron` and `robots/parts.json`; `robots/index.html` is an earlier page to swap parts on, with the pilots as they were until build 18 (needs a web server).
- Pilots: who sits in which robot is in `robots/crew.json` (by club: temper, body, build, skin, and who stands on the versus screen); the rest of
  their look is drawn from their club and number. Expression slots and each personality's set are in `robots/minds.json`.
- `fonts/` the typefaces, Anton, Krona One and IBM Plex Mono, each with its licence (SIL Open Font License).
