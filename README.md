# MARGINS

American football where a player is a range, not a number. Every trait has a ceiling and a floor, wanders between them,
and drives a body that is physics from head to foot. Made on the [RUSSET](https://github.com/wheredeyatdoew1/RUSSET-ENGINE)
engine.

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
| Cut, shake off a hand | right stick | arrows |
| Snap, dive with the ball | A | Space |
| Throw (tap: high, hold: hard) | A, X | 1, 2 |
| Stiff arm, dive at the runner | X | R |
| Spin out of a grip | B | Q |
| Wrap up, cover the ball | RB | E |
| Jump for the ball | Y | F |
| The other drill, the other side | View, LB | Tab, G |
| The AI plays your player, on or off | D-pad right | T, or the switch in the upper right corner |
| Again, help line, pause | D-pad up, D-pad down, Menu | Enter, H, Esc |
| Sound, full screen, quit (paused) | | M, F11, Backspace |

The tag beside your player shows the one trait that is asked for most. Its beam tips with how far the trait is from its
ceiling, and the wider the gap, the more it swings. After a play it shows their temper instead.
The player nearest to yours has the same tag.

Whoever has the ball at the end mostly just lets go of it. By temper they may throw it into the stand (showy, after a good
play) or at the head of whoever was in the way (hot), who won't like it.

After a play everyone lies there two to three seconds, by how hard they came down, gets up by themselves and shakes it
off. What they are like decides the rest: the hot ones push off whoever lies on them, and shove once they are up.

## Check

    cargo test --profile quick
    cargo run --profile quick -- trials --plays 1000             # tackles by themselves: how they end, no broken bodies
    cargo run --profile quick -- trials --plays 200 --drill 1    # passes
    cargo run --profile quick -- pile                            # fourteen in one heap: milliseconds a frame
    cargo run --profile quick -- film --drill 1 --at 100,160     # pictures without a window

The same seed and the same hands give the same game, bit for bit (`hash` in what `trials` prints).

## Where things are

- `src/traits.rs` the sixteen traits and how they wander; `src/body.rs` legs, balance and muscles; `src/grip.rs` hands;
  `src/flight.rs` the ball; `src/rise.rs` getting up; `src/temper.rs` what they are like after a play; `src/mind.rs` controls and the computer's players; `src/play.rs` the drills and their rules.
- `src/window.rs`, `pads.rs`, `eye.rs`, `ui.rs`, `letters.rs`, `chime.rs` what a person sees, hears and holds.
- `scenes/field.ron` is written by `tools/gen_field.py` (needs Pillow): edit that. Kits come from `clubs/clubs.json`.
- `tools/gen_robots.py` the modular robot players (a design, not in the game yet): parts, poses and club paint. It writes
  `scenes/robots.ron` and `robots/parts.json`; `robots/index.html` is the garage where parts are swapped (needs a web server).
- Pilots (design, not in the game yet): bodies in `robots/pilot.js`, the 16 drawn faces in `robots/face.js`, expression slots and each
  personality's set in `robots/minds.json`. `node tools/gen_pilots.js` writes `scenes/pilots.ron` and the face sheets for RUSSET.
