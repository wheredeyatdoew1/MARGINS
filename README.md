# MARGINS

American football where a player is a range, not a number. Every trait has a ceiling and a floor, wanders between them,
and drives a body that is physics from head to foot. Made on the [RUSSET](https://github.com/wheredeyatdoew1/RUSSET-ENGINE)
engine.

The players are robots, seven to a side, each of parts that hit, weigh and reach as they are drawn, and in each sits a
pilot.

What there is so far: a runner against a tackler, and a passer with two receivers against cover. Nothing is pulled into a
hand. A hand that touches takes hold with the strength it has, and whatever pulls harder gets away.

## Build

It is a project of the engine, so it lives inside the engine's folder and shares its build folder:

    git clone https://github.com/wheredeyatdoew1/RUSSET-ENGINE
    cd RUSSET-ENGINE
    git clone https://github.com/wheredeyatdoew1/MARGINS projects/MARGINS
    cd projects/MARGINS
    cargo run --release

A program that is handed on needs the `scenes` folder beside it.

## Hand on a build

`project.json` says what the program is, what goes with it (`pack`) and where builds are published. From the engine's folder:

    python3 tools/publish_project.py projects/MARGINS --exe PATH/margins.exe --note "What is new"

Russet Hub's PROJECTS page and `updater.exe` in the game's folder fetch it from there, with the game open or not.

## Play

| | Xbox | Keyboard |
|---|---|---|
| Run | left stick | W A S D |
| Sprint, churn through a tackle | right trigger | Shift |
| Juke left, juke right; spin out of a grip | right stick, B | Q, E (or the arrows) |
| Snap | A | Space |
| Throw (tap: high, hold: hard) | A, X | 1, 2 |
| Stiff arm | X | R |
| Tuck the ball, wrap up | RB | F |
| Dive | A with the ball, X at the runner | T |
| Jump for the ball | Y | Space |
| The other drill, the other side | View, LB | Tab, G |
| The AI plays your player, on or off | D-pad right | I, or the switch in the upper right corner |
| Again, help line, pause | D-pad up, D-pad down, Menu | Enter, H, Esc |
| Sound, full screen, quit (paused) | | M, F11, Backspace |

Beside your player floats a window with their pilot, live: what they feel shows, each in their own way. The tag next to it
shows the one trait that is asked for most. Its number is made of dots: the further the trait is from its ceiling and the
wider its gap, the worse they hold their places. After a play it shows the pilot's temper instead.
The player nearest to yours has the same, once they are close.

Whoever has the ball at the end mostly just lets go of it. By temper they may throw it into the stand (showy, after a good
play) or at the head of whoever was in the way (hot), who won't like it.

After a play everyone lies there two to three seconds, by how hard they came down, gets up by themselves and shakes it
off. What they are like decides the rest: the hot ones push off whoever lies on them, and shove once they are up.

## Check

    cargo test --profile quick
    cargo run --profile quick -- trials --plays 1000             # tackles by themselves: how they end, no broken bodies
    cargo run --profile quick -- trials --plays 200 --drill 1    # passes
    cargo run --profile quick -- pile                            # fourteen in one heap: milliseconds a frame
    cargo run --profile quick -- lane                            # one robot alone: how fast it starts, stops and cuts, what its feet do
    cargo run --profile quick -- turns                           # what agility makes of turns and jukes
    cargo run --profile quick -- stick --plays 140               # a stick thrown about: nobody falls over by themselves
    cargo run --profile quick -- film --drill 1 --at 100,160     # pictures without a window

The same seed and the same hands give the same game, bit for bit (`hash` in what `trials` prints).

## Where things are

- `src/traits.rs` the sixteen traits and how they wander; `src/body.rs` legs, balance and muscles; `src/moves.rs` turning, stumbles and jukes; `src/grip.rs` hands;
  `src/flight.rs` the ball; `src/rise.rs` getting up; `src/temper.rs` what they are like after a play; `src/mind.rs` controls and the computer's players; `src/play.rs` the drills and their rules; `src/lane.rs` measures how they run.
- `src/window.rs`, `pads.rs`, `eye.rs`, `ui.rs`, `letters.rs`, `chime.rs`, `steps.rs` what a person sees, hears and holds.
- `scenes/field.ron` is written by `tools/gen_field.py` (needs Pillow): edit that. Kits come from `clubs/clubs.json`.
- `tools/gen_robots.py` the modular robot players: parts, poses, club paint, and the boxes and weights they play with. Who
  plays is `SQUAD` in `tools/gen_field.py`. It writes `scenes/robots.ron` and `robots/parts.json`; `robots/index.html` is the garage where parts are swapped (needs a web server).
- Pilots: who sits in which robot is in `robots/crew.json` (looks, temper, faces of their own); `node tools/gen_crew.js` writes
  `scenes/crew/`, which `src/pilot.rs` shows in the windows. Bodies in `robots/pilot.js`, the 16 drawn faces in `robots/face.js`, expression slots and each
  personality's set in `robots/minds.json`. `node tools/gen_pilots.js` writes `scenes/pilots.ron` and the face sheets for RUSSET.
