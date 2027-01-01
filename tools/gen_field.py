"""Writes scenes/field.ron: the two teams, the ball and a marked field.
Edit and re-run (needs numpy and scipy, and a built russet for the model check).

The teams are the robots of tools/gen_robots.py, seven each (four more for eleven on eleven, and four on the bench), in club paint (scenes/tex/robots.png is
written there). +x is ahead, +z right, sizes in metres."""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HERE.parent.parent / "tools"))
import gen_refs  # noqa: E402
import gen_robots as robots  # noqa: E402
import grunge_lint  # noqa: E402

CLUBS = json.loads((HERE / "clubs/clubs.json").read_text())
CLUB = {c["id"]: c for c in CLUBS["clubs"]}
HOME = CLUB[CLUBS["test_match"][0]]


# Seven robots to a club: a number, a head and a line of parts, with whatever is swapped in. The first two of each are
# the heaviest and the lightest there is.
W = robots.whole
SQUAD = {
    "kites": [
        (72, W("slab", "block")), (11, W("blade", "crest")), (7, W("stock", "cage")), (24, W("curve", "swept")),
        (66, W("slab", "ram", legs="stock", feet="stock")), (18, W("curve", "hare", legs="blade", feet="blade")), (55, W("stock", "drum", shoulders="slab", arms="slab")),
    ],
    "herons": [
        (77, W("slab", "drum")), (18, W("blade", "visor")), (5, W("curve", "visor", shoulders="stock")), (22, W("curve", "crest")),
        (60, W("slab", "cage", arms="stock", legs="stock")), (83, W("blade", "swept", core="curve")), (44, W("stock", "visor", legs="curve", feet="curve")),
    ],
    "moths": [
        (70, W("slab", "ram")), (13, W("blade", "swept")), (31, W("stock", "drum", arms="slab")), (20, W("curve", "drum")),
        (63, W("slab", "drum", hips="stock", legs="stock")), (88, W("curve", "visor", arms="blade", legs="blade")), (52, W("stock", "swept", core="slab")),
    ],
    "hares": [
        (75, W("slab", "cage")), (14, W("blade", "hare", hips="curve")), (10, W("stock", "hare")), (27, W("curve", "hare")),
        (64, W("slab", "hare", shoulders="stock")), (81, W("blade", "hare", shoulders="curve")), (50, W("stock", "ram", legs="slab", feet="slab")),
    ],
    "mantas": [
        (79, W("slab", "swept")), (15, W("blade", "crest")), (9, W("curve", "swept", shoulders="stock")), (28, W("curve", "visor")),
        (67, W("slab", "block", legs="stock", feet="stock")), (84, W("blade", "swept")), (56, W("stock", "swept", shoulders="slab", arms="slab")),
    ],
    "lanterns": [
        (71, W("slab", "block")), (17, W("blade", "drum")), (8, W("stock", "cage", legs="curve")), (33, W("curve", "cage")),
        (55, W("slab", "cage", legs="stock", feet="stock", hips="stock")), (87, W("curve", "drum", legs="blade")), (48, W("stock", "block", core="slab")),
    ],
    "salamanders": [
        (74, W("slab", "block")), (80, W("blade", "hare")), (9, W("stock", "ram")), (3, W("curve", "visor")),
        (90, W("stock", "cage", core="slab", shoulders="slab")), (21, W("blade", "crest", core="curve", hips="curve")), (34, W("stock", "drum", legs="blade", feet="curve")),
    ],
    "yaks": [
        (76, W("slab", "ram")), (19, W("blade", "crest")), (12, W("stock", "ram", shoulders="slab")), (30, W("curve", "cage")),
        (68, W("slab", "ram", legs="stock")), (86, W("curve", "swept", feet="blade")), (54, W("stock", "block", legs="slab", feet="slab")),
    ],
}


# Four more to a club for eleven on eleven: three for the line and one who blocks and catches.
MORE = {
    "kites": [(78, W("slab", "cage")), (64, W("slab", "drum", arms="stock")), (59, W("stock", "block", core="slab", shoulders="slab", hips="slab")), (85, W("stock", "swept", legs="curve", feet="curve"))],
    "herons": [(71, W("slab", "block")), (65, W("slab", "visor", legs="stock", feet="stock")), (56, W("stock", "crest", core="slab", arms="slab")), (87, W("stock", "swept", shoulders="curve"))],
    "moths": [(76, W("slab", "swept", feet="stock")), (67, W("slab", "block", arms="stock")), (58, W("stock", "ram", shoulders="slab", hips="slab")), (82, W("stock", "visor", arms="curve"))],
    "hares": [(79, W("slab", "hare", legs="stock")), (68, W("slab", "hare", arms="stock", feet="stock")), (57, W("stock", "hare", core="slab", shoulders="slab")), (86, W("stock", "hare", legs="blade", feet="blade"))],
    "mantas": [(74, W("slab", "crest")), (62, W("slab", "ram", hips="stock")), (53, W("stock", "visor", core="slab", arms="slab")), (89, W("stock", "crest", legs="curve"))],
    "lanterns": [(77, W("slab", "drum")), (63, W("slab", "swept", shoulders="stock")), (52, W("stock", "cage", core="slab", hips="slab")), (81, W("stock", "drum", shoulders="curve", arms="curve"))],
    "salamanders": [(70, W("slab", "ram")), (66, W("slab", "visor", legs="stock")), (51, W("stock", "drum", shoulders="slab", arms="slab")), (88, W("stock", "swept", core="curve"))],
    "yaks": [(73, W("slab", "block", shoulders="stock")), (61, W("slab", "cage", arms="stock")), (50, W("stock", "ram", core="slab", hips="slab")), (84, W("stock", "crest", arms="curve", legs="curve"))],
}


# And four who sit on the bench, for either: one for the line, one who runs, one who throws, one who catches.
BENCH = {
    "kites": [(71, W("slab", "swept", shoulders="stock", feet="stock")), (27, W("curve", "swept", shoulders="stock", arms="stock")), (9, W("stock", "crest", core="curve")), (84, W("curve", "cage", legs="blade", feet="blade", arms="blade"))],
    "herons": [(64, W("slab", "drum", arms="stock")), (45, W("curve", "crest", legs="stock")), (1, W("curve", "ram", core="stock", arms="stock")), (84, W("blade", "visor", core="curve", shoulders="curve"))],
    "moths": [(68, W("slab", "visor", shoulders="stock", feet="stock")), (35, W("curve", "swept", legs="stock")), (19, W("stock", "ram", shoulders="blade")), (81, W("curve", "block", legs="blade", feet="blade", arms="blade"))],
    "hares": [(71, W("slab", "hare", arms="stock")), (35, W("curve", "hare", legs="stock")), (11, W("stock", "hare", shoulders="blade")), (87, W("blade", "hare", legs="curve"))],
    "mantas": [(65, W("slab", "drum", arms="stock")), (34, W("curve", "visor", legs="stock")), (16, W("stock", "visor", shoulders="blade")), (81, W("blade", "swept", legs="curve"))],
    "lanterns": [(67, W("stock", "block", core="slab", legs="slab", feet="slab")), (21, W("curve", "swept", shoulders="stock", arms="stock")), (11, W("curve", "drum", core="stock", arms="stock")), (83, W("blade", "cage", legs="curve"))],
    "salamanders": [(77, W("slab", "crest", shoulders="stock", feet="stock")), (40, W("curve", "block", shoulders="stock", arms="stock")), (2, W("stock", "visor", core="curve")), (84, W("blade", "crest", legs="curve"))],
    "yaks": [(67, W("slab", "ram", arms="stock")), (40, W("stock", "cage", legs="curve", feet="curve")), (2, W("stock", "swept", shoulders="blade")), (87, W("blade", "cage", legs="curve"))],
}


def team(club, side, who=SQUAD):
    """The robots of a club as that side: what their parts are called, and what they are. (Everybody wears their home
    kit: those can be told apart.)"""
    return [("%s_%s_%d" % (side, club, n), robots.robot(club, n, **spec)) for n, spec in who[club]]


MATCH = CLUBS["test_match"]
TEAMS = team(MATCH[0], "home") + team(MATCH[1], "away")


YARD = 0.9144
LONG, WIDE = 60 * YARD, 26.665 * YARD  # half the field, end zones and all


def football():
    """What the hands hold is the plain ball; what one sees is on it: a body with pointed ends, and its laces."""
    def wide(x):
        return 0.086 * max(1.0 - (x / 0.1505) ** 2, 0.0) ** 0.76
    xs = [0.1505 * k / 14 for k in range(-13, 14)]
    turned = [(0.0, -0.1505), (0.0042, -0.1495)] + [(wide(x), x) for x in xs] + [(0.0042, 0.1495), (0.0, 0.1505)]
    out = ['(ball: (0.145, 0.086, 0.086), material: "leather", render: false)',
           '(lathe: [%s], axis: "x", sides: 40, smooth: true, collide: false, material: "leather")' % ", ".join("(%.4f, %.4f)" % q for q in turned)]
    lace = lambda r, path: '(tube: %.4f, path: [%s], sides: 7, collide: false, smooth: true, material: "lace")' % (r, ", ".join("(%.4f, %.4f, %.4f)" % q for q in path))
    out.append(lace(0.0021, [(x, wide(x) + 0.0006, 0.0) for x in (-0.054, -0.036, -0.018, 0.0, 0.018, 0.036, 0.054)]))
    for k in range(8):
        x = -0.042 + 0.012 * k
        r = wide(x) + 0.0016
        out.append(lace(0.0026, [(x, (r * r - z * z) ** 0.5 - (0.0030 if abs(z) > 0.017 else 0.0), z) for z in (-0.0185, -0.0155, -0.008, 0.0, 0.008, 0.0155, 0.0185)]))
    return '        (name: "ball", pieces: [%s]),\n' % (",\n            ".join(out))


def marks():
    """The lines, as thin plates that nothing touches."""
    out = []

    def plate(x, z, hx, hz, color="#ffffff"):
        out.append('(box: (%.3f, 0.004, %.3f), at: (%.3f, 0.004, %.3f), collide: false, material: "chalk"),' % (hx, hz, x, z))

    for s in (1, -1):
        plate(0, s * (WIDE + 0.9), LONG + 1.8, 0.9)
        plate(s * (LONG + 0.9), 0, 0.9, WIDE)
    for y in range(-50, 51, 5):
        plate(y * YARD, 0, 0.10 if abs(y) == 50 else 0.05, WIDE)
    for y in range(-49, 50):
        if y % 5:
            for z in (-WIDE + 0.45, -2.82, 2.82, WIDE - 0.45):
                plate(y * YARD, z, 0.05, 0.30)
    return "\n            ".join(out)


def materials(men):
    return "\n        ".join(robots.material(n, r["k"], r["club"], r["number"], r["away"]) for n, r in men)


def parts(men):
    return "\n".join(robots.player(n, r) for n, r in men)


def scene():
    mats = "// (robots)\n        " + materials(TEAMS) + "\n        // (all)"
    ref_mats, ref_parts = gen_refs.text()
    band = "step(0.5, fract(p.x / %.4f))" % (10 * YARD)
    # (src/bowl.rs grows its blades in the same greens, and src/stage.rs changes the end zones.)
    # Between the blades: crumb and old thatch, dark. Farther off, where they are too small to see, what they look like from there.
    turf = "mix(mix(#26331c, #3d3a27, fbm(p * vec3<f32>(60.0, 1.0, 60.0), 3)), (0.92 + 0.16 * noise(p * vec3<f32>(0.9, 1.0, 0.5))) * (0.80 + 0.40 * fbm(p * vec3<f32>(34.0, 1.0, 34.0), 3)) * mix(vec3<f32>(1.0), vec3<f32>(0.80, 0.80, 0.80), zone) * mix(mix(#4b8b33, #3c782c, %s), @%s, smoothstep(%.3f, %.3f, abs(p.x)) * step(abs(p.z), %.3f) * step(abs(p.x), %.3f)), max(1.0 - grown(w), 0.55))" % (band, HOME["turf"]["endzone"], 50 * YARD, 50 * YARD + 0.05, WIDE, LONG)
    zone = "step(%.3f, abs(p.x)) * step(abs(p.z), %.3f) * step(abs(p.x), %.3f)" % (50 * YARD, WIDE, LONG)
    posts = []
    for s in (1, -1):
        x = s * (LONG + 0.4)
        for name, at, half in (("stem", (x + s * 1.2, 1.5, 0), (0.09, 1.5, 0.09)), ("arm", (x + s * 0.6, 3.05, 0), (0.7, 0.07, 0.07)), ("bar", (x, 3.05, 0), (0.07, 0.07, 2.82)), ("left", (x, 6.1, -2.82), (0.05, 3.05, 0.05)), ("right", (x, 6.1, 2.82), (0.05, 3.05, 0.05))):
            posts.append('(components: {"Name": "%s_%s", "Transform": (pos: (%.3f, %.3f, %.3f)), "Shape": (box: (%.3f, %.3f, %.3f)), "RigidBody": (mass: 0), "Material": (color: (1.0, 0.86, 0.45), shader: "post")}),' % (name, "east" if s > 0 else "west", *at, *half))
    return """// Two teams, a ball and a field to run, hit, throw and catch on.
// Generated by tools/gen_field.py: edit that.
(
    name: "field",
    fixed_hz: 120, frame_hz: 60, max_substeps: 4,
    gravity: Some((0, -9.81, 0)),
    rigid: Some((later: 0.1)),
    systems: (fixed: ["margins", "rigid"], update: ["fx"]),
    look: Some((sun: (dir: (-0.46, 0.70, 0.40)), sky: (zenith: (0.07, 0.30, 0.85), horizon: (0.27, 0.62, 0.98), clouds: 0.35), shadows: (ao: 0), ink: (wide: 0.006, most: 5, color: (0.07, 0.05, 0.12)))),
    fx: Some((wind: (dir: (1.0, 0.0, 0.3), speed: 0.8))),
    sound: Some((wild: Some(0.3), crowd: Some(0.25))),
    materials: [
        %s
        (name: "turf", vars: [("zone", "%s")], color: "%s", spec: "0.0", gloss: "-1", cel: Some((shade: "lit * #b3b4e0", ink: "0"))),
        (name: "chalk", color: "#fffdf6", cel: Some((shade: "lit * #c3c0e6", ink: "0"))),
        (name: "mark", color: "base", cel: Some((shade: "lit * #c3c0e6", ink: "0"))),
        (name: "post", color: "base", cel: Some((shade: "lit * #c7a9d6", ink: "31"))),
        (name: "concrete", color: "base", spec: "0.15", gloss: "9"),
        (name: "seats", color: "base", spec: "0.25", gloss: "18"),
        (name: "people", airy: true, color: "base", spec: "0.12", gloss: "8"),
        (name: "steel", color: "base", spec: "0.9", gloss: "34"),
        (name: "pane", vars: [("bar", "step(0.06, fract((w.x + w.z) / 1.6)) * step(0.10, fract(w.y / 1.7))"), ("lit", "step(0.35, hash3(floor(vec3<f32>(w.x / 4.8, w.y / 1.7, w.z / 4.8) + 40.0)))")],
         color: "mix(#20242c, mix(#1a2430, #ffcf8a, lit * dark), bar)", spec: "1.6", gloss: "90", glow: "0.55 * bar * lit * dark"),
        (name: "town", vars: [("wall", "step(abs(n.y), 0.5)"), ("bar", "wall * step(0.30, fract((w.x * abs(n.z) + w.z * abs(n.x)) / 3.4)) * step(0.42, fract(w.y / 3.6))"), ("lit", "step(0.62, hash3(floor(vec3<f32>((w.x * abs(n.z) + w.z * abs(n.x)) / 3.4, w.y / 3.6, w.x * 0.02 + w.z * 0.03) + 40.0)))")],
         color: "mix(base, mix(#2a3444, #ffcf8a, lit * dark), bar)", spec: "0.3", gloss: "20", glow: "0.8 * bar * lit * dark"),
        (name: "ribbon", color: "live(3.0, vec2<f32>((round(base.r * 255.0) * 256.0 + round(base.g * 255.0)) / 65535.0 + p.x / 109.53346, p.y / 1.9 + 0.5))", spec: "0.0", glow: "0.55 + 0.25 * dark"),
        (name: "screen", vars: [("front", "step(0.5, n.z)")], color: "mix(#14161b, pow(live(round(base.r * 10.0), vec2<f32>(p.x / 24.0, p.y / 13.5) + 0.5), vec3<f32>(1.25)), front)", spec: "0.0", glow: "front * (0.42 + 0.16 * dark)"),
        (name: "canvas", color: "base * (0.94 + 0.06 * noise(p * vec3<f32>(9.0, 3.0, 9.0)))", spec: "0.10", gloss: "8"),
        (name: "works", color: "base", spec: "0.0", glow: "(9.0 + 16.0 * smoothstep(1.6, 0.2, abs(p.x))) * max(base.r, max(base.g, base.b))"),
        (name: "lamp", color: "mix(#c9ced6, #f4f8ff, dark)", spec: "0.5", glow: "14.0 * dark"),
        (name: "leather", vars: [("grain", "cells(p * 430.0)"), ("seam", "smoothstep(0.0021, 0.0007, min(abs(p.y), abs(p.z)))"), ("band", "step(0.0, p.y) * smoothstep(0.0912, 0.0918, abs(p.x)) * smoothstep(0.1062, 0.1056, abs(p.x))")],
         color: "mix(#aa552c * (0.80 + 0.26 * grain) * (0.86 + 0.26 * fbm(p * 22.0, 3)), #f3ede0 * (0.90 + 0.10 * grain), band) * (1.0 - 0.62 * seam)", spec: "0.30", gloss: "11", bump: "0.00016 * grain - 0.0007 * seam", cel: Some((shade: "lit * #a9a4d4", ink: "41", round: 0.05))),
        (name: "lace", color: "#f6f1e6 * (0.90 + 0.10 * noise(p * 900.0))", spec: "0.10", gloss: "8", cel: Some((shade: "#b9a9cf", ink: "41"))),
        %s
    ],
    parts: [
%s
%s        (name: "lines", loose: true, pieces: [
            %s
        ]),
%s
    ],
    spawn: [
        (components: {"Name": "camera", "Transform": (pos: (-9, 3.2, 0)), "Camera": (target: (0, 1.2, 0), fov_y_deg: 52)}),
        (components: {"Name": "game", "Pad": (), "Play": ()}),
        (components: {"Name": "turf", "Transform": (pos: (0, -0.5, 0)), "Shape": (box: (90, 0.5, 60)), "RigidBody": (mass: 0, friction: 0.9), "Material": (color: (0.65, 0.85, 0.6), shader: "turf")}),
        (components: {"Name": "lines", "Transform": (), "Shape": (part: "lines")}),
        (components: {"Name": "line_ball", "Transform": (pos: (0, -1, 0)), "Shape": (box: (0.07, 0.005, 24.30)), "Material": (color: (0.33, 0.62, 1.0), shader: "mark")}),
        (components: {"Name": "line_first", "Transform": (pos: (0, -1, 0)), "Shape": (box: (0.07, 0.005, 24.30)), "Material": (color: (1.0, 0.72, 0.10), shader: "mark")}),
        %s
    ],
)
""" % (mats, zone, turf, ref_mats, "        // (robots)\n" + parts(TEAMS) + "\n        // (all)", football(), marks(), ref_parts, "\n        ".join(posts))


if __name__ == "__main__":
    out = HERE / "scenes" / "field.ron"
    text = scene()
    # (The engine's own tool doesn't know the game's system and components.)
    plain = HERE / "scenes" / "check.ron"
    plain.write_text(text.replace('"margins", ', "").replace(', "Pad": (), "Play": ()', ""))
    try:
        grunge_lint.check(plain)
        text = plain.read_text().replace('fixed: ["rigid"]', 'fixed: ["margins", "rigid"]').replace('"Name": "game"', '"Name": "game", "Pad": (), "Play": ()')
    finally:
        plain.unlink()
    out.write_text(text)
    # What a match between two other clubs has in place of it (src/stage.rs).
    folder = HERE / "scenes" / "clubs"
    folder.mkdir(exist_ok=True)
    # (Who they are, for the game itself: src/forge.rs builds the same robots.)
    who = {c: [dict(number=n, **m) for g in (SQUAD, MORE, BENCH) for n, m in g[c]] for c in SQUAD}
    (HERE / "robots/squads.json").write_text("{\n" + ",\n".join('  "%s": [\n%s\n  ]' % (c, ",\n".join("    " + json.dumps(m) for m in v)) for c, v in who.items()) + "\n}\n")
    for club in SQUAD:
        men = team(club, "SIDE")
        text = ["== turf " + CLUB[club]["turf"]["endzone"], "== materials", materials(men), "== parts", parts(men)]
        (folder / (club + ".ron")).write_text("\n".join(text) + "\n")
        men = team(club, "SIDE", MORE)
        (folder / (club + "_more.ron")).write_text("\n".join(["== materials", materials(men), "== parts", parts(men)]) + "\n")
        men = team(club, "SIDE", BENCH)
        (folder / (club + "_bench.ron")).write_text("\n".join(["== materials", materials(men), "== parts", parts(men)]) + "\n")
