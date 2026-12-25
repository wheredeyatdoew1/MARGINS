"""Writes scenes/field.ron and the faces in scenes/tex: the two teams, the ball and a marked field.
Edit and re-run (needs Pillow, and a built russet for the model check).

The figures are RUSSET's drawn football player (tools/gen_toon.py there) in our colours: a woman and a
man for each team, with hands of their own so that they can take hold of things. +x is ahead,
+z right, sizes in metres."""
import copy
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HERE.parent.parent / "tools"))
import gen_toon as toon  # noqa: E402
import grunge_lint  # noqa: E402
import toon_faces  # noqa: E402

DIGITS = {
    "0": [(-34, 74), (34, 74), (34, -74), (-34, -74), (-34, 74)], "1": [(-20, 52), (6, 74), (6, -74)],
    "2": [(-34, 74), (34, 74), (34, 8), (-34, -6), (-34, -74), (34, -74)], "4": [(20, -74), (20, 74), (-36, -24), (40, -24)],
    "7": [(-34, 74), (36, 74), (36, 40), (-4, -74)], "8": [(-34, 74), (34, 74), (34, -74), (-34, -74), (-34, 74), (-34, 4), (34, 4)],
}


def tone(c, k, to=(74, 58, 110)):
    """A colour's shadow: towards violet, as in the drawings."""
    c = c.lstrip("#")
    rgb = [int(c[i:i + 2], 16) for i in (0, 2, 4)]
    return "#%02x%02x%02x" % tuple(round(a + (b - a) * k) for a, b in zip(rgb, to))


def rgba(c):
    return (*(int(c[i:i + 2], 16) for i in (1, 3, 5)), 255)


def athlete(name, woman, kit, skin, number):
    f = copy.deepcopy(toon.PLAYER)
    colours = dict(skin=skin, top=kit["jersey"], trim=kit["trim"], low=kit["pants"], shoe=kit["shoes"], sole="#ffffff", hair=kit["helmet"], hair_low=kit["helmet"], sock=kit["socks"], glove=kit["gloves"], shine="#ffffff")
    for k, c in colours.items():
        f[k] = c
        f[k + "_dark"] = tone(c, 0.36)
    f["shine"] = "#ffffff"
    f.update(digits=kit["number"], edge=kit["number_outline"], sheet_of=name, number=number, woman=woman, mass=70 if woman else 96)
    if woman:
        # Not as tall, slimmer above and at the waist, the hips as wide.
        k, w, hip = 0.925, 0.86, 0.95
        for key in ("tall", "hip", "knee", "ankle", "waist", "chest", "neck", "chin", "arm", "fore"):
            f[key] *= k
        f["shoulder"] = (0.0, f["shoulder"][1] * k, f["shoulder"][2] * w)
        f["pelvis"] = [(y * k, a * hip, b * hip, z * hip) for y, a, b, z in f["pelvis"]]
        f["top_rings"] = [(y * k, a * w, b * w, z * w) for y, a, b, z in f["top_rings"]]
        f["waist_r"] = tuple(x * w for x in f["waist_r"])
        f["neck_r"] = tuple(x * w for x in f["neck_r"])
        f["leg_low"] = (f["leg_low"][0] * k, *(x * hip for x in f["leg_low"][1:]))
        f["sleeve"] = tuple(x * w for x in f["sleeve"])
        for key in ("arm_r", "thigh", "knee_r", "ankle_r", "hand"):
            f[key] = tuple(x * 0.9 for x in f[key])
        f["hip_z"] *= 0.95
    return f


CLUBS = json.loads((HERE / "clubs/clubs.json").read_text())
CLUB = {c["id"]: c for c in CLUBS["clubs"]}
HOME, AWAY = (CLUB[i] for i in CLUBS["test_match"])
KIT, OTHER = HOME["kits"]["home"], AWAY["kits"]["away"]
TEAMS = [
    athlete("home_m", False, KIT, "#c98a66", "7"), athlete("home_w", True, KIT, "#f3cdb4", "12"),
    athlete("away_m", False, OTHER, "#e6b592", "4"), athlete("away_w", True, OTHER, "#9a6a50", "28"),
]


def limbs(f):
    """What each is to physics: capsules along its bones, hands and feet by themselves."""
    p = lambda v: "(%s)" % ", ".join("%.4f" % x for x in v)  # noqa: E731
    out = []

    def limb(bone, a, b, wide, share, **more):
        out.append('(bone: "%s", from: Some(%s), to: %s, wide: %.4f, share: %.4f%s)' % (bone, p(a), p(b), wide, share, "".join(", %s: %s" % x for x in more.items())))

    slim = 0.88 if f["woman"] else 1.0
    limb("pelvis", (0, f["hip"] - 0.085, 0), (0, f["waist"] + 0.07, 0), 0.128 * (0.95 if f["woman"] else 1), 0.22)
    limb("chest", (0, f["waist"] + 0.01, 0), (0, f["neck"], 0), 0.158 * slim, 0.27, swing=34, twist=32, rub=5)
    limb("head", (0.0, f["chin"] - 0.03, 0), (0.0, f["chin"] + 0.36, 0), 0.155, 0.065, swing=38, twist=50, rub=2)
    sx, sy, sz = f["shoulder"]
    for side, s in (("r", 1), ("l", -1)):
        way = toon.unit((0, -1, s))
        at = lambda t: tuple(a + t * w for a, w in zip((sx, sy, s * sz), way))  # noqa: E731
        L, F = f["arm"], f["fore"]
        limb("arm_" + side, at(0), at(L), 0.056 * slim, 0.030, cone="Some((0.62, -0.30, %.2f))" % (0.72 * s), swing=108, twist=80, rub=1.2)
        limb("fore_" + side, at(L), at(L + F), 0.044 * slim, 0.020, hinge="Some((0, %.5f, %.5f))" % (0.70711 * s, 0.70711), least=-4, most=148, rub=0.6, apart="true")
        limb("hand_" + side, at(L + F), at(L + F + 0.155), 0.047 * slim, 0.0085, swing=62, twist=30, rub=0.2, apart="true")
        z, fz = s * f["hip_z"], s * (f["hip_z"] + 0.012)
        limb("thigh_" + side, (0, f["hip"], z), (0, f["knee"], fz), 0.082 * slim, 0.125, cone="Some((0.62, -0.77, %.2f))" % (0.12 * s), swing=74, twist=34, rub=3)
        limb("shin_" + side, (0, f["knee"], fz), (0, f["ankle"], fz), 0.056 * slim, 0.045, hinge="Some((0, 0, -1))", least=-2, most=145, rub=1.5, apart="true")
        k = f["tall"] / 1.70
        limb("foot_" + side, (-0.095 * k, 0.040, fz), (0.185 * k, 0.040, fz), 0.040, 0.015, swing=42, twist=22, rub=0.8, apart="true", sole="0.05")
    return 'doll: Some((mass: %d, grip: (0, %.3f, 0), rise: ("calm", "calm"), limbs: [%s])),' % (f["mass"], f["neck"], ", ".join(out))


FACES = [("calm", "open", "flat"), ("run", "keen", "smirk"), ("strain", "strain", "grit"), ("glad", "glad", "laugh"), ("ouch", "strain", "wavy"), ("shout", "cross", "shout"), ("wide", "wide", "oh"), ("down", "dizzy", "wavy")]


def part(f):
    body, hair, bones = toon.figure(f)
    if f["woman"]:
        # A tail of hair out of the back of the helmet.
        c, r = f["chin"], toon.rings
        tail = r([toon.level(c + 0.115, -0.235, -0.150, 0.045), toon.level(c + 0.020, -0.285, -0.185, 0.056), toon.level(c - 0.110, -0.275, -0.190, 0.044), toon.level(c - 0.215, -0.235, -0.205, 0.016)])
        hair.append(toon.piece("tail", tail, "head", "tail", "#ffffff", "tail_" + f["sheet_of"]))
    body.append('(name: "solid", box: (0.12, %.4f, 0.16), at: (0, %.4f, 0), render: false),' % (f["tall"] / 2, f["tall"] / 2))
    rows = "\n            ".join(body + hair)
    bl = ", ".join('(name: "%s", pivot: (%.4f, %.4f, %.4f), parent: "%s")' % (n, *p, up) for n, p, up in bones)
    eyes, mouths = toon_faces.EYES.index, toon_faces.MOUTHS.index
    fl = ", ".join('("%s", %d, %d)' % (n, eyes(e), mouths(m)) for n, e, m in FACES)
    clips = ", ".join('(name: "%s", length: 1, loop: true, face: [(0, "%s")], tracks: [(bone: "head", turn: [(0, (0, 0, 0))])])' % (n, n) for n, _, _ in FACES)
    text = """        (name: "player", pieces: [
            %s
        ], bones: [%s], bends: ["body"], faces: Some((looks: [%s], blink: Some((eyes: %d, every: 3.4, of: [%s])))),
        %s
        clips: [%s]),""" % (rows, bl, fl, eyes("shut"), ", ".join(str(eyes(e)) for e in ("open", "keen", "wide")), limbs(f), clips)
    return text.replace("player", f["sheet_of"])


def paint(f):
    toon.PLAYER = f  # (what the paint knows a player by)
    out = [m.replace("toon_player.png", f["sheet_of"] + ".png").replace("player", f["sheet_of"]) for m in toon.paint(f)]
    if f["woman"]:
        hair = {"home_w": "#ffd27a", "away_w": "#6b4a66"}[f["sheet_of"]]
        out.append('(name: "tail_%s", color: "%s", cel: Some((shade: "%s", ink: "21", round: 0.05))),' % (f["sheet_of"], hair, tone(hair, 0.36)))
    return out


def sheets():
    """Eyes, mouths and the number, for each."""
    from PIL import Image
    old = dict(toon_faces.STYLE)
    number = toon_faces.number
    for f in TEAMS:
        name = f["sheet_of"]
        style = dict(old["woman" if f["woman"] else "player"], paint=True)
        if name == "away_m":
            style.update(iris=(52, 74, 128, 255), low=(120, 170, 232, 255), brow=(70, 52, 60, 255))
        if name == "away_w":
            style.update(iris=(88, 54, 46, 255), low=(222, 160, 92, 255), brow=(58, 40, 52, 255))
        toon_faces.STYLE[name] = style

        def draw(im, text=f["number"]):
            p = toon_faces.Pen(im)
            for k, c in enumerate(text):
                for w, fill in ((50, rgba(f["edge"])), (38, rgba(f["digits"]))):
                    pts = [(x * 0.92 + (k - 0.5 * (len(text) - 1)) * 118, y * 1.12) for x, y in DIGITS[c]]
                    for a, b in zip(pts, pts[1:]):
                        n = math.dist(a, b)
                        u = ((b[0] - a[0]) / n * w / 2, (b[1] - a[1]) / n * w / 2)
                        p.poly([(a[0] - u[0] - u[1], a[1] - u[1] + u[0]), (a[0] - u[0] + u[1], a[1] - u[1] - u[0]), (b[0] + u[0] + u[1], b[1] + u[1] - u[0]), (b[0] + u[0] - u[1], b[1] + u[1] + u[0])], fill)
        toon_faces.number = draw
        im = toon_faces.sheet(name)
        assert isinstance(im, Image.Image)
        im.save(HERE / "scenes" / "tex" / (name + ".png"), optimize=True)
    toon_faces.number = number


YARD = 0.9144
LONG, WIDE = 60 * YARD, 26.665 * YARD  # half the field, end zones and all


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


def scene():
    mats = "\n        ".join(m for f in TEAMS for m in paint(f))
    band = "step(0.5, fract(p.x / %.4f))" % (10 * YARD)
    turf = "mix(mix(#a9dc9a, #9bd392, %s), %s, smoothstep(%.3f, %.3f, abs(p.x)) * step(abs(p.z), %.3f) * step(abs(p.x), %.3f))" % (band, HOME["turf"]["endzone"], 50 * YARD, 50 * YARD + 0.05, WIDE, LONG)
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
    systems: (fixed: ["margins", "rigid"]),
    look: Some((sun: (dir: (-0.46, 0.70, 0.40)), sky: (zenith: (0.07, 0.30, 0.85), horizon: (0.27, 0.62, 0.98), clouds: 0.35), shadows: (ao: 0))),
    fx: Some((wind: (dir: (1.0, 0.0, 0.3), speed: 0.8))),
    sound: Some((wild: Some(0.3), crowd: Some(0.25))),
    materials: [
        %s
        (name: "turf", color: "%s", cel: Some((shade: "lit * #b3b4e0", ink: "0"))),
        (name: "chalk", color: "#fffdf6", cel: Some((shade: "lit * #c3c0e6", ink: "0"))),
        (name: "post", color: "base", cel: Some((shade: "lit * #c7a9d6", ink: "31"))),
        (name: "leather", vars: [("lace", "step(abs(p.x), 0.058) * step(abs(p.z), 0.007) * step(0.0, p.y) + step(abs(p.x), 0.05) * step(abs(p.z), 0.022) * step(0.0, p.y) * step(0.5, fract(p.x / 0.024))"), ("ring", "step(abs(abs(p.x) - 0.098), 0.008)")],
         color: "mix(#c9805a, #fff6e6, sat(lace + ring))", cel: Some((shade: "mix(#8a4f66, #b9a9cf, sat(lace + ring))", ink: "41", round: 0.05))),
    ],
    parts: [
%s
        (name: "ball", pieces: [(ball: (0.145, 0.086, 0.086), material: "leather")]),
        (name: "lines", loose: true, pieces: [
            %s
        ]),
    ],
    spawn: [
        (components: {"Name": "camera", "Transform": (pos: (-9, 3.2, 0)), "Camera": (target: (0, 1.2, 0), fov_y_deg: 52)}),
        (components: {"Name": "game", "Pad": (), "Play": ()}),
        (components: {"Name": "turf", "Transform": (pos: (0, -0.5, 0)), "Shape": (box: (90, 0.5, 60)), "RigidBody": (mass: 0, friction: 0.9), "Material": (color: (0.65, 0.85, 0.6), shader: "turf")}),
        (components: {"Name": "lines", "Transform": (), "Shape": (part: "lines")}),
        %s
    ],
)
""" % (mats, turf, "\n".join(part(f) for f in TEAMS), marks(), "\n        ".join(posts))


if __name__ == "__main__":
    if "--no-sheets" not in sys.argv:
        sheets()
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
