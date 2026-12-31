"""The referees: one robot in black and white, in two halves that move on their own, and the flag it throws.
tools/gen_field.py puts them into scenes/field.ron; src/refs.rs moves them.

The legs go by the way that is run (a clip's time is the share of a stride), the rest faces the play and makes its signs.
Nothing of them touches anything: when somebody runs through one, both wear the clip "torn" for as long."""
import copy
import math

import numpy as np

import gen_robots as robots

SPEC = robots.whole("stock", "ram", core="curve", shoulders="curve")
BLACK, WHITE = "#22202c", "#f4f1ea"
CYAN, PINK = "#22f0ff", "#ff2fb4"
KEYS = 16  # to a stride
TOE = 0.165  # how far ahead of the ankle a foot rolls (m)

# How a stride goes: its length (m), the share a foot is down, where it comes down and leaves (m ahead of the hips), the
# way of the ankle through the air [(share, x, y, tip)], how far the hips drop and bob, leans, and the hands (behind, ahead).
GAITS = {
    "walk": dict(long=1.45, down=0.60, on=0.36, drop=0.030, bob=0.014, lean=-2, twist=5, tip=-34, air=[(0.25, -0.24, 0.235, -30), (0.5, 0.06, 0.185, -8), (0.78, 0.36, 0.185, 10)], hands=[(-0.20, -0.90, 0.17), (0.28, -0.84, 0.10)]),
    "jog": dict(long=2.45, down=0.37, on=0.32, drop=0.070, bob=-0.030, lean=-8, twist=9, tip=-46, air=[(0.25, -0.50, 0.42, -66), (0.5, -0.06, 0.37, -30), (0.78, 0.38, 0.25, 6)], hands=[(-0.32, -0.56, 0.15), (0.40, -0.40, 0.02)]),
    "run": dict(long=3.60, down=0.25, on=0.30, drop=0.085, bob=-0.040, lean=-13, twist=13, tip=-52, air=[(0.22, -0.56, 0.52, -84), (0.48, -0.02, 0.50, -40), (0.75, 0.46, 0.36, 2)], hands=[(-0.46, -0.48, 0.12), (0.48, -0.22, -0.02)]),
}


def ankle(g, u, high):
    """Where an ankle is at share `u` of its own stride (0: it comes down), and how the foot is tipped."""
    stance = g["down"] * g["long"]

    def stood(v):
        """On the ground for share `v` of the time it is there: over the toes at the end."""
        x = g["on"] - stance * v
        t = math.radians(g["tip"]) * max(0.0, (v - 0.55) / 0.45) ** 1.4
        c, s = math.cos(t), math.sin(t)
        return x + TOE - TOE * c - high * s, -TOE * s + high * c, math.degrees(t)
    if u < g["down"]:
        return stood(u / g["down"])
    a, b = stood(1.0), stood(0.0)
    way = [(0.0, *a), *g["air"], (1.0, *b)]
    v = (u - g["down"]) / (1 - g["down"])
    from scipy.interpolate import PchipInterpolator
    t = [w[0] for w in way]
    return tuple(float(PchipInterpolator(t, [w[i] for w in way])(v)) for i in (1, 2, 3))


def stride(g, u, high, leg):
    """A pose of a gait at share `u` of the stride of the right foot."""
    feet = [ankle(g, (u + o) % 1.0, high) for o in (0.0, 0.5)]
    swing = math.cos(2 * math.pi * u)  # 1: the right foot is ahead
    hands = []
    for s in (-swing, swing):
        w = 0.5 + 0.5 * s
        hands.append(tuple(a + (b - a) * w for a, b in zip(*g["hands"])))
    bob = g["bob"] * math.cos(4 * math.pi * (u - g["down"] / 2))
    narrow = -0.035 if g["long"] > 2 else -0.015
    return dict(drop=(g["drop"] - bob) / leg, body=(0, g["twist"] * 0.6 * swing, g["lean"] * 0.6), chest=(0, -g["twist"] * swing, g["lean"]), head=(0, 0, 0),
                feet=[((0, 0, 0), f[2], 0) for f in feet], ankles=[(f[0], f[1], narrow) for f in feet], hands=hands)


def still(**more):
    return dict(dict(drop=0.02, body=(0, 0, 0), chest=(0, 0, -2), head=(0, 0, 0), feet=[((0.02, 0, 0.10), 0, -9), ((-0.02, 0, 0.10), 0, 9)], hands=[(0.10, -0.90, 0.20), (0.08, -0.91, 0.20)]), **more)


UP, REST = (0.04, 0.985, 0.10), (0.10, -0.90, 0.20)
WIDE_, IN = (0.46, -0.30, 0.52), (0.52, -0.40, -0.34)
# Signs: [(seconds, pose)].
SIGNS = {
    # Hands on the knees, before the snap.
    "ready": [(0, still(drop=0.13, body=(0, 0, -20), chest=(0, 0, -38), feet=[((0.10, 0, 0.26), 0, -14), ((0.02, 0, 0.26), 0, 14)], hands=[(0.33, -0.78, 0.04), (0.29, -0.80, 0.04)]))],
    "flag": [
        (0, still()), (0.16, still(chest=(0, -12, -3), hands=[(-0.22, -0.72, 0.12), (0.14, -0.86, 0.22)])), (0.36, still(chest=(4, -30, 4), hands=[(-0.26, 0.66, 0.34), (0.34, -0.60, 0.26)])),
        (0.50, still(chest=(-2, 16, -8), hands=[(0.74, 0.52, 0.02), (0.02, -0.80, 0.30)])), (0.66, still(chest=(-3, 26, -14), hands=[(0.72, -0.46, -0.10), (-0.14, -0.84, 0.28)])), (1.15, still())],
    "score": [(0, still()), (0.28, still(chest=(0, 0, 2), hands=[UP, UP])), (2.6, still(chest=(0, 0, 2), hands=[UP, UP])), (3.0, still())],
    "no": [(0, still())] + [(0.24 + 0.24 * i, still(chest=(0, 0, -8), hands=[(WIDE_, IN)[i % 2]] * 2)) for i in range(7)] + [(2.1, still())],
    "dead": [(0, still()), (0.24, still(hands=[UP, REST])), (1.5, still(hands=[UP, REST])), (1.9, still())],
}
# In this order in both halves (src/refs.rs counts on it).
CLIPS = ["stand", "walk", "jog", "run", "torn", "ready", "flag", "score", "no", "dead"]


def near(a, b):
    """The same turn as `b` in the angles closest to `a`."""
    best = None
    for x, y, z in (b, (b[0] + 180, 180 - b[1], b[2] + 180)):
        q = [v + 360 * round((u - v) / 360) for u, v in zip(a, (x, y, z))]
        d = sum((u - v) ** 2 for u, v in zip(a, q))
        if best is None or d < best[0]:
            best = (d, tuple(q))
    return best[1]


def clip(name, keys, long, loop, k, own, face="plain", ease=""):
    """`keys`: [(when, pose)]; only of the bones in `own`."""
    turns, moves = {b: [] for b in own}, []
    for t, p in keys:
        turn, move = robots.pose(k, p)
        for b in own:
            if b in turn:
                turns[b].append((t, near(turns[b][-1][1], turn[b]) if turns[b] else turn[b]))
        moves.append((t, move))
    v = robots.vec
    row = lambda ks: "[%s]" % ", ".join("(%s, %s)" % (robots.num(t), v(x)) for t, x in ks)  # noqa: E731
    e = ', ease: "%s"' % ease if ease else ""
    tracks = ['(bone: "%s"%s, turn: %s%s)' % (b, e, row(ks), ", move: " + row(moves) if b == "pelvis" else "") for b, ks in turns.items() if ks]
    return '(name: "%s", length: %s, loop: %s, face: [(0, "%s")], tracks: [%s])' % (name, robots.num(long), "true" if loop else "false", face, ", ".join(tracks))


def torn(k, own, rng):
    """Out of joint: a jump from one broken pose to the next, twenty to the clip."""
    v, n = robots.vec, 20
    base, move = robots.pose(k, still())
    tracks = []
    for b in own:
        if b[-3:-1] in ("0_", "1_", "2_") or b.startswith("hand_t"):
            continue  # (fingers go with their hand)
        rows = [[], [], []]
        for i in range(n):
            wild = rng.random() < 0.6
            far = 0.24 if rng.random() < 0.3 else 0.08
            at = rng.normal(0, far, 3) * (1.0, 0.45, 1.0) if wild else np.zeros(3)
            turn = np.array(base.get(b, (0, 0, 0))) + (rng.normal(0, 30, 3) if wild else 0)
            size = np.ones(3)
            if wild and rng.random() < 0.6:
                # (Pulled out along one way, thin along another.)
                a, c = rng.permutation(3)[:2]
                size[a], size[c] = rng.uniform(1.3, 2.6), rng.uniform(0.35, 0.9)
            if b == "pelvis":
                at = at * 0.5 + move
            for r, x in zip(rows, (at, turn, size)):
                r.append("(%s, %s)" % (robots.num(i / n), v(x)))
        tracks.append('(bone: "%s", ease: "step", move: [%s], turn: [%s], scale: [%s])' % (b, *(", ".join(r) for r in rows)))
    return [(f, '(name: "%s", length: 1, loop: true, face: [(0, "%s")], tracks: [%s])' % (f if f != "broken" else "torn", f, ", ".join(tracks))) for f in ("broken", "cyan", "pink")]


def material(k):
    """Stripes of the shirt, which run down body and arms, black below; and what is left of it when it is torn."""
    j = k.j
    f = "%.4f"
    knee, waist = j["knee"], j["waist"]
    vars_ = [
        ("role", "floor(base.r * 10.0)"), ("arm", "step(0.5, base.b)"), ("sg", "select(-1.0, 1.0, p.z > 0.0)"),
        ("y0", "p.y + %s" % (f % (k.tall / 2))), ("dy", "y0 - %s" % (f % j["shoulder"])), ("dz", "abs(p.z) - %s" % (f % j["shoulder_z"])),
        ("q", "vec3<f32>(p.x, mix(y0, %s + 0.70711 * (dy - dz), arm), sg * mix(abs(p.z), %s + 0.70711 * (dy + dz), arm))" % (f % j["shoulder"], f % j["shoulder_z"])),
        ("m", "vec3<f32>(n.x, mix(n.y, 0.70711 * (n.y - n.z * sg), arm), mix(n.z, sg * 0.70711 * (n.y + n.z * sg), arm))"),
        # Torn: rows of it jump to another colour, or aside, a few times a second.
        ("bad", "step(0.5, eyes)"), ("row", "floor(y0 * 17.0 + 3.0 * floor(t * 15.0))"), ("r1", "fract(sin(row * 12.9898 + floor(t * 15.0) * 7.233) * 43758.5453)"),
        ("off", "bad * step(0.45, r1) * (r1 - 0.6) * 0.30"),
        ("across", "select(q.x, q.z, abs(m.x) > 0.62) + off"),
        ("line", "step(0.5, fract(across / 0.068 + 0.25))"),
        ("shirt", "step(%s, y0) * step(y0, %s)" % (f % (waist - 0.01), f % (j["neck"] + 0.004))),
        ("cap", "step(%s, y0)" % (f % (j["neck"] + 0.004))),
        ("brow", "step(abs(p.z + off), 0.013) * step(0.3, n.y)"),
        ("side", "step(0.6, abs(n.z)) * step(abs(p.x + off), 0.016) * step(%s, y0) * step(y0, %s)" % (f % (knee + 0.02), f % waist)),
        ("cloth", "mix(%s, %s, sat(shirt * line + cap * brow + (1.0 - shirt) * (1.0 - cap) * side))" % (BLACK, WHITE)),
        ("hard", "select(select(select(%s, %s, role < 4.5), %s, role < 2.5), %s, role < 1.5)" % ("#17161e", BLACK, "#83849a", "#1a1922")),
        # (The sleeves and what is under the plates of the body too: all of it is shirt, down to the elbow.)
        ("under", "step(0.5, role) * step(role, 1.5) * shirt * mix(step(y0, %s), step(%s, q.y), arm)" % (f % (j["shoulder"] + 0.03), f % (j["shoulder"] - 0.92 * j["upper"]))),
        ("flat0", "select(hard, cloth, role < 0.5 || role > 3.5 && role < 4.5 || under > 0.5)"),
        ("lone", "step(1.5, eyes)"),
        ("spark", "bad * max(lone, step(0.70, r1))"),
        ("paint", "select(select(%s, %s, r1 > 0.80), #ffffff, r1 > 0.92)" % (CYAN, PINK)),
        ("neon", "mix(paint, select(%s, %s, eyes > 2.5), lone)" % (CYAN, PINK)),
        ("up", "step(0.55, m.y)"), ("dn", "step(m.y, -0.45)"),
    ]
    lit = "mix(mix(mix(flat0, #ffffff, 0.16 * up), mix(flat0, #4a3a6e, 0.24), dn), neon, spark)"
    shade = "mix(mix(flat0 * 0.66, #4a3a6e, 0.26), neon, spark)"
    return '(name: "ref", vars: [%s], color: "%s", glow: "spark * mix(3.0, 3.4, lone) * (0.75 + 0.25 * sin(t * 61.0 + y0 * 9.0))", cel: Some((shade: "%s", ink: "1.0 + floor(base.g * 60.0 + 0.5)"))),' % (", ".join('("%s", "%s")' % x for x in vars_), lit, shade)


FLAG = '(name: "flag", vars: [("fold", "step(0.0, n.y)")], color: "mix(#e8a800, #ffd91f, fold)", glow: "0.15", cel: Some((shade: "#c98a10", ink: "44"))),'


def flag():
    """A weight in a corner of a yellow cloth: it flies as a tail and lies as a heap."""
    v = robots.vec
    bones, pieces, fly, lie = [], [], [], []
    pieces.append('(ball: (0.030, 0.026, 0.030), material: "flag"),')
    at = 0.012
    for i, (long, a, b) in enumerate(((0.110, 0.040, 0.100), (0.110, 0.100, 0.125), (0.100, 0.125, 0.080))):
        pts = [(-x, y, z) for x, w in ((at, a), (at + long, b)) for y in (-0.004, 0.004) for z in (-w, w)]
        pieces.append('(points: [%s], material: "flag", bone: "c%d", collide: false),' % (", ".join(v(p) for p in pts), i))
        bones.append('(name: "c%d", pivot: %s, parent: "%s")' % (i, v((-at, 0, 0)), "c%d" % (i - 1) if i else ""))
        wave = [(0, (10, 0, 16)), (0.25, (-14, 10, -20)), (0.5, (12, -8, 18)), (0.75, (-10, 6, -16)), (1, (10, 0, 16))]
        s = (-1) ** i
        fly.append('(bone: "c%d", turn: [%s])' % (i, ", ".join("(%s, %s)" % (t, v(tuple(s * q for q in x))) for t, x in wave)))
        lie.append('(bone: "c%d", turn: [(0, %s)], move: [(0, %s)])' % (i, v([(4, 10, 12), (-10, 46, -26), (8, -38, 20)][i]), v((0, [-0.012, 0.004, 0.0][i], 0))))
        at += long
    return '        (name: "flag", loose: true, pieces: [\n            %s\n        ], bones: [%s], clips: [(name: "fly", length: 1, loop: true, tracks: [%s]), (name: "lie", length: 1, loop: true, tracks: [%s])]),' % ("\n            ".join(pieces), ", ".join(bones), ", ".join(fly), ", ".join(lie))


def halves():
    """The parts of a referee: `ref_legs` and `ref_top`."""
    k = robots.build(SPEC)
    k.blocks = [b for b in k.blocks if b["what"] != robots.LIGHT]
    high, leg, out = k.j["ankle"], k.j["thigh"] + k.j["shin"], []
    low = lambda b: b.split("_")[0] in ("pelvis", "thigh", "shin", "foot")  # noqa: E731
    for name, mine in (("ref_legs", low), ("ref_top", lambda b: not low(b))):
        half = copy.copy(k)
        half.blocks = [b for b in k.blocks if mine(b["bone"])]
        # (The upper half hangs on the same hips, of which it shows nothing.)
        half.bones = [b for b in k.bones if mine(b[0]) or b[0] == "pelvis"]
        own = [b[0] for b in half.bones]
        rows = {}
        rows["stand"] = clip("stand", [(t, still(chest=(0.5 * c, 3 * c, -2 + 1.3 * b), head=(0, 9 * c, 1.0 * b), hands=[(0.10 + 0.02 * b, -0.90, 0.20 + 0.02 * c), (0.08 - 0.01 * b, -0.91, 0.20 - 0.02 * c)])) for t, b, c in ((0, 0, 0), (0.25, 1, 1), (0.5, 0, 0.2), (0.75, 1, -1), (1, 0, 0))], 1, True, k, own, ease="smooth")
        for g, how in GAITS.items():
            rows[g] = clip(g, [(i / KEYS, stride(how, i / KEYS % 1.0, high, leg)) for i in range(KEYS + 1)], 1, True, k, own)
        for s, keys in SIGNS.items():
            rows[s] = clip(s, keys, max(1, keys[-1][0]), len(keys) == 1, k, own, ease="" if s in ("ready", "flag") else "smooth")
        ghosts = torn(k, own, np.random.default_rng(5 if name == "ref_legs" else 11))
        rows["torn"] = ghosts[0][1]
        clips = [rows[c] for c in CLIPS] + [g[1] for g in ghosts[1:]]
        text = robots.part(name, half, []).replace('material: "%s"' % name, 'material: "ref"')
        assert text.count("clips: []") == 1
        out.append(text.replace("clips: []", 'faces: Some((looks: [("plain", 0, 0), ("broken", 1, 0), ("cyan", 2, 0), ("pink", 3, 0)])), clips: [%s]' % ", ".join(clips)))
    return k, "\n".join(out)


def text():
    """(materials, parts)."""
    k, parts = halves()
    return material(k) + "\n        " + FLAG, parts + "\n" + flag()


if __name__ == "__main__":
    # A strip to look at: gen_refs.py OUT.ron clip,clip,...
    import sys
    mats, parts = text()
    k, _ = halves()
    names = CLIPS + ["cyan", "pink"]
    spawn = []
    for i, c in enumerate(sys.argv[2].split(",")):
        c, _, t = c.partition("@")
        for half in ("ref_legs", "ref_top"):
            spawn.append('(components: {"Transform": (pos: (%s, %s, 0)), "Shape": (part: "%s"), "Animator": (clip: "%s", time: %s, speed: 0)}),' % (robots.num(i * 1.35), robots.num(k.tall / 2), half, c, t or "0"))
    n = len(sys.argv[2].split(","))
    x = (n - 1) * 1.35 / 2
    robots.pathlib.Path(sys.argv[1]).write_text("""(name: "refs", fixed_hz: 120, frame_hz: 60, max_substeps: 4, systems: (fixed: []),
    look: Some((sun: (dir: (0.4, 0.7, 0.6)), sky: (zenith: (0.30, 0.55, 0.92), horizon: (0.36, 0.68, 0.98), clouds: 0), shadows: (ao: 0), ink: (wide: 0.006, most: 5, color: (0.07, 0.05, 0.12)))),
    materials: [%s (name: "ground", color: "#a9dc9a", cel: Some((shade: "lit * #b3b4e0", ink: "0")))], parts: [%s],
    spawn: [(components: {"Name": "camera", "Transform": (pos: (%s, 1.5, %s)), "Camera": (target: (%s, 0.95, 0), fov_y_deg: 24)}),
        (components: {"Transform": (pos: (0, -0.5, 0)), "Shape": (box: (80, 0.5, 80)), "Material": (shader: "ground")}), %s])
""" % (mats, parts, x, 0.86 * n * 1.35, x, "\n".join(spawn)))
