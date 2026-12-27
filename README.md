# MARGINS

American football where a player is a range, not a number. Every trait has a ceiling and a floor, wanders between them,
and drives a body that is physics from head to foot. Made on the [RUSSET](https://github.com/wheredeyatdoew1/RUSSET-ENGINE)
engine.

The players are robots, seven or eleven to a side, each of parts that hit, weigh and reach as they are drawn, and in each sits a
pilot.

What there is so far: seven against seven and eleven against eleven between any two of eight clubs, by the rules (four downs, four quarters of five
minutes, two time outs each; no kicks yet), and two drills: a runner against a tackler, and a passer with two receivers
against cover. Nothing is pulled into a hand. A hand that touches takes hold with the strength it has, and whatever pulls harder gets away.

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

    python3 tools/publish_project.py projects/MARGINS --exe PATH/margins.exe --note "What is new"

Russet Hub's PROJECTS page and `updater.exe` in the game's folder fetch it from there, with the game open or not.

## Play

It opens with the menu. 7 ON 7 and 11 ON 11 lead to the versus screen: A and D (or the left stick) change your club, the left and right
arrows (or the right stick) the other's, and so do the arrows on the screen. SPACE kicks off, ESC goes back.

You are one of your own at a time: the passer, then whoever has the ball or is meant to get it; on defence whoever you
switch to. The computer plays everybody else, and yours too if you let it (I).

The mouse turns the view and your player tries to look where you look, as quickly as their feet let them; while they go for
a tackle they look at whoever they go for. C goes through the cameras: behind, broadcast, sideline, first person.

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
| Throw (tap: a bullet, hold: a lob) | A, X, Y, B; RB to the fifth, eleven a side | 1, 2, 3, 4; 5 |
| Keep the ball instead of handing it over, on a run | LB | Space |
| Stiff arm (at the nearest tackler, with the free hand) | X | right click, R |
| Tuck the ball with both hands; wrap up, or a hand on a pass | RB | F |
| Dive, the way you run or look | A with the ball, X without | T |
| Hurdle, with the ball | Y | Space |
| Jump for the ball | Y | Space |
| Another player, on defence or while the ball is in the air | LB | Tab |
| Time out, while the clock runs after a play | D-pad left | O |
| Practice drills and back, the other side of a drill | View, LB | P, G |
| The AI plays your player, on or off | D-pad right | I, or the switch in the upper right corner |
| Again, help line, pause | D-pad up, D-pad down, Menu | Enter, H, Esc |
| Sound, full screen, back to the menu (paused) | | M, F11, Backspace |

Eleven a side adds the ground game: four formations and eighteen plays, runs, passes, fakes and those where it is decided on
the way (RPO, ZONE READ). On a run the passer hands the ball over by himself and you go with the runner; before that
you can keep it, and on an RPO throw it. The line on the grass is the way the runner is meant to go; where the gap really
is, is up to those who block and those who get off their blocks.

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

## Rules

A pass is over the moment it touches the ground. A fumble, or a ball thrown or dropped backwards, stays live until somebody
has it. There is one penalty, pass interference: a defender who hits the receiver before the ball is there gives the offence
the spot and a first down; a receiver who pushes off for it costs ten yards. How often it happens is up to intelligence.

Beside your player floats a window with their pilot, live: what they feel shows, each in their own way. The tag next to it
shows the one trait that is asked for most. Its number is made of dots: the further the trait is from its ceiling and the
wider its gap, the worse they hold their places. After a play it shows the pilot's temper instead.
So has whoever has the ball, and whichever opponent is nearest to them, once they are close. Nobody else.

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

Passes are caught in three ways, judged from how the ball flies: with both hands in front of it, against the body, or with one
hand. Better hands judge it better. A ball that is knocked off its way tumbles, is hard to hold for anybody, and has to be
found again first.

## What they see

Everybody has a cone in front of their eyes, as wide as their awareness is at the moment: about 48 degrees across for the
worst, 120 for the best. They know what is in it. Whoever isn't is, for them, where they were last seen, or would be by now,
and nobody is told that the ball was thrown or handed over: they see it, or they see somebody look up for it.

- A passer looks at one receiver after the other and throws only to somebody he has just seen. TUP lets him feel who comes from behind.
- Receivers look for the ball out of their last break. With their back to it they glance over the shoulder: briefly if they
  are aware, longer and a little slower if they aren't.
- Those who cover watch their man or the passer, not both. On a run they go by what the blockers in front of them do and by
  where they last saw the ball, so a fake works on whoever saw only the fake.
- Before a break a receiver may give away where he is going (ROUTE RUNNING); whether the one who covers him reads it, and
  reads it right, is up to COVERAGE. The wrong way costs him steps.
- Whoever runs with the ball finds holes by VISION, not awareness, and so does their cone. What they do about them is up to
  their style (patient, downhill or bouncer, by what they are best at) and to INTELLIGENCE.

While you play somebody you see through their eyes. Your cone lies on the grass in white, that of whoever has the ball in amber.
Whoever is outside yours is a broken picture without a team, a label or a button to throw to, cut right at the edge, and so is
the ball. As the passer you can throw only to somebody you see; without the mouse or right stick your head turns to whoever you
ask for. Replays, and plays where the computer plays for you, show everybody.

## Check

    cargo test --profile quick
    cargo run --profile quick -- trials --plays 1000             # tackles by themselves: how they end, no broken bodies
    cargo run --profile quick -- trials --plays 200 --drill 1    # passes
    cargo run --profile quick -- trials --plays 60 --drill 4 --tell 1   # a match by itself, every play in a line
    cargo run --profile quick -- trials --plays 20 --drill 9 --tell 1   # the same with eleven a side
    cargo run --profile quick -- pile                            # fourteen in one heap: milliseconds a frame
    cargo run --profile quick -- lane                            # one robot alone: how fast it starts, stops and cuts, what its feet do
    cargo run --profile quick -- turns                           # what agility makes of turns and jukes
    cargo run --profile quick -- hurdles                         # and of hurdles: how high, and whether it lands on its feet
    cargo run --profile quick -- stick --plays 140               # a stick thrown about: nobody falls over by themselves
    cargo run --profile quick -- film --drill 1 --at 100,160     # pictures without a window (--clubs 2,5: who plays; --cam 1: broadcast, 2: sideline, 3: first person; --on 1: one player from near by; --theater 1)
    cargo run --profile quick -- front --at 150,330              # and of the menu and the versus screen

The same seed and the same hands give the same game, bit for bit (`hash` in what `trials` prints).

## Where things are

- `src/traits.rs` the twenty traits and how they wander; `src/sight.rs` what everybody sees, remembers and takes the field for, and the cones; `src/runner.rs` the kinds of runner; `src/body.rs` legs, balance and muscles; `src/moves.rs` turning, stumbles and jukes; `src/grip.rs` hands; `src/fingers.rs` and each of their fingers;
  `src/flight.rs` the ball; `src/catch.rs` how it is caught; `src/rise.rs` getting up; `src/craft.rs` how receivers get open and what defenders do about it, and the flags; `src/temper.rs` what they are like after a play; `src/mind.rs` controls and the computer's players; `src/play.rs` the drills and their rules, `src/seven.rs` a match: plays, downs, clock, and what blockers, rushers and passers think; `src/stage.rs` the clubs and the field with two of them; `src/lane.rs` measures how they run.
- `src/window.rs`, `menu.rs`, `load.rs`, `replay.rs`, `theater.rs`, `pads.rs`, `eye.rs`, `lens.rs`, `ui.rs`, `letters.rs`, `chime.rs`, `steps.rs` what a person sees, hears and holds.
- `scenes/field.ron` and `scenes/clubs/` are written by `tools/gen_field.py`, `scenes/versus.ron` by `tools/gen_versus.py`: edit those. Kits come from `clubs/clubs.json`.
- `tools/gen_robots.py` the modular robot players: parts, poses, club paint, and the boxes and weights they play with. Who
  plays is `SQUAD` in `tools/gen_field.py`. It writes `scenes/robots.ron` and `robots/parts.json`; `robots/index.html` is the garage where parts are swapped (needs a web server).
- Pilots: who sits in which robot is in `robots/crew.json` (by club: looks, temper, faces of their own, and who stands on the versus screen); `node tools/gen_crew.js` writes
  `scenes/crew/`, which `src/pilot.rs` shows in the windows. Bodies in `robots/pilot.js`, the 16 drawn faces in `robots/face.js`, expression slots and each
  personality's set in `robots/minds.json`. `node tools/gen_pilots.js` writes `scenes/pilots.ron` and the face sheets for RUSSET.
