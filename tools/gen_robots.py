"""Writes scenes/robots.ron and scenes/tex/robots.png: the modular robot players, in club paint.
Also robots/parts.json, for the page beside it (robots/index.html, needs a web server).
Edit and re-run (needs Pillow, numpy and scipy; node with playwright for the club logos).

A robot is one part from each slot of `SLOTS`, in any mix. Every part brings its own shape, so also
its own width, reach and weight: `sizes()` works those out from the same blocks that are drawn.
+x is ahead, +y up, +z its right, metres. The bones are the ones the players of field.ron have."""
import json
import math
import os
import pathlib
import re
import subprocess
import sys

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent.parent
CLUBS = {c["id"]: c for c in json.loads((HERE / "clubs/clubs.json").read_text())["clubs"]}
PAINT, FRAME, METAL, GLASS, TRIM, SOLE, LIGHT = range(7)  # what a block is made of
INSIDE = 50  # kg: battery and motors, the same in everyone, in the core
DENSITY = {PAINT: 330, FRAME: 560, METAL: 760, GLASS: 300, TRIM: 330, SOLE: 520, LIGHT: 330}  # kg/m^3: shells, not solid


# ---- Blocks -------------------------------------------------------------------------------
def fr(y0, a, y1, b):
    """A block between two level rectangles (x back, x front, z in, z out)."""
    return [(x, y, z) for y, (x0, x1, z0, z1) in ((y0, a), (y1, b)) for x in (x0, x1) for z in (z0, z1)]


def side(outline, z0, z1, thin=0.0):
    """A shape seen from the side [(x, y)], from z0 to z1; its outer face smaller by `thin`."""
    cx, cy = (sum(p[i] for p in outline) / len(outline) for i in (0, 1))
    return [(x, y, z0) for x, y in outline] + [(x + (cx - x) * thin, y + (cy - y) * thin, z1) for x, y in outline]


def front(outline, x0, x1, thin=0.0):
    """A shape seen from the front [(z, y)], from x0 to x1; its front face smaller by `thin`."""
    cz, cy = (sum(p[i] for p in outline) / len(outline) for i in (0, 1))
    return [(x0, y, z) for z, y in outline] + [(x1, y + (cy - y) * thin, z + (cz - z) * thin) for z, y in outline]


def slant(outline, z0, z1, thin, dx, dy):
    """The same as `side`, its outer face moved as well: every face of it stays flat."""
    n = len(outline)
    return [(x + (dx if i >= n else 0), y + (dy if i >= n else 0), z) for i, (x, y, z) in enumerate(side(outline, z0, z1, thin))]


def tower(plan, y0, y1, grow, dx):
    """A shape seen from above [(x, z)], from y0 to y1; its upper end larger by `grow` and moved ahead by `dx`."""
    cx, cz = (sum(p[i] for p in plan) / len(plan) for i in (0, 1))
    return [(x, y0, z) for x, z in plan] + [(cx + (x - cx) * grow + dx, y1, cz + (z - cz) * grow) for x, z in plan]


def disc(c, r, half, axis="z", n=10):
    """A drum: joints, lenses."""
    out = []
    for e in (-half, half):
        for i in range(n):
            t = math.tau * (i + 0.5) / n
            u, v = r * math.cos(t), r * math.sin(t)
            out.append({"z": (c[0] + u, c[1] + v, c[2] + e), "x": (c[0] + e, c[1] + u, c[2] + v), "y": (c[0] + u, c[1] + e, c[2] + v)}[axis])
    return out


def shift(pts, dx=0.0, dy=0.0, dz=0.0):
    return [(x + dx, y + dy, z + dz) for x, y, z in pts]


class Kit:
    """The blocks of one robot as they are put together."""

    def __init__(self):
        self.blocks, self.bones = [], []
        self.slot = ""

    def add(self, bone, what, pts, r=0.006, s=0, place=None, free=False):
        """`s`: 1 right, -1 left, 0 the middle; `place` puts limb coordinates into the figure; `free`: nothing touches it."""
        q = [place(p) if place else p for p in pts]
        if s < 0:
            q = [(x, y, -z) for x, y, z in q]
        self.blocks.append(dict(bone=bone, what=what, pts=q, r=r, slot=self.slot, free=free))

    def bone(self, name, at, up):
        self.bones.append((name, tuple(at), up))


# ---- Feet: from the ground to the ankle ------------------------------------------------------
# Each part gets where its joints are and says where the next one goes.
def studs(k, b, z, s, xs, w):
    for x in xs:
        for dz in (-w, w):
            k.add(b, FRAME, fr(0, (x - 0.008, x + 0.008, z + dz - 0.008, z + dz + 0.008), 0.022, (x - 0.014, x + 0.014, z + dz - 0.014, z + dz + 0.014)), 0, s)


def foot_stock(k, b, z, s):
    k.add(b, SOLE, fr(0.018, (-0.105, 0.185, z - 0.052, z + 0.056), 0.048, (-0.110, 0.178, z - 0.055, z + 0.060)), 0.005, s)
    k.add(b, PAINT, side([(0.045, 0.048), (0.182, 0.048), (0.180, 0.078), (0.085, 0.135), (0.045, 0.135)], z - 0.052, z + 0.056, 0.06), 0.007, s)
    k.add(b, TRIM, side([(-0.112, 0.048), (-0.030, 0.048), (-0.030, 0.115), (-0.098, 0.150)], z - 0.044, z + 0.048, 0.05), 0.006, s)
    k.add(b, FRAME, fr(0.045, (-0.034, 0.050, z - 0.038, z + 0.040), 0.140, (-0.034, 0.044, z - 0.034, z + 0.036)), 0.004, s)
    studs(k, b, z, s, (-0.080, 0.070, 0.145), 0.034)


def foot_slab(k, b, z, s):
    k.add(b, SOLE, fr(0.018, (-0.135, 0.200, z - 0.078, z + 0.092), 0.062, (-0.140, 0.190, z - 0.082, z + 0.096)), 0.007, s)
    k.add(b, PAINT, side([(0.035, 0.062), (0.194, 0.062), (0.190, 0.108), (0.095, 0.172), (0.035, 0.172)], z - 0.076, z + 0.090, 0.05), 0.010, s)
    k.add(b, PAINT, side([(-0.142, 0.062), (-0.045, 0.062), (-0.045, 0.150), (-0.130, 0.170)], z - 0.070, z + 0.084, 0.05), 0.008, s)
    k.add(b, FRAME, fr(0.055, (-0.050, 0.040, z - 0.056, z + 0.066), 0.170, (-0.050, 0.036, z - 0.050, z + 0.060)), 0.005, s)
    studs(k, b, z, s, (-0.105, 0.030, 0.150), 0.058)


def foot_blade(k, b, z, s):
    # Two toes and a spur far behind: a sprinter's foot.
    for dz in (-0.027, 0.029):
        k.add(b, PAINT, side([(0.020, 0.022), (0.200, 0.016), (0.196, 0.038), (0.070, 0.104), (0.020, 0.104)], z + dz - 0.022, z + dz + 0.022, 0.06), 0.005, s)
    k.add(b, SOLE, side([(-0.170, 0.012), (-0.140, 0.010), (0.030, 0.040), (0.030, 0.082), (-0.060, 0.080)], z - 0.020, z + 0.022), 0.005, s)
    k.add(b, FRAME, disc((0.0, 0.118, z), 0.034, 0.032), 0.003, s)
    studs(k, b, z, s, (0.150, 0.085), 0.028)


def foot_curve(k, b, z, s):
    k.add(b, PAINT, side([(0.052, 0.020), (0.180, 0.016), (0.178, 0.044), (0.078, 0.108), (0.030, 0.128), (0.022, 0.060)], z - 0.041, z + 0.045, 0.10), 0.007, s)
    k.add(b, TRIM, side([(-0.100, 0.060), (0.020, 0.060), (0.020, 0.130), (-0.060, 0.150)], z - 0.034, z + 0.038, 0.10), 0.006, s)
    k.add(b, SOLE, side([(-0.098, 0.014), (-0.070, 0.014), (-0.030, 0.064), (-0.096, 0.064)], z - 0.020, z + 0.024), 0.003, s)
    k.add(b, FRAME, disc((-0.005, 0.146, z), 0.030, 0.032), 0.003, s)
    studs(k, b, z, s, (0.145, 0.080), 0.024)


# ---- Legs: ankle, knee and hip heights are theirs --------------------------------------------
def leg_stock(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.032, 0.034, z - 0.030, z + 0.032), n, (-0.040, 0.042, z - 0.038, z + 0.040)), 0.004, s)
    k.add(g, PAINT, side([(-0.040, a + 0.050), (0.050, a + 0.036), (0.082, n - 0.090), (0.060, n - 0.045), (-0.020, n - 0.080)], z - 0.052, z + 0.058, 0.08), 0.009, s)
    k.add(g, TRIM, side([(-0.092, n - 0.115), (-0.070, a + 0.110), (-0.036, a + 0.080), (-0.026, n - 0.100)], z - 0.044, z + 0.050, 0.08), 0.007, s)
    k.add(g, PAINT, side([(0.030, n - 0.040), (0.076, n - 0.034), (0.084, n + 0.030), (0.050, n + 0.056), (0.030, n + 0.040)], z - 0.044, z + 0.048, 0.12), 0.007, s)
    k.add(g, METAL, disc((0, n, z), 0.043, 0.050), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.040, 0.034, z - 0.036, z + 0.038), h, (-0.050, 0.050, z - 0.046, z + 0.046)), 0.004, s)
    k.add(t, PAINT, fr(n + 0.060, (-0.046, 0.070, z - 0.056, z + 0.062), h - 0.070, (-0.062, 0.094, z - 0.066, z + 0.080)), 0.010, s)
    k.add(t, PAINT, side([(-0.030, n + 0.130), (0.060, n + 0.110), (0.072, h - 0.120), (-0.040, h - 0.100)], z + 0.060, z + 0.098, 0.14), 0.007, s)


def leg_slab(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.050, 0.050, z - 0.046, z + 0.050), n, (-0.052, 0.054, z - 0.050, z + 0.054)), 0.004, s)
    k.add(g, PAINT, fr(a + 0.028, (-0.092, 0.094, z - 0.080, z + 0.098), n - 0.050, (-0.098, 0.112, z - 0.084, z + 0.106)), 0.014, s)
    k.add(g, TRIM, side([(0.080, a + 0.070), (0.128, a + 0.090), (0.146, n - 0.080), (0.120, n - 0.030), (0.080, n - 0.040)], z - 0.052, z + 0.066, 0.10), 0.010, s)
    k.add(g, PAINT, side([(0.034, n - 0.036), (0.112, n - 0.026), (0.118, n + 0.040), (0.070, n + 0.074), (0.034, n + 0.050)], z - 0.062, z + 0.072, 0.12), 0.010, s)
    k.add(g, METAL, disc((0, n, z), 0.056, 0.076), 0.004, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.056, 0.050, z - 0.052, z + 0.056), h, (-0.066, 0.066, z - 0.060, z + 0.062)), 0.004, s)
    k.add(t, PAINT, fr(n + 0.064, (-0.076, 0.102, z - 0.078, z + 0.096), h - 0.060, (-0.092, 0.128, z - 0.086, z + 0.118)), 0.014, s)
    k.add(t, TRIM, side([(-0.050, n + 0.100), (0.070, n + 0.090), (0.090, h - 0.100), (-0.062, h - 0.080)], z + 0.092, z + 0.150, 0.14), 0.010, s)


def leg_blade(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.024, 0.026, z - 0.024, z + 0.026), n, (-0.030, 0.034, z - 0.033, z + 0.036)), 0.003, s)
    k.add(g, PAINT, side([(-0.026, a + 0.030), (0.034, a + 0.018), (0.060, n - 0.080), (0.052, n + 0.045), (0.022, n + 0.030), (-0.018, n - 0.080)], z - 0.036, z + 0.042, 0.10), 0.007, s)
    # The blade that gives it its name runs from the calf up past the knee.
    k.add(g, TRIM, side([(-0.028, a + 0.105), (-0.052, a + 0.150), (-0.150, n + 0.030), (-0.100, n + 0.020), (-0.030, n - 0.110)], z - 0.014, z + 0.020, 0.05), 0.004, s, free=True)
    k.add(g, METAL, disc((0, n, z), 0.034, 0.040), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.033, 0.027, z - 0.028, z + 0.029), h, (-0.042, 0.042, z - 0.038, z + 0.038)), 0.003, s)
    k.add(t, PAINT, side([(-0.030, n + 0.075), (0.036, n + 0.060), (0.080, h - 0.150), (0.070, h - 0.050), (-0.052, h - 0.050), (-0.062, h - 0.150)], z - 0.048, z + 0.060, 0.14), 0.008, s)


def leg_curve(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.024, 0.026, z - 0.022, z + 0.024), n, (-0.030, 0.034, z - 0.030, z + 0.032)), 0.003, s)
    k.add(g, PAINT, side([(-0.022, a + 0.020), (0.032, a + 0.014), (0.060, n - 0.130), (0.050, n - 0.046), (-0.040, n - 0.060), (-0.074, n - 0.150), (-0.040, a + 0.120)], z - 0.044, z + 0.052, 0.16), 0.010, s)
    k.add(g, TRIM, side([(0.022, n - 0.036), (0.058, n - 0.030), (0.064, n + 0.024), (0.034, n + 0.046), (0.022, n + 0.030)], z - 0.036, z + 0.044, 0.14), 0.006, s)
    k.add(g, METAL, disc((0, n, z), 0.034, 0.040), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.032, 0.028, z - 0.030, z + 0.032), h, (-0.046, 0.046, z - 0.042, z + 0.042)), 0.003, s)
    # Full at the top, narrow at the knee.
    k.add(t, PAINT, fr(n + 0.058, (-0.036, 0.046, z - 0.040, z + 0.046), h - 0.150, (-0.080, 0.092, z - 0.066, z + 0.096)), 0.010, s)
    k.add(t, PAINT, fr(h - 0.146, (-0.076, 0.088, z - 0.064, z + 0.092), h - 0.040, (-0.062, 0.070, z - 0.052, z + 0.074)), 0.010, s)


# ---- Hips: from the hip joints to the waist --------------------------------------------------
def hips_stock(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.050, (-0.060, 0.060, -z, z), w + 0.01, (-0.060, 0.062, -0.090, 0.090)), 0.004)
    k.add("pelvis", PAINT, front([(-0.034, y - 0.110), (0.034, y - 0.110), (0.076, y + 0.030), (0.060, y + 0.080), (-0.060, y + 0.080), (-0.076, y + 0.030)], 0.040, 0.112, 0.16), 0.008)
    k.add("pelvis", PAINT, fr(y - 0.060, (-0.110, -0.040, -0.058, 0.058), y + 0.075, (-0.105, -0.030, -0.090, 0.090)), 0.008)
    for s in (1, -1):
        k.add("pelvis", TRIM, side([(-0.062, y - 0.058), (0.054, y - 0.058), (0.078, y + 0.070), (-0.078, y + 0.070)], z + 0.012, z + 0.074, 0.12), 0.007, s)


def hips_slab(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.070, (-0.080, 0.080, -z - 0.02, z + 0.02), w + 0.01, (-0.085, 0.085, -0.150, 0.150)), 0.005)
    k.add("pelvis", PAINT, front([(-0.050, y - 0.130), (0.050, y - 0.130), (0.112, y + 0.020), (0.112, y + 0.095), (-0.112, y + 0.095), (-0.112, y + 0.020)], 0.060, 0.150, 0.12), 0.012)
    k.add("pelvis", PAINT, fr(y - 0.080, (-0.150, -0.050, -0.120, 0.120), y + 0.095, (-0.150, -0.050, -0.150, 0.150)), 0.012)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.090, y - 0.090), (0.080, y - 0.090), (0.110, y + 0.085), (-0.110, y + 0.085)], z + 0.030, z + 0.112, 0.10), 0.012, s)


def hips_blade(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.036, (-0.044, 0.046, -z, z), w + 0.01, (-0.046, 0.048, -0.066, 0.066)), 0.004)
    k.add("pelvis", PAINT, front([(0.0, y - 0.110), (0.058, y + 0.052), (0.046, y + 0.078), (-0.046, y + 0.078), (-0.058, y + 0.052)], 0.034, 0.090, 0.10), 0.006)
    k.add("pelvis", TRIM, side([(-0.150, y - 0.020), (-0.130, y - 0.034), (-0.030, y + 0.020), (-0.030, y + 0.070), (-0.070, y + 0.070)], -0.026, 0.026), 0.005, free=True)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.090, y + 0.010), (0.010, y - 0.030), (0.056, y + 0.062), (-0.040, y + 0.070)], z + 0.006, z + 0.046, 0.16), 0.006, s)


def hips_curve(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.040, (-0.056, 0.054, -z, z), w + 0.01, (-0.042, 0.044, -0.056, 0.056)), 0.004)
    k.add("pelvis", PAINT, front([(-0.018, y - 0.112), (0.018, y - 0.112), (0.092, y + 0.030), (0.052, y + 0.092), (-0.052, y + 0.092), (-0.092, y + 0.030)], 0.034, 0.094, 0.20), 0.008)
    k.add("pelvis", PAINT, fr(y - 0.070, (-0.116, -0.040, -0.070, 0.070), y + 0.076, (-0.086, -0.030, -0.062, 0.062)), 0.010)
    # Skirt plates that flare from a narrow waist.
    for s in (1, -1):
        k.add("pelvis", TRIM, front([(z + 0.030, y - 0.060), (z + 0.100, y - 0.072), (z + 0.088, y + 0.006), (0.062, y + 0.092), (0.050, y + 0.070)], -0.074, 0.062, 0.10), 0.007, s)


# ---- Cores: waist to neck, and where the shoulders sit ---------------------------------------
def core_stock(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.054, 0.056, -0.080, 0.080), w + 0.150, (-0.070, 0.074, -0.110, 0.110)), 0.005)
    k.add(c, FRAME, fr(w + 0.110, (-0.090, 0.080, -0.130, 0.130), y + 0.050, (-0.095, 0.070, -z + 0.03, z - 0.03)), 0.006)
    k.add(c, PAINT, front([(-0.100, y - 0.190), (0.100, y - 0.190), (0.176, y - 0.020), (0.150, y + 0.066), (-0.150, y + 0.066), (-0.176, y - 0.020)], 0.052, 0.156, 0.10), 0.011)
    k.add(c, TRIM, front([(-0.056, y - 0.262), (0.056, y - 0.262), (0.086, y - 0.198), (-0.086, y - 0.198)], 0.040, 0.112, 0.10), 0.006)
    k.add(c, PAINT, front([(-0.110, y - 0.200), (0.110, y - 0.200), (0.170, y - 0.010), (0.140, y + 0.074), (-0.140, y + 0.074), (-0.170, y - 0.010)], -0.070, -0.166, 0.10), 0.011)
    for s in (1, -1):
        k.add(c, TRIM, fr(y + 0.050, (-0.090, 0.080, 0.066, 0.150), y + 0.100, (-0.070, 0.040, 0.066, 0.104)), 0.006, s)


def core_slab(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.086, 0.090, -0.140, 0.140), w + 0.130, (-0.100, 0.100, -0.170, 0.170)), 0.006)
    k.add(c, FRAME, fr(w + 0.100, (-0.120, 0.110, -0.200, 0.200), y + 0.060, (-0.120, 0.100, -z + 0.03, z - 0.03)), 0.006)
    k.add(c, PAINT, front([(-0.170, y - 0.215), (0.170, y - 0.215), (0.236, y - 0.060), (0.236, y + 0.070), (0.190, y + 0.100), (-0.190, y + 0.100), (-0.236, y + 0.070), (-0.236, y - 0.060)], 0.080, 0.212, 0.10), 0.016)
    k.add(c, TRIM, front([(-0.110, y - 0.285), (0.110, y - 0.285), (0.146, y - 0.222), (-0.146, y - 0.222)], 0.060, 0.164, 0.10), 0.009)
    k.add(c, PAINT, front([(-0.180, y - 0.220), (0.180, y - 0.220), (0.232, y - 0.040), (0.190, y + 0.130), (-0.190, y + 0.130), (-0.232, y - 0.040)], -0.090, -0.232, 0.10), 0.016)
    # A collar that stands up round the head: nobody gets under it.
    for s in (1, -1):
        k.add(c, PAINT, side([(-0.150, y + 0.070), (0.130, y + 0.070), (0.100, y + 0.150), (-0.120, y + 0.220), (-0.150, y + 0.200)], 0.150, 0.210, 0.12), 0.010, s)


def core_blade(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.042, 0.044, -0.058, 0.058), w + 0.200, (-0.060, 0.066, -0.084, 0.084)), 0.004)
    k.add(c, FRAME, fr(w + 0.150, (-0.073, 0.064, -0.096, 0.096), y + 0.040, (-0.073, 0.050, -z + 0.03, z - 0.03)), 0.005)
    # A prow: two flat cheeks that meet in the middle.
    for s in (1, -1):
        cheek = side([(0.030, y - 0.200), (0.150, y - 0.100), (0.140, y + 0.030), (0.040, y + 0.062)], 0.001, 0.132, 0.42)
        k.add(c, PAINT, [(x - (0.036 if v > 0.1 else 0), h + (0.020 if v > 0.1 else 0), v) for x, h, v in cheek], 0.006, s)
        k.add(c, TRIM, side([(-0.180, y + 0.120), (-0.150, y + 0.090), (-0.060, y - 0.060), (-0.060, y + 0.040)], 0.042, 0.072, 0.05), 0.004, s, free=True)
    k.add(c, PAINT, front([(-0.050, y - 0.210), (0.050, y - 0.210), (0.130, y + 0.000), (0.110, y + 0.056), (-0.110, y + 0.056), (-0.130, y + 0.000)], -0.054, -0.120, 0.14), 0.008)


def core_curve(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.038, 0.040, -0.052, 0.052), w + 0.130, (-0.052, 0.056, -0.076, 0.076)), 0.004)
    k.add(c, FRAME, fr(w + 0.100, (-0.062, 0.058, -0.084, 0.084), y + 0.040, (-0.064, 0.044, -z + 0.03, z - 0.03)), 0.005)
    # One breastplate, high and creased, that tapers hard to the waist.
    k.add(c, PAINT, [(0.030, y - 0.200, -0.060), (0.030, y - 0.200, 0.060), (0.082, y - 0.186, -0.044), (0.082, y - 0.186, 0.044), (0.150, y - 0.086, -0.074), (0.150, y - 0.086, 0.074), (0.120, y - 0.076, -0.122), (0.120, y - 0.076, 0.122), (0.030, y - 0.060, -0.134), (0.030, y - 0.060, 0.134), (0.064, y + 0.050, -0.110), (0.064, y + 0.050, 0.110), (0.020, y + 0.056, -0.120), (0.020, y + 0.056, 0.120)], 0.010)
    k.add(c, TRIM, front([(-0.030, y - 0.256), (0.030, y - 0.256), (0.062, y - 0.206), (-0.062, y - 0.206)], 0.028, 0.080, 0.12), 0.005)
    k.add(c, PAINT, front([(-0.050, y - 0.205), (0.050, y - 0.205), (0.126, y - 0.020), (0.100, y + 0.060), (-0.100, y + 0.060), (-0.126, y - 0.020)], -0.050, -0.118, 0.16), 0.010)
    k.add(c, TRIM, fr(y + 0.044, (-0.066, 0.044, -0.070, 0.070), y + 0.082, (-0.056, 0.020, -0.050, 0.050)), 0.006)


# ---- Shoulders: plates over the joint, on the upper arm ---------------------------------------
# Arm coordinates: (ahead, up from the joint along the arm, out).
def shoulder_stock(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.056, 0.050, "x"), 0.004, s, place)
    k.add(b, PAINT, front([(-0.030, 0.076), (0.074, 0.076), (0.126, 0.020), (0.126, -0.150), (0.078, -0.150), (0.066, 0.004), (-0.030, 0.040)][:3] + [(0.126, 0.006), (-0.030, 0.034)], -0.104, 0.104, 0.0), 0.010, s, place)
    k.add(b, PAINT, side([(-0.104, 0.012), (0.104, 0.012), (0.092, -0.120), (0.050, -0.172), (-0.074, -0.150)], 0.072, 0.128, 0.05), 0.010, s, place)


def shoulder_slab(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.078, 0.070, "x"), 0.004, s, place)
    k.add(b, PAINT, front([(-0.050, 0.130), (0.110, 0.130), (0.190, 0.060), (0.190, -0.010), (-0.050, 0.050)], -0.152, 0.152, 0.0), 0.016, s, place)
    k.add(b, PAINT, side([(-0.152, 0.000), (0.152, 0.000), (0.146, -0.180), (0.100, -0.226), (-0.130, -0.210)], 0.108, 0.196, 0.05), 0.016, s, place)
    k.add(b, TRIM, side([(-0.110, 0.126), (0.110, 0.126), (0.080, 0.172), (-0.110, 0.172)], -0.020, 0.080, 0.0), 0.010, s, place)


def shoulder_blade(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.044, 0.040, "x"), 0.003, s, place)
    # Small, and swept back so that a hand slides off.
    k.add(b, PAINT, side([(0.070, 0.044), (0.056, -0.050), (-0.030, -0.110), (-0.170, 0.030), (-0.150, 0.056), (0.020, 0.062)], 0.040, 0.082, 0.14), 0.007, s, place)
    k.add(b, PAINT, front([(-0.030, 0.056), (0.050, 0.056), (0.072, 0.020), (-0.020, 0.036)], -0.080, 0.062, 0.1), 0.005, s, place)


def shoulder_curve(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.044, 0.040, "x"), 0.003, s, place)
    # Two plates, one tucked under the other.
    k.add(b, PAINT, front([(-0.024, 0.060), (0.040, 0.064), (0.088, 0.020), (0.092, -0.046), (0.046, -0.020), (-0.016, 0.030)], -0.074, 0.074, 0.12), 0.009, s, place)
    k.add(b, TRIM, side([(-0.058, -0.030), (0.058, -0.030), (0.040, -0.120), (-0.040, -0.120)], 0.046, 0.078, 0.14), 0.007, s, place)


# ---- Arms: upper arm, forearm and hand ------------------------------------------------------
# Fingers, from the thumb's side to the little one: where they start across the palm, and how long they are; how long
# their three bones are, and how far each is bent when the hand does nothing. (src/fingers.rs reads all of it off the bones.)
FINGERS = [(0.033, 0.95), (0.011, 1.0), (-0.011, 0.97), (-0.033, 0.82)]
BONES = [(0.044, 14), (0.034, 34), (0.028, 50)]
THUMB = [(0.046, 24), (0.036, 44)]


def digit(k, b, name, s, place, start, way, bones, wide, thick, g):
    """One finger: its bones one after the other from `start`, along `way` across the palm and more and more into it."""
    at, side_ = np.array(start), np.array([-way[1], way[0], 0.0])
    for j, (long, bend) in enumerate(bones):
        a = math.radians(bend)
        d, n = np.array([way[0] * math.cos(a), way[1] * math.cos(a), -math.sin(a)]), np.array([way[0] * math.sin(a), way[1] * math.sin(a), math.cos(a)])
        end, bone = at + d * long, "%s%s%d_" % (b, name, j)
        k.digits.append((bone, tuple(at)))
        thin = 1 - 0.10 * j
        tip = 0.72 if j == len(bones) - 1 else 0.96
        pts = [tuple(p + side_ * u * wide * thin * q + n * v * thick * thin * q) for p, q in ((at - d * 0.003 * g, 1.0), (end, tip)) for u in (-1, 1) for v in (-1, 1)]
        k.add(bone, FRAME, pts, 0, s, place)
        at = end


def hand(k, b, s, place, y, g):
    """A palm, four fingers and a thumb, each of bones of its own; `g`: its size. All rubber: it has to hold a ball."""
    k.add(b, TRIM, side([(-0.040 * g, y), (0.040 * g, y), (0.044 * g, y - 0.076 * g), (-0.044 * g, y - 0.076 * g)], 0.004 * g, 0.026 * g, 0.12), 0.004, s, place)
    k.add(b, FRAME, side([(-0.038 * g, y + 0.004), (0.038 * g, y + 0.004), (0.043 * g, y - 0.080 * g), (-0.043 * g, y - 0.080 * g)], -0.018 * g, 0.010 * g), 0.003, s, place)
    # (On its back a bar that lights up once the ball is theirs.)
    k.add(b, LIGHT, side([(-0.035 * g, y - 0.022 * g), (0.035 * g, y - 0.022 * g), (0.036 * g, y - 0.050 * g), (-0.036 * g, y - 0.050 * g)], 0.020 * g, 0.035 * g, 0.08), 0, s, place, free=True)
    k.digits = []
    for i, (x, long) in enumerate(FINGERS):
        digit(k, b, "f%d" % i, s, place, (x * g, y - 0.076 * g, -0.004 * g), (0, -1), [(q * long * g, a) for q, a in BONES], 0.0098 * g, 0.0092 * g, g)
    digit(k, b, "t", s, place, (0.034 * g, y - 0.022 * g, -0.006 * g), (0.70, -0.714), [(q * g, a) for q, a in THUMB], 0.0112 * g, 0.0105 * g, g)


def arm_stock(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.036, 0.036, -0.034, 0.036), 0.0, (-0.042, 0.042, -0.038, 0.040)), 0.004, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.040, 0.044, "z"), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.026, 0.028, -0.026, 0.028), -L, (-0.034, 0.034, -0.030, 0.032)), 0.004, s, place)
    k.add(f, PAINT, side([(-0.050, -L - 0.050), (0.044, -L - 0.050), (0.040, -L - F + 0.034), (-0.034, -L - F + 0.034), (-0.062, -L - 0.110)], -0.034, 0.056, 0.10), 0.008, s, place)
    k.add(f, TRIM, side([(-0.040, -L - 0.066), (0.034, -L - 0.066), (0.030, -L - 0.150), (-0.040, -L - 0.150)], 0.050, 0.074, 0.16), 0.005, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.08)


def arm_slab(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.054, 0.054, -0.052, 0.054), 0.0, (-0.062, 0.062, -0.056, 0.060)), 0.004, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.056, 0.062, "z"), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.040, 0.042, -0.040, 0.042), -L, (-0.050, 0.050, -0.044, 0.048)), 0.004, s, place)
    k.add(f, PAINT, fr(-L - F + 0.020, (-0.080, 0.084, -0.066, 0.090), -L - 0.040, (-0.074, 0.076, -0.056, 0.080)), 0.014, s, place)
    k.add(f, TRIM, side([(-0.056, -L - 0.060), (0.056, -L - 0.060), (0.064, -L - F + 0.050), (-0.060, -L - F + 0.050)], 0.082, 0.122, 0.12), 0.009, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.36)


def arm_blade(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.026, 0.026, -0.024, 0.026), 0.0, (-0.032, 0.032, -0.030, 0.032)), 0.003, s, place)
    k.add(u, PAINT, fr(-L + 0.070, (-0.032, 0.034, -0.028, 0.036), -0.110, (-0.036, 0.038, -0.032, 0.040)), 0.006, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.031, 0.034, "z"), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.020, 0.022, -0.020, 0.022), -L, (-0.026, 0.026, -0.024, 0.026)), 0.003, s, place)
    k.add(f, PAINT, side([(0.036, -L - 0.040), (0.032, -L - F + 0.030), (-0.022, -L - F + 0.030), (-0.050, -L - 0.090), (-0.100, -L + 0.050), (-0.030, -L - 0.036)][:4] + [(-0.036, -L - 0.040)], -0.026, 0.042, 0.12), 0.006, s, place)
    k.add(f, TRIM, side([(-0.040, -L - 0.110), (-0.034, -L - 0.050), (-0.104, -L + 0.060)], -0.006, 0.020), 0.003, s, place, free=True)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.12)


def arm_curve(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.024, 0.024, -0.022, 0.024), 0.0, (-0.030, 0.030, -0.028, 0.030)), 0.003, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.030, 0.032, "z"), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.020, 0.022, -0.020, 0.022), -L, (-0.024, 0.024, -0.022, 0.024)), 0.003, s, place)
    # A gauntlet that opens towards the hand.
    k.add(f, PAINT, fr(-L - F + 0.018, (-0.050, 0.052, -0.040, 0.056), -L - 0.050, (-0.028, 0.030, -0.024, 0.032)), 0.008, s, place)
    k.add(f, TRIM, side([(-0.024, -L - 0.080), (0.024, -L - 0.080), (0.036, -L - F + 0.040), (-0.036, -L - F + 0.040)], 0.034, 0.066, 0.12), 0.005, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.0)


# ---- Heads: y is the top of the neck ----------------------------------------------------------
def neck(k, y0, y, r=0.040):
    k.add("chest", FRAME, disc((-0.005, 0.5 * (y0 + y) + 0.012, 0), r, 0.5 * (y - y0) + 0.022, "y", 8), 0.003)


def head_ram(k, y):
    """A long brow over a face that is only shade."""
    k.add("head", FRAME, fr(y + 0.004, (-0.070, 0.060, -0.054, 0.054), y + 0.120, (-0.086, 0.076, -0.072, 0.072)), 0.006)
    k.add("head", PAINT, side([(-0.110, y + 0.104), (0.110, y + 0.080), (0.214, y + 0.092), (0.206, y + 0.140), (0.050, y + 0.226), (-0.090, y + 0.230), (-0.136, y + 0.180)], -0.092, 0.092), 0.012)
    k.add("head", TRIM, side([(0.034, y - 0.014), (0.088, y - 0.004), (0.112, y + 0.052), (0.040, y + 0.056)], -0.046, 0.046), 0.007)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.104, y + 0.016), (-0.010, y + 0.006), (0.040, y + 0.070), (0.020, y + 0.100), (-0.114, y + 0.100)], 0.058, 0.098, 0.12), 0.007, s)


def head_cage(k, y):
    """The old game's helmet, squared off, bars and all, and nobody in it."""
    k.add("head", FRAME, fr(y + 0.004, (-0.070, 0.066, -0.060, 0.060), y + 0.150, (-0.080, 0.080, -0.080, 0.080)), 0.006)
    k.add("head", PAINT, side([(-0.128, y + 0.120), (0.118, y + 0.124), (0.122, y + 0.170), (0.060, y + 0.236), (-0.080, y + 0.240), (-0.140, y + 0.190)], -0.104, 0.104), 0.020)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.128, y + 0.030), (0.010, y + 0.010), (0.040, y + 0.060), (0.034, y + 0.130), (-0.138, y + 0.130)], 0.070, 0.112, 0.10), 0.012, s)
        # (Two uprights, from inside one bar to inside the other.)
        k.add("head", TRIM, side([(0.143, y + 0.002), (0.155, y + 0.002), (0.155, y + 0.060), (0.143, y + 0.060)], 0.018, 0.034), 0.001, s)
    # Two bars, each bent round the face out of one piece: where it bends its lengths share an end.
    for v, back in ((-0.004, 0.026), (0.050, 0.010)):
        half = [((0.000, 0.102), (0.000, 0.084), back), ((0.116, 0.102), (0.107, 0.084), 0), ((0.158, 0.062), (0.140, 0.053), 0)]
        ends = [[(x, y + v + up + h, side_ * z) for h in (0, 0.018) for x, z in (o, n)] for side_, row in ((1, half), (-1, half[::-1])) for o, n, up in row]
        for a, b in zip(ends, ends[1:]):
            k.add("head", TRIM, a + b, 0.001)
    k.add("head", TRIM, side([(-0.120, y + 0.238), (0.050, y + 0.234), (0.116, y + 0.178), (0.134, y + 0.184), (0.066, y + 0.256), (-0.110, y + 0.258)], -0.020, 0.020), 0.005)


def head_drum(k, y):
    """A drum with a grille for a face: five slats and the dark behind them."""
    k.add("head", FRAME, fr(y + 0.004, (-0.070, 0.060, -0.050, 0.050), y + 0.070, (-0.086, 0.076, -0.070, 0.070)), 0.006)
    k.add("head", PAINT, front([(-0.062, y + 0.046), (0.062, y + 0.046), (0.108, y + 0.092), (0.108, y + 0.172), (0.062, y + 0.218), (-0.062, y + 0.218), (-0.108, y + 0.172), (-0.108, y + 0.092)], -0.110, 0.076), 0.012)
    k.add("head", FRAME, front([(-0.056, y + 0.056), (0.056, y + 0.056), (0.096, y + 0.096), (0.096, y + 0.168), (0.056, y + 0.208), (-0.056, y + 0.208), (-0.096, y + 0.168), (-0.096, y + 0.096)], 0.070, 0.096), 0.005)
    for i, w in enumerate((0.050, 0.078, 0.090, 0.078, 0.050)):
        v = y + 0.066 + 0.029 * i
        k.add("head", METAL, side([(0.090, v), (0.114, v - 0.006), (0.120, v + 0.004), (0.090, v + 0.016)], -w, w), 0.003)
    k.add("head", PAINT, side([(-0.020, y + 0.214), (0.150, y + 0.196), (0.146, y + 0.216), (0.040, y + 0.246), (-0.100, y + 0.246)], -0.074, 0.074), 0.007)
    for s in (1, -1):
        k.add("head", TRIM, disc((-0.024, y + 0.130, 0.116), 0.044, 0.016, "z", 8), 0.005, s)


def head_crest(k, y):
    """Two cheeks that close into a beak under a tall fin."""
    k.add("head", FRAME, fr(y + 0.004, (-0.064, 0.060, -0.046, 0.046), y + 0.150, (-0.080, 0.080, -0.062, 0.062)), 0.006)
    k.add("head", TRIM, side([(-0.190, y + 0.216), (-0.120, y + 0.100), (0.060, y + 0.120), (0.150, y + 0.074), (0.160, y + 0.092), (0.074, y + 0.250), (-0.120, y + 0.320)], -0.016, 0.016), 0.005, free=True)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.110, y + 0.094), (0.030, y + 0.098), (0.134, y + 0.064), (0.112, y + 0.140), (0.020, y + 0.208), (-0.090, y + 0.202)], 0.018, 0.082, 0.16), 0.009, s)
        k.add("head", PAINT, side([(-0.080, y + 0.016), (0.080, y - 0.016), (0.116, y + 0.040), (0.020, y + 0.072), (-0.090, y + 0.078)], 0.018, 0.070, 0.16), 0.008, s)


def head_hare(k, y):
    """Two tall aerials, laid back as it runs, and a plain mask."""
    k.add("head", FRAME, fr(y + 0.004, (-0.060, 0.056, -0.046, 0.046), y + 0.130, (-0.076, 0.078, -0.066, 0.066)), 0.006)
    k.add("head", PAINT, side([(-0.110, y + 0.110), (0.106, y + 0.112), (0.112, y + 0.136), (0.040, y + 0.196), (-0.080, y + 0.200), (-0.120, y + 0.160)], -0.080, 0.080), 0.012)
    k.add("head", PAINT, side([(0.010, y - 0.010), (0.086, y - 0.008), (0.140, y + 0.050), (0.112, y + 0.096), (0.010, y + 0.098)], -0.052, 0.052), 0.010)
    k.add("head", TRIM, side([(0.080, y - 0.004), (0.094, y - 0.004), (0.150, y + 0.052), (0.120, y + 0.102), (0.100, y + 0.096)], -0.013, 0.013), 0.004)
    for s in (1, -1):
        k.add("head", PAINT, [(x, v, z) for x, v in ((-0.040, y + 0.130), (0.030, y + 0.146)) for z in (0.078, 0.102)] + [(x, v, z) for x, v in ((-0.176, y + 0.330), (-0.110, y + 0.350)) for z in (0.092, 0.112)] + [(x, v, z) for x, v in ((-0.220, y + 0.396),) for z in (0.098, 0.110)], 0.005, s, free=True)
        k.add("head", TRIM, disc((-0.004, y + 0.126, 0.090), 0.034, 0.016, "z", 8), 0.004, s)


def head_swept(k, y):
    """A whole mask, creased down the middle, with a tail of plates behind."""
    k.add("head", FRAME, fr(y + 0.004, (-0.058, 0.040, -0.034, 0.034), y + 0.118, (-0.074, 0.076, -0.056, 0.056)), 0.006)
    k.add("head", PAINT, [(0.120, y + 0.104, -0.030), (0.120, y + 0.104, 0.030), (0.060, y + 0.100, -0.078), (0.060, y + 0.100, 0.078), (-0.100, y + 0.092, -0.074), (-0.100, y + 0.092, 0.074), (0.030, y + 0.212, -0.040), (0.030, y + 0.212, 0.040), (-0.100, y + 0.206, -0.050), (-0.100, y + 0.206, 0.050), (-0.136, y + 0.160, -0.034), (-0.136, y + 0.160, 0.034)], 0.010)
    k.add("head", FRAME, side([(-0.120, y + 0.176), (-0.116, y + 0.146), (-0.250, y - 0.040), (-0.262, y - 0.030)], -0.014, 0.014), 0.003, free=True)
    for i, (x, v, w, h) in enumerate(((-0.172, y + 0.166, 0.052, 0.044), (-0.216, y + 0.086, 0.046, 0.046), (-0.254, y - 0.008, 0.034, 0.052))):
        k.add("head", TRIM if i % 2 else PAINT, side([(x - 0.030, v - h * 0.7), (x + 0.014, v - h), (x + 0.040, v + h * 0.6), (x - 0.006, v + h)], -w, w), 0.007, free=True)
    for s in (1, -1):
        # The mask: a cheek each side, meeting in the crease.
        cheek = side([(0.026, y - 0.004), (0.104, y - 0.030), (0.132, y + 0.030), (0.120, y + 0.090), (0.030, y + 0.090)], 0.002, 0.062, 0.24)
        k.add("head", PAINT, [(x - (0.022 if v > 0.01 else 0), h, v) for x, h, v in cheek], 0.006, s)
        k.add("head", TRIM, side([(-0.060, y + 0.050), (0.014, y + 0.040), (0.030, y + 0.104), (-0.076, y + 0.124)], 0.060, 0.086, 0.16), 0.006, s)


def head_block(k, y):
    """Low and wide: a brow and a jaw, shut like a vault."""
    k.add("head", FRAME, fr(y - 0.010, (-0.080, 0.080, -0.090, 0.090), y + 0.120, (-0.090, 0.092, -0.110, 0.110)), 0.006)
    k.add("head", PAINT, side([(-0.130, y + 0.078), (0.140, y + 0.066), (0.150, y + 0.112), (0.090, y + 0.178), (-0.100, y + 0.186), (-0.140, y + 0.150)], -0.132, 0.132), 0.016)
    k.add("head", PAINT, side([(0.000, y - 0.040), (0.118, y - 0.034), (0.132, y + 0.044), (0.000, y + 0.048)], -0.104, 0.104), 0.014)
    for z in (-0.050, 0, 0.050):
        k.add("head", FRAME, fr(y - 0.022, (0.108, 0.134, z - 0.012, z + 0.012), y + 0.026, (0.112, 0.140, z - 0.012, z + 0.012)), 0.003)
    for s in (1, -1):
        k.add("head", TRIM, side([(-0.110, y - 0.020), (-0.012, y - 0.020), (-0.012, y + 0.070), (-0.110, y + 0.070)], 0.090, 0.138, 0.12), 0.010, s)


def head_visor(k, y):
    """A dome of flats with dark glass right round the front."""
    k.add("head", FRAME, fr(y + 0.004, (-0.064, 0.066, -0.050, 0.050), y + 0.080, (-0.084, 0.080, -0.072, 0.072)), 0.006)
    # (The dark behind the glass, up into the dome and down into the jaw: nothing is to be seen through between them.)
    k.add("head", FRAME, [(x, v, z) for v in (y + 0.030, y + 0.145) for x, w in ((0.084, 0.060), (0.048, 0.090), (-0.072, 0.090), (-0.112, 0.052)) for z in (-w, w)], 0.002)
    # A ring of eight corners, smaller by `q` round `c`: flat faces between any two of them. (Not without a bevel: the scene
    # would paint it as if it stood somewhere else.)
    ring = lambda c, q, v, at: [(c + (x - c) * q, v, s * z * q) for x, z in at for s in (-1, 1)]  # noqa: E731
    k.add("head", PAINT, [p for v, q in ((y + 0.132, 1.0), (y + 0.180, 0.90), (y + 0.226, 0.48)) for p in ring(-0.016, q, v, ((-0.128, 0.052), (-0.078, 0.098), (0.054, 0.098), (0.104, 0.052)))], 0.003)
    k.add("head", GLASS, [(x + (0.006 if v > y + 0.1 else 0), v, z) for v in (y + 0.048, y + 0.128) for x, w in ((0.110, 0.046), (0.052, 0.093), (-0.010, 0.093)) for z in (-w, w)], 0.003)
    k.add("head", PAINT, [p for v, q in ((y - 0.012, 0.84), (y + 0.044, 1.0)) for p in ring(-0.030, q, v, ((0.112, 0.044), (0.050, 0.096), (-0.110, 0.092), (-0.126, 0.050)))], 0.003)
    for s in (1, -1):
        k.add("head", TRIM, side([(-0.110, y + 0.040), (-0.030, y + 0.040), (-0.014, y + 0.150), (-0.130, y + 0.160)], 0.088, 0.112, 0.14), 0.006, s)


# ---- Six more sets, from a brawler to a diva ---------------------------------------------------
# (Every one of these has the same few shapes in it and nothing else: `src/forge_sets.rs` is this, line by line.)
# The brute: no neck, two exhausts on its back and forearms like anvils.
def core_brute(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.080, 0.085, -0.115, 0.115), w + 0.140, (-0.100, 0.100, -0.155, 0.155)), 0.006)
    k.add(c, FRAME, fr(w + 0.110, (-0.120, 0.110, -0.200, 0.200), y + 0.060, (-0.125, 0.100, -z + 0.03, z - 0.03)), 0.006)
    k.add(c, PAINT, front([(-0.150, y - 0.250), (0.150, y - 0.250), (0.255, y - 0.020), (0.200, y + 0.120), (-0.200, y + 0.120), (-0.255, y - 0.020)], -0.090, -0.240, 0.12), 0.016)
    k.add(c, PAINT, front([(-0.190, y - 0.150), (0.190, y - 0.150), (0.258, y - 0.040), (0.236, y + 0.082), (-0.236, y + 0.082), (-0.258, y - 0.040)], 0.070, 0.222, 0.14), 0.016)
    for s in (1, -1):
        k.add(c, TRIM, front([(0.006, y - 0.214), (0.110, y - 0.214), (0.140, y - 0.156), (0.006, y - 0.156)], 0.060, 0.170, 0.10), 0.008, s)
        k.add(c, PAINT, front([(0.006, y - 0.282), (0.086, y - 0.282), (0.106, y - 0.222), (0.006, y - 0.222)], 0.050, 0.150, 0.10), 0.008, s)
        k.add(c, PAINT, front([(0.060, y + 0.070), (0.250, y + 0.070), (0.200, y + 0.126), (0.080, y + 0.190)], -0.150, 0.060, 0.10), 0.012, s)
        k.add(c, METAL, fr(y + 0.020, (-0.280, -0.228, 0.150, 0.202), y + 0.220, (-0.286, -0.234, 0.150, 0.202)), 0.008, s, free=True)
        k.add(c, TRIM, fr(y + 0.206, (-0.294, -0.226, 0.142, 0.210), y + 0.246, (-0.294, -0.226, 0.142, 0.210)), 0.006, s, free=True)


def shoulder_brute(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.084, 0.072, "x"), 0.004, s, place)
    k.add(b, PAINT, side([(-0.162, -0.010), (-0.112, 0.128), (0.100, 0.128), (0.162, 0.000), (0.116, -0.156), (-0.116, -0.156)], 0.010, 0.204, 0.22), 0.018, s, place)
    k.add(b, TRIM, front([(-0.020, 0.100), (0.060, 0.146), (0.130, 0.128), (0.212, 0.020), (0.180, 0.000), (0.020, 0.060)], -0.034, 0.034), 0.008, s, place)


def arm_brute(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.052, 0.052, -0.050, 0.052), 0, (-0.062, 0.062, -0.056, 0.060)), 0.004, s, place)
    k.add(u, PAINT, fr(-L + 0.070, (-0.060, 0.064, -0.054, 0.066), -0.130, (-0.072, 0.076, -0.060, 0.078)), 0.010, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.058, 0.064), 0.004, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.042, 0.044, -0.042, 0.044), -L, (-0.050, 0.050, -0.044, 0.048)), 0.004, s, place)
    k.add(f, PAINT, side([(-0.080, -L - 0.046), (0.080, -L - 0.046), (0.112, -L - 0.165), (0.098, -L - F + 0.016), (-0.094, -L - F + 0.016), (-0.112, -L - 0.165)], -0.076, 0.100, 0.10), 0.014, s, place)
    k.add(f, TRIM, side([(-0.066, -L - 0.080), (0.066, -L - 0.080), (0.082, -L - 0.190), (-0.082, -L - 0.190)], 0.094, 0.126, 0.16), 0.008, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.36)


def hips_brute(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.065, (-0.080, 0.080, -z - 0.015, z + 0.015), w + 0.01, (-0.085, 0.088, -0.125, 0.125)), 0.005)
    k.add("pelvis", PAINT, front([(-0.040, y - 0.125), (0.040, y - 0.125), (0.086, y + 0.040), (-0.086, y + 0.040)], 0.050, 0.126, 0.12), 0.010)
    k.add("pelvis", PAINT, fr(y - 0.078, (-0.142, -0.050, -0.105, 0.105), y + 0.042, (-0.146, -0.050, -0.135, 0.135)), 0.012)
    # A champion's belt.
    k.add("pelvis", TRIM, fr(y + 0.046, (-0.136, 0.130, -0.166, 0.166), y + 0.102, (-0.132, 0.126, -0.156, 0.156)), 0.010)
    k.add("pelvis", METAL, front([(-0.056, y + 0.026), (0.056, y + 0.026), (0.080, y + 0.074), (0.056, y + 0.122), (-0.056, y + 0.122), (-0.080, y + 0.074)], 0.110, 0.158, 0.12), 0.006)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.086, y - 0.080), (0.076, y - 0.080), (0.104, y + 0.044), (-0.108, y + 0.044)], z + 0.020, z + 0.102, 0.12), 0.012, s)


def leg_brute(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.050, 0.050, z - 0.046, z + 0.050), n, (-0.052, 0.054, z - 0.050, z + 0.054)), 0.004, s)
    k.add(g, PAINT, fr(a + 0.020, (-0.098, 0.104, z - 0.080, z + 0.100), n - 0.062, (-0.086, 0.100, z - 0.076, z + 0.094)), 0.014, s)
    for d in (0.060, 0.150):
        k.add(g, TRIM, fr(a + d, (-0.104, 0.112, z - 0.086, z + 0.108), a + d + 0.032, (-0.102, 0.110, z - 0.085, z + 0.106)), 0.005, s)
    k.add(g, METAL, disc((0, n, z), 0.056, 0.076), 0.004, s)
    k.add(g, PAINT, side([(0.036, n - 0.056), (0.120, n - 0.052), (0.142, n + 0.010), (0.108, n + 0.072), (0.036, n + 0.062)], z - 0.066, z + 0.084, 0.16), 0.012, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.056, 0.050, z - 0.052, z + 0.056), h, (-0.066, 0.066, z - 0.060, z + 0.062)), 0.004, s)
    k.add(t, PAINT, fr(n + 0.066, (-0.084, 0.104, z - 0.076, z + 0.098), h - 0.052, (-0.102, 0.136, z - 0.084, z + 0.122)), 0.016, s)


def foot_brute(k, b, z, s):
    k.add(b, SOLE, fr(0.018, (-0.142, 0.205, z - 0.082, z + 0.098), 0.060, (-0.147, 0.200, z - 0.085, z + 0.101)), 0.007, s)
    k.add(b, METAL, side([(0.112, 0.058), (0.206, 0.058), (0.198, 0.104), (0.140, 0.130), (0.112, 0.130)], z - 0.080, z + 0.096, 0.06), 0.010, s)
    k.add(b, PAINT, side([(-0.144, 0.058), (0.110, 0.058), (0.104, 0.134), (0.050, 0.168), (-0.060, 0.168), (-0.136, 0.144)], z - 0.074, z + 0.090, 0.06), 0.010, s)
    k.add(b, FRAME, fr(0.055, (-0.050, 0.040, z - 0.056, z + 0.066), 0.172, (-0.050, 0.036, z - 0.050, z + 0.060)), 0.005, s)
    studs(k, b, z, s, (-0.110, 0.020, 0.150), 0.060)


# The guard: a knight in plates that overlap, with a shield on each shoulder.
def core_guard(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.066, 0.068, -0.095, 0.095), w + 0.140, (-0.080, 0.084, -0.126, 0.126)), 0.005)
    k.add(c, FRAME, fr(w + 0.110, (-0.100, 0.090, -0.150, 0.150), y + 0.050, (-0.105, 0.080, -z + 0.03, z - 0.03)), 0.006)
    k.add(c, TRIM, front([(-0.072, y - 0.300), (0.072, y - 0.300), (0.108, y - 0.226), (-0.108, y - 0.226)], 0.050, 0.134, 0.10), 0.008)
    k.add(c, PAINT, front([(-0.120, y - 0.230), (0.120, y - 0.230), (0.200, y - 0.030), (0.170, y + 0.098), (-0.170, y + 0.098), (-0.200, y - 0.030)], -0.080, -0.186, 0.12), 0.012)
    k.add(c, TRIM, front([(-0.096, y + 0.056), (0.096, y + 0.056), (0.120, y + 0.130), (-0.120, y + 0.130)], 0.056, 0.112, 0.10), 0.008)
    for s in (1, -1):
        # (Two flat cheeks that meet in a keel: what hits it goes past.)
        k.add(c, PAINT, slant([(0.060, y - 0.226), (0.136, y - 0.226), (0.206, y - 0.060), (0.136, y + 0.072), (0.060, y + 0.072)], 0.001, 0.190, 0.22, -0.040, 0.010), 0.010, s)
        k.add(c, PAINT, side([(-0.126, y + 0.060), (0.058, y + 0.060), (0.058, y + 0.126), (-0.126, y + 0.166)], 0.104, 0.136, 0.10), 0.007, s)


def shoulder_guard(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.062, 0.056, "x"), 0.004, s, place)
    k.add(b, PAINT, front([(-0.030, 0.072), (0.084, 0.096), (0.112, 0.040), (-0.030, 0.036)], -0.104, 0.104), 0.009, s, place)
    k.add(b, PAINT, side([(-0.086, 0.140), (0.086, 0.140), (0.124, 0.060), (0.108, -0.150), (0.000, -0.236), (-0.108, -0.150), (-0.124, 0.060)], 0.106, 0.146, 0.10), 0.009, s, place)
    k.add(b, TRIM, side([(-0.092, 0.118), (0.092, 0.118), (0.084, 0.160), (-0.084, 0.160)], 0.102, 0.152), 0.006, s, place)


def arm_guard(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.040, 0.040, -0.038, 0.040), 0, (-0.046, 0.046, -0.042, 0.044)), 0.004, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.046, 0.050), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.030, 0.032, -0.030, 0.032), -L, (-0.038, 0.038, -0.034, 0.036)), 0.004, s, place)
    k.add(f, TRIM, fr(-L - F + 0.030, (-0.046, 0.048, -0.040, 0.046), -L - 0.050, (-0.052, 0.054, -0.042, 0.046)), 0.007, s, place)
    k.add(f, PAINT, side([(-0.060, -L + 0.030), (0.060, -L + 0.030), (0.090, -L - 0.050), (0.060, -L - F + 0.050), (0.000, -L - F + 0.010), (-0.060, -L - F + 0.050), (-0.090, -L - 0.050)], 0.048, 0.088, 0.18), 0.008, s, place)
    k.add(f, TRIM, side([(-0.018, -L - 0.070), (0.018, -L - 0.070), (0.026, -L - 0.096), (0.000, -L - 0.130), (-0.026, -L - 0.096)], 0.084, 0.102, 0.20), 0.003, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.16)


def hips_guard(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.055, (-0.066, 0.066, -z - 0.005, z + 0.005), w + 0.01, (-0.068, 0.070, -0.104, 0.104)), 0.004)
    k.add("pelvis", PAINT, fr(y + 0.034, (-0.112, 0.108, -0.134, 0.134), y + 0.094, (-0.104, 0.100, -0.122, 0.122)), 0.009)
    k.add("pelvis", TRIM, front([(-0.046, y - 0.175), (0.000, y - 0.205), (0.046, y - 0.175), (0.060, y + 0.050), (-0.060, y + 0.050)], 0.070, 0.116, 0.08), 0.007)
    k.add("pelvis", PAINT, fr(y - 0.095, (-0.122, -0.040, -0.084, 0.084), y + 0.032, (-0.118, -0.040, -0.110, 0.110)), 0.010)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.066, y - 0.135), (0.066, y - 0.135), (0.092, y - 0.030), (0.074, y + 0.064), (-0.074, y + 0.064), (-0.092, y - 0.030)], z + 0.040, z + 0.096, 0.14), 0.009, s)


def leg_guard(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.036, 0.038, z - 0.034, z + 0.036), n, (-0.044, 0.046, z - 0.042, z + 0.044)), 0.004, s)
    # One plate from the instep to over the knee.
    k.add(g, PAINT, side([(-0.020, a + 0.016), (0.060, a + 0.010), (0.104, n - 0.100), (0.098, n + 0.060), (0.046, n + 0.078), (-0.014, n - 0.060)], z - 0.058, z + 0.068, 0.10), 0.010, s)
    k.add(g, TRIM, side([(0.052, a + 0.040), (0.072, a + 0.040), (0.118, n - 0.090), (0.112, n + 0.030), (0.092, n - 0.020)], z - 0.011, z + 0.019), 0.005, s)
    k.add(g, TRIM, fr(a + 0.060, (-0.070, -0.014, z - 0.046, z + 0.054), n - 0.100, (-0.092, -0.014, z - 0.050, z + 0.060)), 0.008, s)
    k.add(g, METAL, disc((0, n, z), 0.046, 0.063), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.042, 0.034, z - 0.037, z + 0.039), h, (-0.054, 0.054, z - 0.050, z + 0.050)), 0.004, s)
    k.add(t, PAINT, fr(n + 0.090, (-0.056, 0.080, z - 0.062, z + 0.072), n + 0.215, (-0.064, 0.096, z - 0.068, z + 0.084)), 0.010, s)
    k.add(t, PAINT, fr(n + 0.222, (-0.074, 0.106, z - 0.074, z + 0.094), h - 0.060, (-0.072, 0.108, z - 0.074, z + 0.090)), 0.010, s)


def foot_guard(k, b, z, s):
    k.add(b, SOLE, fr(0.018, (-0.116, 0.192, z - 0.058, z + 0.064), 0.046, (-0.120, 0.186, z - 0.060, z + 0.067)), 0.005, s)
    # A shoe of scales, the next one always under the last.
    k.add(b, PAINT, side([(0.100, 0.046), (0.190, 0.044), (0.186, 0.066), (0.108, 0.100)], z - 0.056, z + 0.062, 0.08), 0.007, s)
    k.add(b, TRIM, side([(0.050, 0.046), (0.108, 0.046), (0.104, 0.104), (0.056, 0.128)], z - 0.060, z + 0.066, 0.06), 0.007, s)
    k.add(b, PAINT, side([(0.000, 0.046), (0.056, 0.046), (0.052, 0.132), (0.010, 0.158)], z - 0.058, z + 0.064, 0.06), 0.007, s)
    k.add(b, PAINT, side([(-0.120, 0.046), (-0.030, 0.046), (-0.030, 0.124), (-0.104, 0.142)], z - 0.052, z + 0.058, 0.06), 0.007, s)
    k.add(b, FRAME, fr(0.045, (-0.036, 0.036, z - 0.042, z + 0.046), 0.152, (-0.036, 0.034, z - 0.038, z + 0.042)), 0.004, s)
    studs(k, b, z, s, (-0.090, 0.060, 0.150), 0.040)


# The raptor: ribs, claws, a tail, and a second shin behind the first.
def core_raptor(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.044, 0.046, -0.058, 0.058), w + 0.180, (-0.058, 0.062, -0.082, 0.082)), 0.004)
    k.add(c, FRAME, fr(w + 0.140, (-0.072, 0.064, -0.094, 0.094), y + 0.040, (-0.074, 0.050, -z + 0.03, z - 0.03)), 0.005)
    k.add(c, PAINT, front([(-0.050, y - 0.215), (0.050, y - 0.215), (0.142, y + 0.000), (0.116, y + 0.064), (-0.116, y + 0.064), (-0.142, y + 0.000)], -0.054, -0.122, 0.14), 0.008)
    for s in (1, -1):
        k.add(c, PAINT, slant([(0.040, y - 0.116), (0.128, y - 0.126), (0.190, y - 0.040), (0.110, y + 0.060), (0.040, y + 0.060)], 0.001, 0.142, 0.30, -0.036, 0.014), 0.007, s)
        for d in (0.000, 0.046, 0.092):
            k.add(c, TRIM, side([(-0.030, y - 0.136 - d), (0.092 - 0.3 * d, y - 0.158 - d), (0.100 - 0.3 * d, y - 0.134 - d), (-0.030, y - 0.108 - d)], 0.014, 0.106 - 0.3 * d, 0.16), 0.004, s)
    for d in (0.000, 0.070, 0.140):
        k.add(c, TRIM, side([(-0.110, y + 0.060 - d), (-0.110, y + 0.004 - d), (-0.196 + 0.16 * d, y + 0.080 - d)], -0.014, 0.014), 0.003, 0, free=True)


def shoulder_raptor(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.048, 0.043, "x"), 0.003, s, place)
    k.add(b, PAINT, side([(0.090, 0.020), (0.050, 0.072), (-0.070, 0.082), (-0.112, 0.050), (-0.040, -0.084), (0.050, -0.070)], 0.010, 0.088, 0.26), 0.008, s, place)
    k.add(b, TRIM, front([(0.030, 0.070), (0.074, 0.046), (0.108, 0.168)], -0.052, -0.022), 0.003, s, place, free=True)
    k.add(b, TRIM, front([(0.034, 0.066), (0.072, 0.044), (0.096, 0.130)], 0.010, 0.036), 0.003, s, place, free=True)


def arm_raptor(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.028, 0.028, -0.026, 0.028), 0, (-0.034, 0.034, -0.032, 0.034)), 0.003, s, place)
    k.add(u, PAINT, fr(-L + 0.070, (-0.034, 0.036, -0.030, 0.038), -0.110, (-0.042, 0.044, -0.036, 0.046)), 0.006, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.034, 0.037), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.022, 0.024, -0.022, 0.024), -L, (-0.028, 0.028, -0.026, 0.028)), 0.003, s, place)
    k.add(f, PAINT, side([(0.044, -L - 0.036), (0.050, -L - 0.110), (0.030, -L - F + 0.024), (-0.024, -L - F + 0.024), (-0.056, -L - 0.110), (-0.040, -L - 0.036)], -0.030, 0.048, 0.14), 0.007, s, place)
    for d in (0.000, 0.062):
        k.add(f, TRIM, side([(-0.036, -L - 0.096 - d), (-0.036, -L - 0.042 - d), (-0.126 + 0.3 * d, -L + 0.040 - d)], 0.000, 0.022), 0.003, s, place, free=True)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.12)


def hips_raptor(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.040, (-0.048, 0.050, -z, z), w + 0.01, (-0.048, 0.050, -0.066, 0.066)), 0.004)
    k.add("pelvis", PAINT, front([(0.000, y - 0.110), (0.060, y + 0.030), (0.052, y + 0.078), (-0.052, y + 0.078), (-0.060, y + 0.030)], 0.036, 0.098, 0.14), 0.007)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.100, y + 0.030), (-0.020, y - 0.050), (0.050, y - 0.010), (0.060, y + 0.066), (-0.060, y + 0.084)], z + 0.004, z + 0.050, 0.18), 0.007, s)
    # A tail to steer with.
    k.add("pelvis", PAINT, side([(-0.040, y + 0.072), (-0.040, y - 0.024), (-0.170, y - 0.036), (-0.180, y + 0.026)], -0.046, 0.046), 0.007)
    k.add("pelvis", TRIM, side([(-0.176, y + 0.022), (-0.168, y - 0.034), (-0.290, y - 0.022), (-0.298, y + 0.014)], -0.032, 0.032), 0.005, 0, free=True)
    k.add("pelvis", PAINT, side([(-0.294, y + 0.012), (-0.286, y - 0.020), (-0.440, y + 0.040), (-0.436, y + 0.054)], -0.020, 0.020), 0.004, 0, free=True)


def leg_raptor(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.022, 0.026, z - 0.022, z + 0.024), n, (-0.030, 0.034, z - 0.032, z + 0.034)), 0.003, s)
    k.add(g, PAINT, side([(-0.016, a + 0.030), (0.036, a + 0.020), (0.066, n - 0.110), (0.050, n - 0.040), (-0.020, n - 0.060)], z - 0.036, z + 0.044, 0.14), 0.007, s)
    k.add(g, METAL, side([(-0.122, a + 0.150), (-0.092, a + 0.128), (-0.020, n - 0.070), (-0.040, n - 0.036)], z - 0.012, z + 0.018), 0.003, s)
    k.add(g, TRIM, side([(-0.010, a + 0.020), (-0.010, a + 0.070), (-0.134, a + 0.166), (-0.118, a + 0.110)], z - 0.022, z + 0.028, 0.10), 0.005, s)
    k.add(g, PAINT, side([(0.018, n - 0.044), (0.060, n - 0.030), (0.104, n + 0.074), (0.030, n + 0.050)], z - 0.034, z + 0.042, 0.16), 0.006, s)
    k.add(g, METAL, disc((0, n, z), 0.036, 0.043), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.034, 0.028, z - 0.030, z + 0.032), h, (-0.046, 0.046, z - 0.040, z + 0.040)), 0.003, s)
    k.add(t, PAINT, fr(n + 0.070, (-0.040, 0.050, z - 0.040, z + 0.048), h - 0.170, (-0.084, 0.100, z - 0.058, z + 0.082)), 0.010, s)
    k.add(t, PAINT, fr(h - 0.166, (-0.080, 0.096, z - 0.056, z + 0.078), h - 0.044, (-0.058, 0.068, z - 0.048, z + 0.062)), 0.010, s)


def foot_raptor(k, b, z, s):
    for dz in (-0.040, 0.002, 0.044):
        k.add(b, PAINT, side([(0.010, 0.026), (0.160, 0.014), (0.164, 0.036), (0.056, 0.092), (0.010, 0.092)], z + dz - 0.017, z + dz + 0.017, 0.06), 0.005, s)
        k.add(b, METAL, side([(0.152, 0.014), (0.222, 0.004), (0.156, 0.042)], z + dz - 0.009, z + dz + 0.009), 0.0, s)
    k.add(b, SOLE, side([(-0.120, 0.010), (-0.092, 0.008), (0.024, 0.040), (0.024, 0.086), (-0.040, 0.084)], z - 0.020, z + 0.022), 0.005, s)
    k.add(b, FRAME, disc((0.0, 0.122, z), 0.034, 0.033), 0.003, s)
    studs(k, b, z, s, (0.120, 0.064), 0.030)


# The ace: the hero of the show, jets on its back and skirts of plate.
def core_ace(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.056, 0.058, -0.078, 0.078), w + 0.150, (-0.070, 0.074, -0.108, 0.108)), 0.005)
    k.add(c, FRAME, fr(w + 0.110, (-0.090, 0.080, -0.130, 0.130), y + 0.050, (-0.095, 0.070, -z + 0.03, z - 0.03)), 0.006)
    k.add(c, GLASS, front([(-0.034, y - 0.250), (0.034, y - 0.250), (0.054, y - 0.206), (0.000, y - 0.166), (-0.054, y - 0.206)], 0.050, 0.128, 0.12), 0.006)
    k.add(c, PAINT, front([(-0.130, y - 0.126), (0.130, y - 0.126), (0.192, y - 0.030), (0.176, y + 0.066), (-0.176, y + 0.066), (-0.192, y - 0.030)], 0.050, 0.174, 0.12), 0.011)
    k.add(c, PAINT, fr(y - 0.176, (-0.190, -0.060, -0.116, 0.116), y + 0.084, (-0.182, -0.060, -0.144, 0.144)), 0.012)
    for s in (1, -1):
        for d in (0.000, 0.032):
            k.add(c, TRIM, fr(y - 0.196 + d, (0.030, 0.128, 0.050, 0.118 + 0.3 * d), y - 0.174 + d, (0.030, 0.134, 0.050, 0.122 + 0.3 * d)), 0.004, s)
        k.add(c, TRIM, front([(0.024, y + 0.050), (0.110, y + 0.062), (0.140, y + 0.130), (0.100, y + 0.130)], 0.020, 0.118, 0.06), 0.006, s)
        k.add(c, METAL, disc((-0.160, y - 0.186, 0.066), 0.036, 0.030, "y", 8), 0.004, s)
        k.add(c, TRIM, side([(-0.196, y + 0.030), (-0.160, y - 0.030), (-0.250, y + 0.230), (-0.300, y + 0.262)], 0.090, 0.112, 0.06), 0.004, s, free=True)


def shoulder_ace(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.056, 0.050, "x"), 0.004, s, place)
    k.add(b, PAINT, front([(-0.030, 0.086), (0.070, 0.126), (0.134, 0.108), (0.152, 0.040), (0.136, -0.104), (0.070, -0.104)], -0.104, 0.104, 0.06), 0.011, s, place)
    k.add(b, TRIM, fr(-0.150, (-0.080, 0.080, 0.070, 0.126), -0.102, (-0.094, 0.094, 0.066, 0.138)), 0.007, s, place)
    k.add(b, TRIM, front([(0.040, 0.108), (0.150, 0.094), (0.190, 0.150), (0.060, 0.140)], -0.020, 0.020), 0.005, s, place)


def arm_ace(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.036, 0.036, -0.034, 0.036), 0, (-0.042, 0.042, -0.038, 0.040)), 0.004, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.040, 0.044), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.026, 0.028, -0.026, 0.028), -L, (-0.034, 0.034, -0.030, 0.032)), 0.004, s, place)
    k.add(f, PAINT, fr(-L - F + 0.022, (-0.056, 0.058, -0.044, 0.064), -L - 0.050, (-0.046, 0.048, -0.036, 0.054)), 0.009, s, place)
    k.add(f, TRIM, side([(-0.026, -L - 0.020), (0.026, -L - 0.020), (0.046, -L - 0.130), (0.000, -L - F + 0.030), (-0.046, -L - 0.130)], 0.056, 0.092, 0.14), 0.006, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.10)


def hips_ace(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.050, (-0.060, 0.060, -z, z), w + 0.01, (-0.060, 0.062, -0.088, 0.088)), 0.004)
    k.add("pelvis", TRIM, front([(0.000, y - 0.136), (0.044, y - 0.040), (0.044, y + 0.086), (-0.044, y + 0.086), (-0.044, y - 0.040)], 0.050, 0.128, 0.14), 0.007)
    k.add("pelvis", PAINT, fr(y - 0.084, (-0.140, -0.050, -0.100, 0.100), y + 0.074, (-0.108, -0.040, -0.088, 0.088)), 0.009)
    for s in (1, -1):
        k.add("pelvis", PAINT, front([(0.050, y - 0.050), (0.150, y - 0.040), (0.140, y + 0.074), (0.050, y + 0.074)], 0.056, 0.114, 0.10), 0.007, s)
        k.add("pelvis", PAINT, side([(-0.084, y - 0.120), (0.062, y - 0.120), (0.078, y + 0.070), (-0.078, y + 0.070)], z + 0.044, z + 0.092, 0.10), 0.008, s)


def leg_ace(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.032, 0.034, z - 0.030, z + 0.032), n - 0.014, (-0.040, 0.042, z - 0.038, z + 0.040)), 0.004, s)
    k.add(g, PAINT, side([(-0.066, a + 0.034), (0.078, a + 0.016), (0.092, a + 0.090), (0.076, n - 0.060), (-0.030, n - 0.060), (-0.104, n - 0.170)], z - 0.056, z + 0.070, 0.12), 0.011, s)
    k.add(g, TRIM, side([(-0.040, a + 0.060), (0.040, a + 0.050), (0.030, n - 0.160), (-0.050, n - 0.170)], z + 0.060, z + 0.088, 0.16), 0.006, s)
    k.add(g, TRIM, side([(0.030, n - 0.052), (0.092, n - 0.044), (0.104, n + 0.044), (0.060, n + 0.100), (0.030, n + 0.056)], z - 0.044, z + 0.056, 0.16), 0.008, s)
    k.add(g, METAL, disc((0, n, z), 0.043, 0.050), 0.003, s)
    k.add(t, FRAME, fr(n - 0.01, (-0.038, 0.032, z - 0.033, z + 0.035), h, (-0.050, 0.050, z - 0.046, z + 0.046)), 0.004, s)
    k.add(t, PAINT, fr(n + 0.070, (-0.050, 0.066, z - 0.054, z + 0.060), h - 0.070, (-0.058, 0.084, z - 0.060, z + 0.070)), 0.010, s)


def foot_ace(k, b, z, s):
    k.add(b, SOLE, fr(0.018, (-0.120, 0.196, z - 0.056, z + 0.062), 0.044, (-0.124, 0.190, z - 0.058, z + 0.064)), 0.005, s)
    k.add(b, PAINT, side([(0.060, 0.044), (0.194, 0.044), (0.192, 0.074), (0.086, 0.126), (0.060, 0.126)], z - 0.058, z + 0.064, 0.10), 0.008, s)
    k.add(b, TRIM, side([(-0.020, 0.044), (0.058, 0.044), (0.064, 0.136), (0.000, 0.156)], z - 0.048, z + 0.054, 0.06), 0.006, s)
    k.add(b, PAINT, side([(-0.126, 0.044), (-0.024, 0.044), (-0.024, 0.118), (-0.100, 0.118)], z - 0.052, z + 0.058, 0.08), 0.007, s)
    k.add(b, FRAME, fr(0.045, (-0.034, 0.040, z - 0.038, z + 0.040), 0.146, (-0.034, 0.038, z - 0.034, z + 0.036)), 0.004, s)
    studs(k, b, z, s, (-0.090, 0.070, 0.150), 0.038)


# The diva: a corset, puffed sleeves, gloves over the elbow and boots over the knee, on heels.
def core_diva(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.036, 0.038, -0.050, 0.050), w + 0.110, (-0.044, 0.048, -0.060, 0.060)), 0.004)
    k.add(c, FRAME, fr(w + 0.080, (-0.054, 0.052, -0.070, 0.070), y + 0.036, (-0.058, 0.042, -z + 0.03, z - 0.03)), 0.005)
    k.add(c, PAINT, front([(-0.046, y - 0.276), (0.046, y - 0.276), (0.104, y - 0.116), (-0.104, y - 0.116)], 0.000, 0.090, 0.10), 0.008)
    k.add(c, PAINT, front([(-0.046, y - 0.276), (0.046, y - 0.276), (0.116, y - 0.040), (0.094, y + 0.030), (-0.094, y + 0.030), (-0.116, y - 0.040)], -0.020, -0.100, 0.14), 0.009)
    k.add(c, TRIM, disc((-0.005, y + 0.076, 0), 0.050, 0.012, "y", 8), 0.003)
    for s in (1, -1):
        k.add(c, PAINT, slant([(0.020, y - 0.130), (0.092, y - 0.132), (0.148, y - 0.080), (0.112, y - 0.008), (0.030, y + 0.022)], 0.003, 0.116, 0.30, -0.016, 0.004), 0.008, s)
        k.add(c, TRIM, front([(0.016, y - 0.274), (0.030, y - 0.274), (0.062, y - 0.134), (0.042, y - 0.134)], 0.060, 0.102, 0.0), 0.003, s)
        k.add(c, TRIM, side([(-0.070, y + 0.034), (0.050, y + 0.026), (0.040, y + 0.058), (-0.060, y + 0.064)], 0.060, 0.120, 0.10), 0.005, s)


def shoulder_diva(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.042, 0.038, "x"), 0.003, s, place)
    k.add(b, PAINT, side([(-0.086, 0.016), (-0.056, 0.086), (0.056, 0.086), (0.086, 0.016), (0.054, -0.060), (-0.054, -0.060)], -0.016, 0.104, 0.30), 0.012, s, place)
    k.add(b, TRIM, fr(-0.094, (-0.046, 0.048, -0.040, 0.052), -0.056, (-0.052, 0.054, -0.040, 0.066)), 0.005, s, place)


def arm_diva(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.025, 0.025, -0.023, 0.025), 0, (-0.030, 0.030, -0.028, 0.030)), 0.003, s, place)
    k.add(u, PAINT, fr(-L + 0.030, (-0.032, 0.034, -0.028, 0.036), -L + 0.110, (-0.038, 0.040, -0.034, 0.042)), 0.006, s, place)
    k.add(u, TRIM, fr(-L + 0.106, (-0.046, 0.048, -0.042, 0.050), -L + 0.130, (-0.050, 0.052, -0.046, 0.054)), 0.004, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.031, 0.033), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.020, 0.022, -0.020, 0.022), -L, (-0.025, 0.025, -0.023, 0.025)), 0.003, s, place)
    k.add(f, PAINT, side([(-0.032, -L - 0.034), (0.034, -L - 0.034), (0.042, -L - 0.100), (0.028, -L - F + 0.030), (-0.026, -L - F + 0.030), (-0.042, -L - 0.100)], -0.028, 0.044, 0.16), 0.008, s, place)
    k.add(f, TRIM, fr(-L - F + 0.008, (-0.034, 0.036, -0.030, 0.038), -L - F + 0.028, (-0.036, 0.038, -0.032, 0.040)), 0.004, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.02)


def hips_diva(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.040, (-0.056, 0.054, -z, z), w + 0.01, (-0.040, 0.042, -0.054, 0.054)), 0.004)
    k.add("pelvis", TRIM, front([(0.000, y - 0.112), (0.050, y + 0.020), (0.036, y + 0.090), (-0.036, y + 0.090), (-0.050, y + 0.020)], 0.034, 0.088, 0.14), 0.006)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.110, y - 0.056), (0.030, y - 0.060), (0.074, y + 0.014), (0.036, y + 0.090), (-0.060, y + 0.098), (-0.126, y + 0.030)], 0.030, z + 0.064, 0.30), 0.011, s)
        # A flounce at the waist.
        k.add("pelvis", TRIM, front([(0.040, y + 0.084), (0.066, y + 0.100), (0.196, y + 0.030), (0.186, y + 0.008), (0.120, y + 0.036)], -0.096, 0.070, 0.10), 0.005, s)
        # And a bow behind.
        k.add("pelvis", TRIM, front([(0.010, y + 0.062), (0.122, y + 0.118), (0.136, y + 0.010), (0.010, y + 0.038)], -0.118, -0.150, 0.10), 0.006, s, free=True)
        k.add("pelvis", TRIM, side([(-0.120, y + 0.044), (-0.146, y + 0.044), (-0.196, y - 0.140), (-0.164, y - 0.160)], 0.010, 0.048), 0.004, s, free=True)
    k.add("pelvis", PAINT, fr(y + 0.030, (-0.158, -0.100, -0.020, 0.020), y + 0.070, (-0.158, -0.100, -0.020, 0.020)), 0.005, 0, free=True)


def leg_diva(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.022, 0.024, z - 0.020, z + 0.022), n - 0.006, (-0.028, 0.032, z - 0.028, z + 0.030)), 0.003, s)
    k.add(g, PAINT, side([(-0.026, a + 0.006), (0.030, a + 0.004), (0.048, n - 0.130), (0.046, n - 0.036), (-0.038, n - 0.044), (-0.070, n - 0.160), (-0.036, a + 0.120)], z - 0.038, z + 0.048, 0.18), 0.010, s)
    k.add(g, PAINT, side([(0.020, n - 0.030), (0.054, n - 0.026), (0.060, n + 0.020), (0.030, n + 0.040), (0.020, n + 0.026)], z - 0.034, z + 0.042, 0.18), 0.006, s)
    k.add(g, METAL, disc((0, n, z), 0.036, 0.041), 0.003, s)
    k.add(t, FRAME, fr(n - 0.004, (-0.030, 0.026, z - 0.026, z + 0.028), h, (-0.046, 0.046, z - 0.042, z + 0.042)), 0.003, s)
    k.add(t, PAINT, fr(n + 0.046, (-0.036, 0.044, z - 0.036, z + 0.044), n + 0.140, (-0.054, 0.062, z - 0.048, z + 0.062)), 0.008, s)
    k.add(t, TRIM, fr(n + 0.136, (-0.066, 0.074, z - 0.056, z + 0.074), n + 0.162, (-0.070, 0.078, z - 0.058, z + 0.078)), 0.005, s)
    k.add(t, PAINT, fr(n + 0.186, (-0.058, 0.066, z - 0.048, z + 0.066), h - 0.170, (-0.086, 0.098, z - 0.060, z + 0.096)), 0.011, s)
    k.add(t, PAINT, fr(h - 0.166, (-0.084, 0.094, z - 0.058, z + 0.092), h - 0.040, (-0.064, 0.070, z - 0.048, z + 0.072)), 0.011, s)


def foot_diva(k, b, z, s):
    k.add(b, SOLE, side([(0.046, 0.018), (0.166, 0.018), (0.176, 0.046), (0.050, 0.052)], z - 0.036, z + 0.042), 0.004, s)
    k.add(b, PAINT, side([(0.174, 0.046), (0.172, 0.064), (0.062, 0.140), (-0.010, 0.192), (-0.048, 0.184), (-0.050, 0.140), (0.050, 0.052)], z - 0.035, z + 0.041, 0.10), 0.007, s)
    k.add(b, METAL, side([(-0.066, 0.002), (-0.050, 0.002), (-0.012, 0.130), (-0.052, 0.176)], z - 0.010, z + 0.016), 0.002, s)
    k.add(b, TRIM, side([(-0.040, 0.150), (0.036, 0.140), (0.030, 0.170), (-0.040, 0.186)], z - 0.039, z + 0.045, 0.06), 0.004, s)
    k.add(b, FRAME, disc((-0.002, 0.190, z), 0.033, 0.033), 0.003, s)
    studs(k, b, z, s, (0.140, 0.074), 0.022)


# The siren: a cropped jacket with its collar up, peaked shoulders, and platforms up to there.
def core_siren(k, w, y, z):
    c = "chest"
    k.add(c, FRAME, fr(w - 0.01, (-0.034, 0.036, -0.046, 0.046), w + 0.130, (-0.046, 0.050, -0.064, 0.064)), 0.004)
    k.add(c, FRAME, fr(w + 0.100, (-0.060, 0.056, -0.078, 0.078), y + 0.040, (-0.062, 0.044, -z + 0.03, z - 0.03)), 0.005)
    k.add(c, GLASS, disc((0.050, y - 0.246, 0), 0.015, 0.008, "x", 6), 0.002)
    k.add(c, TRIM, front([(-0.060, y - 0.140), (0.060, y - 0.140), (0.086, y - 0.030), (0.040, y + 0.030), (-0.040, y + 0.030), (-0.086, y - 0.030)], 0.030, 0.112, 0.20), 0.008)
    k.add(c, PAINT, front([(-0.118, y - 0.130), (0.118, y - 0.130), (0.146, y - 0.010), (0.116, y + 0.062), (-0.116, y + 0.062), (-0.146, y - 0.010)], -0.046, -0.112, 0.12), 0.009)
    for s in (1, -1):
        k.add(c, PAINT, slant([(-0.060, y - 0.138), (0.076, y - 0.142), (0.132, y - 0.084), (0.070, y + 0.060), (-0.060, y + 0.064)], 0.052, 0.144, 0.20, -0.016, 0.006), 0.008, s)
        k.add(c, TRIM, front([(0.030, y - 0.096), (0.104, y - 0.010), (0.158, y + 0.070), (0.062, y + 0.066)], 0.090, 0.140, 0.12), 0.005, s)
        k.add(c, TRIM, side([(-0.100, y + 0.046), (0.030, y + 0.050), (-0.010, y + 0.140), (-0.130, y + 0.176)], 0.054, 0.080, 0.08), 0.005, s)


def shoulder_siren(k, b, s, place):
    k.add(b, METAL, disc((0, 0, 0), 0.042, 0.038, "x"), 0.003, s, place)
    k.add(b, PAINT, front([(-0.020, 0.052), (0.096, 0.132), (0.126, 0.116), (0.098, -0.020), (0.050, -0.050), (0.000, 0.000)], -0.066, 0.066, 0.20), 0.008, s, place)
    for d in (-0.044, -0.014, 0.016, 0.046):
        k.add(b, TRIM, fr(-0.112, (d - 0.009, d + 0.009, 0.062, 0.072), 0.012, (d - 0.012, d + 0.012, 0.084, 0.100)), 0.002, s, place, free=True)


def arm_siren(k, s, place, L, F):
    u, f = "arm_", "fore_"
    k.add(u, FRAME, fr(-L, (-0.024, 0.024, -0.022, 0.024), 0, (-0.030, 0.030, -0.028, 0.030)), 0.003, s, place)
    k.add(u, PAINT, fr(-L + 0.060, (-0.030, 0.032, -0.026, 0.034), -0.130, (-0.036, 0.038, -0.032, 0.040)), 0.006, s, place)
    k.add(f, METAL, disc((0, -L, 0), 0.030, 0.032), 0.003, s, place)
    k.add(f, FRAME, fr(-L - F, (-0.020, 0.022, -0.020, 0.022), -L, (-0.024, 0.024, -0.022, 0.024)), 0.003, s, place)
    k.add(f, TRIM, fr(-L - 0.100, (-0.032, 0.034, -0.028, 0.036), -L - 0.034, (-0.030, 0.032, -0.026, 0.034)), 0.005, s, place)
    # A cuff like a bell.
    k.add(f, PAINT, fr(-L - F + 0.022, (-0.070, 0.074, -0.052, 0.074), -L - 0.104, (-0.032, 0.034, -0.028, 0.036)), 0.008, s, place)
    k.add(f, TRIM, fr(-L - F + 0.010, (-0.074, 0.078, -0.056, 0.078), -L - F + 0.026, (-0.074, 0.078, -0.056, 0.078)), 0.003, s, place)
    hand(k, "hand_", s, place, -L - F + 0.006, 1.04)


def hips_siren(k, y, w, z):
    k.add("pelvis", FRAME, fr(y - 0.044, (-0.058, 0.054, -z, z), w + 0.01, (-0.036, 0.038, -0.050, 0.050)), 0.004)
    # Cut up to the waist.
    k.add("pelvis", PAINT, front([(-0.012, y - 0.116), (0.012, y - 0.116), (0.092, y + 0.078), (0.072, y + 0.108), (-0.072, y + 0.108), (-0.092, y + 0.078)], 0.030, 0.090, 0.16), 0.007)
    for s in (1, -1):
        k.add("pelvis", PAINT, side([(-0.030, y - 0.090), (-0.106, y - 0.062), (-0.138, y + 0.006), (-0.110, y + 0.074), (-0.030, y + 0.082)], 0.006, 0.104, 0.24), 0.012, s)
        k.add("pelvis", TRIM, front([(0.064, y + 0.078), (0.072, y + 0.106), (0.160, y + 0.060), (0.156, y + 0.034)], -0.080, 0.064, 0.06), 0.004, s)
        k.add("pelvis", TRIM, side([(-0.100, y + 0.084), (-0.126, y + 0.080), (-0.230, y - 0.270), (-0.196, y - 0.300)], 0.008, 0.040), 0.004, s, free=True)
    k.add("pelvis", METAL, front([(-0.022, y + 0.070), (0.022, y + 0.070), (0.022, y + 0.112), (-0.022, y + 0.112)], 0.080, 0.098, 0.10), 0.003)


def leg_siren(k, j, z, s):
    a, n, h = j["ankle"], j["knee"], j["hip"]
    t, g = "thigh_", "shin_"
    k.add(g, FRAME, fr(a - 0.012, (-0.024, 0.026, z - 0.022, z + 0.024), n - 0.006, (-0.028, 0.032, z - 0.028, z + 0.030)), 0.003, s)
    k.add(g, PAINT, side([(-0.040, a + 0.006), (0.044, a + 0.004), (0.060, n - 0.170), (-0.072, n - 0.170), (-0.050, a + 0.100)], z - 0.044, z + 0.054, 0.10), 0.010, s)
    k.add(g, TRIM, fr(n - 0.172, (-0.070, 0.064, z - 0.050, z + 0.060), n - 0.082, (-0.092, 0.090, z - 0.064, z + 0.082)), 0.007, s)
    for d in (0.030, 0.090, 0.150):
        k.add(g, METAL, fr(a + d, (0.030, 0.064, z - 0.022, z + 0.030), a + d + 0.020, (0.030, 0.066, z - 0.022, z + 0.030)), 0.003, s)
    k.add(g, PAINT, side([(0.020, n - 0.034), (0.054, n - 0.028), (0.060, n + 0.022), (0.030, n + 0.042), (0.020, n + 0.026)], z - 0.034, z + 0.042, 0.18), 0.006, s)
    k.add(g, METAL, disc((0, n, z), 0.036, 0.041), 0.003, s)
    k.add(t, FRAME, fr(n - 0.004, (-0.030, 0.026, z - 0.026, z + 0.028), h, (-0.046, 0.046, z - 0.042, z + 0.042)), 0.003, s)
    k.add(t, PAINT, fr(n + 0.054, (-0.038, 0.048, z - 0.038, z + 0.046), h - 0.170, (-0.082, 0.094, z - 0.060, z + 0.088)), 0.011, s)
    k.add(t, PAINT, fr(h - 0.166, (-0.080, 0.090, z - 0.058, z + 0.086), h - 0.040, (-0.070, 0.074, z - 0.050, z + 0.078)), 0.011, s)
    k.add(t, TRIM, fr(n + 0.172, (-0.068, 0.078, z - 0.056, z + 0.076), n + 0.196, (-0.072, 0.082, z - 0.058, z + 0.080)), 0.004, s)


def foot_siren(k, b, z, s):
    k.add(b, SOLE, side([(0.030, 0.018), (0.176, 0.018), (0.188, 0.070), (0.036, 0.076)], z - 0.044, z + 0.050), 0.005, s)
    k.add(b, SOLE, side([(-0.094, 0.002), (-0.040, 0.002), (-0.026, 0.126), (-0.090, 0.136)], z - 0.030, z + 0.036), 0.005, s)
    k.add(b, PAINT, side([(0.186, 0.070), (0.184, 0.098), (0.070, 0.166), (-0.010, 0.212), (-0.074, 0.212), (-0.090, 0.132), (-0.020, 0.124), (0.036, 0.076)], z - 0.043, z + 0.049, 0.10), 0.008, s)
    k.add(b, TRIM, side([(0.140, 0.084), (0.176, 0.082), (0.110, 0.136), (0.084, 0.138)], z - 0.047, z + 0.053, 0.06), 0.004, s)
    k.add(b, FRAME, disc((-0.004, 0.208, z), 0.030, 0.034), 0.003, s)
    studs(k, b, z, s, (0.150, 0.064), 0.030)


def head_maul(k, y):
    """A hammer: a low wedge between two blocks that hit first, and nothing that could be a face."""
    k.add("head", FRAME, fr(y + 0.004, (-0.070, 0.060, -0.054, 0.054), y + 0.126, (-0.086, 0.080, -0.072, 0.072)), 0.006)
    k.add("head", PAINT, side([(-0.120, y + 0.112), (0.060, y + 0.088), (0.168, y + 0.100), (0.180, y + 0.132), (0.060, y + 0.206), (-0.080, y + 0.214), (-0.140, y + 0.172)], -0.082, 0.082), 0.012)
    k.add("head", TRIM, side([(-0.030, y - 0.022), (0.072, y - 0.026), (0.118, y + 0.010), (0.100, y + 0.046), (-0.030, y + 0.050)], -0.060, 0.060), 0.008)
    k.add("head", TRIM, side([(0.040, y + 0.190), (-0.084, y + 0.204), (-0.134, y + 0.270), (-0.040, y + 0.262)], -0.016, 0.016), 0.004)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.070, y + 0.096), (0.092, y + 0.078), (0.146, y + 0.112), (0.128, y + 0.172), (-0.046, y + 0.190), (-0.086, y + 0.150)], 0.066, 0.146, 0.10), 0.010, s)


def head_bastion(k, y):
    """A tower that leans ahead: three floors, each further out than the one below, and shade between them."""
    k.add("head", FRAME, fr(y + 0.000, (-0.056, 0.040, -0.044, 0.044), y + 0.190, (-0.084, 0.090, -0.064, 0.064)), 0.006)
    k.add("head", PAINT, side([(-0.090, y + 0.000), (0.056, y - 0.016), (0.098, y + 0.020), (0.092, y + 0.050), (-0.094, y + 0.058)], -0.066, 0.066), 0.009)
    k.add("head", PAINT, side([(-0.110, y + 0.078), (0.100, y + 0.070), (0.146, y + 0.102), (0.138, y + 0.128), (-0.116, y + 0.136)], -0.080, 0.080), 0.009)
    k.add("head", PAINT, side([(-0.132, y + 0.156), (0.146, y + 0.148), (0.204, y + 0.184), (0.190, y + 0.218), (0.060, y + 0.236), (-0.116, y + 0.238), (-0.150, y + 0.206)], -0.094, 0.094), 0.011)
    for s in (1, -1):
        k.add("head", TRIM, side([(-0.070, y + 0.020), (-0.030, y + 0.020), (0.010, y + 0.206), (-0.040, y + 0.206)], 0.074, 0.106, 0.10), 0.006, s)


def head_fang(k, y):
    """A long snout, eyes on its sides and spines laid back."""
    k.add("head", FRAME, fr(y + 0.004, (-0.060, 0.050, -0.042, 0.042), y + 0.120, (-0.080, 0.080, -0.054, 0.054)), 0.006)
    k.add("head", PAINT, side([(-0.030, y - 0.014), (0.120, y - 0.010), (0.184, y + 0.020), (0.170, y + 0.036), (-0.030, y + 0.046)], -0.046, 0.046, 0.0), 0.008)
    k.add("head", METAL, side([(0.020, y + 0.034), (0.096, y + 0.030), (0.104, y + 0.070), (0.020, y + 0.074)], -0.030, 0.030), 0.002)
    for s in (1, -1):
        k.add("head", PAINT, slant([(-0.110, y + 0.084), (0.060, y + 0.068), (0.196, y + 0.062), (0.212, y + 0.090), (0.080, y + 0.172), (-0.050, y + 0.196), (-0.122, y + 0.150)], 0.001, 0.066, 0.24, -0.016, -0.004), 0.008, s)
        k.add("head", GLASS, side([(0.010, y + 0.108), (0.096, y + 0.094), (0.084, y + 0.124), (0.020, y + 0.140)], 0.046, 0.073, 0.16), 0.003, s)
        for d in (0.000, 0.046):
            k.add("head", TRIM, side([(-0.040 - d, y + 0.176 - d), (-0.096 - 0.6 * d, y + 0.160 - d), (-0.226 + 0.3 * d, y + 0.246 - 1.5 * d)], 0.030 + 0.3 * d, 0.048 + 0.3 * d), 0.003, s, free=True)


def head_fin(k, y):
    """A ploughshare: one blade from under the chin to far behind, and two plates folded against it."""
    k.add("head", FRAME, fr(y + 0.004, (-0.058, 0.040, -0.040, 0.040), y + 0.120, (-0.076, 0.070, -0.058, 0.058)), 0.006)
    k.add("head", TRIM, side([(0.060, y - 0.030), (0.176, y + 0.026), (0.198, y + 0.068), (0.060, y + 0.214), (-0.060, y + 0.226), (-0.060, y + 0.100)], -0.015, 0.015), 0.004)
    k.add("head", TRIM, side([(0.056, y + 0.212), (-0.160, y + 0.366), (-0.236, y + 0.350), (-0.066, y + 0.190)], -0.013, 0.013), 0.004, 0, free=True)
    for s in (1, -1):
        k.add("head", PAINT, slant([(-0.104, y + 0.108), (0.040, y + 0.082), (0.150, y + 0.076), (0.090, y + 0.154), (-0.020, y + 0.200), (-0.116, y + 0.190)], 0.020, 0.082, 0.14, -0.022, 0.000), 0.009, s)
        k.add("head", PAINT, slant([(-0.070, y + 0.016), (0.060, y - 0.012), (0.130, y + 0.036), (0.040, y + 0.056), (-0.086, y + 0.084)], 0.020, 0.072, 0.16, -0.020, 0.004), 0.008, s)


def head_pony(k, y):
    """A narrow beak that runs up into a tail of plates, and a wing bolted to each side of it."""
    k.add("head", FRAME, fr(y + 0.004, (-0.056, 0.036, -0.034, 0.034), y + 0.130, (-0.074, 0.066, -0.052, 0.052)), 0.006)
    k.add("head", PAINT, side([(-0.040, y + 0.096), (0.120, y + 0.036), (0.178, y + 0.040), (0.170, y + 0.072), (0.040, y + 0.186), (-0.090, y + 0.226), (-0.124, y + 0.176)], -0.062, 0.062), 0.012)
    k.add("head", TRIM, side([(0.000, y - 0.030), (0.046, y - 0.040), (0.118, y + 0.006), (0.090, y + 0.032), (0.000, y + 0.060)], -0.030, 0.030), 0.006)
    k.add("head", TRIM, fr(y + 0.180, (-0.140, -0.086, -0.044, 0.044), y + 0.240, (-0.150, -0.096, -0.040, 0.040)), 0.006)
    k.add("head", PAINT, side([(-0.118, y + 0.240), (-0.118, y + 0.176), (-0.196, y + 0.196), (-0.184, y + 0.272)], -0.034, 0.034), 0.009, 0, free=True)
    k.add("head", PAINT, side([(-0.182, y + 0.272), (-0.192, y + 0.194), (-0.236, y + 0.070), (-0.290, y + 0.140)], -0.046, 0.046), 0.009, 0, free=True)
    k.add("head", PAINT, side([(-0.288, y + 0.150), (-0.232, y + 0.088), (-0.226, y - 0.060), (-0.276, y - 0.030)], -0.038, 0.038), 0.008, 0, free=True)
    k.add("head", TRIM, side([(-0.272, y - 0.014), (-0.230, y - 0.040), (-0.190, y - 0.180)], -0.024, 0.024), 0.004, 0, free=True)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.062, y + 0.014), (0.016, y - 0.004), (0.060, y + 0.052), (0.000, y + 0.104), (-0.104, y + 0.150), (-0.096, y + 0.080)], 0.056, 0.084, 0.10), 0.006, s)
        k.add("head", METAL, disc((-0.016, y + 0.056, 0.082), 0.024, 0.010, "z", 6), 0.002, s)


def head_bob(k, y):
    """Cut with a ruler: a block, and two sides that hang from it down to a point in front, with a bar between their tips and a
    face in the shade behind it."""
    k.add("head", FRAME, fr(y + 0.004, (-0.056, 0.04, -0.036, 0.036), y + 0.15, (-0.08, 0.08, -0.066, 0.066)), 0.006)
    k.add("head", PAINT, side([(-0.136, y + 0.134), (0.116, y + 0.146), (0.138, y + 0.17), (0.06, y + 0.226), (-0.084, y + 0.232), (-0.152, y + 0.184)], -0.094, 0.094, 0.0), 0.012)
    k.add("head", PAINT, side([(-0.146, y + 0.018), (-0.078, y - 0.004), (-0.078, y + 0.14), (-0.146, y + 0.14)], -0.08, 0.08, 0.0), 0.01)
    k.add("head", FRAME, side([(-0.05, y + 0.02), (0.056, y - 0.03), (0.084, y - 0.01), (0.078, y + 0.15), (-0.05, y + 0.15)], -0.08, 0.08, 0.0), 0.006)
    k.add("head", GLASS, side([(0.06, y + 0.07), (0.092, y + 0.064), (0.088, y + 0.112), (0.06, y + 0.114)], -0.074, 0.074, 0.0), 0.004)
    k.add("head", TRIM, side([(0.078, y - 0.046), (0.126, y - 0.082), (0.138, y - 0.054), (0.09, y - 0.014)], -0.084, 0.084, 0.0), 0.005)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.088, y + 0.03), (0.02, y + 0.014), (0.13, y - 0.09), (0.15, y - 0.066), (0.118, y + 0.156), (0.02, y + 0.186), (-0.104, y + 0.18)], 0.072, 0.114, 0.1), 0.009, s)
        k.add("head", METAL, disc((-0.062, y + 0.152, 0.108), 0.018, 0.01, "z", 6), 0.002, s)
        k.add("head", TRIM, side([(-0.09, y + 0.2), (0.02, y + 0.2), (-0.084, y + 0.33)], 0.046, 0.074, 0.0), 0.003, s, free=True)


def head_anvil(k, y):
    """An anvil: a horn ahead, a heel behind, a waist, a foot."""
    k.add("head", FRAME, fr(y + 0.000, (-0.052, 0.040, -0.040, 0.040), y + 0.150, (-0.060, 0.060, -0.050, 0.050)), 0.006)
    k.add("head", PAINT, fr(y - 0.010, (-0.086, 0.086, -0.078, 0.078), y + 0.050, (-0.058, 0.058, -0.054, 0.054)), 0.008)
    k.add("head", PAINT, side([(-0.150, y + 0.136), (0.040, y + 0.110), (0.110, y + 0.142), (0.110, y + 0.212), (-0.150, y + 0.212), (-0.168, y + 0.196)], -0.088, 0.088), 0.010)
    k.add("head", TRIM, [(0.104, y + 0.134, -0.066), (0.104, y + 0.134, 0.066), (0.104, y + 0.206, -0.066), (0.104, y + 0.206, 0.066), (0.262, y + 0.194, -0.014), (0.262, y + 0.194, 0.014), (0.262, y + 0.206, -0.014), (0.262, y + 0.206, 0.014)], 0.006)
    for s in (1, -1):
        k.add("head", TRIM, side([(-0.040, y + 0.046), (0.030, y + 0.046), (0.062, y + 0.120), (-0.072, y + 0.140)], 0.050, 0.074, 0.12), 0.005, s)
        k.add("head", METAL, disc((-0.090, y + 0.174, 0.088), 0.020, 0.010, "z", 6), 0.002, s)


def head_mantis(k, y):
    """A triangle, point down, an eye at each of its upper corners and two feelers laid back."""
    k.add("head", FRAME, fr(y + 0.000, (-0.050, 0.030, -0.030, 0.030), y + 0.150, (-0.070, 0.040, -0.060, 0.060)), 0.006)
    k.add("head", PAINT, front([(-0.014, y - 0.040), (0.014, y - 0.040), (0.082, y + 0.110), (0.060, y + 0.186), (-0.060, y + 0.186), (-0.082, y + 0.110)], 0.020, 0.106, 0.20), 0.009)
    k.add("head", PAINT, side([(-0.110, y + 0.120), (0.030, y + 0.110), (0.030, y + 0.196), (-0.060, y + 0.216), (-0.130, y + 0.176)], -0.058, 0.058), 0.010)
    k.add("head", TRIM, side([(0.060, y - 0.010), (0.116, y + 0.014), (0.138, y + 0.110), (0.100, y + 0.196), (0.060, y + 0.200)], -0.012, 0.012), 0.004)
    for s in (1, -1):
        k.add("head", GLASS, side([(-0.040, y + 0.110), (0.050, y + 0.096), (0.110, y + 0.140), (0.080, y + 0.204), (-0.020, y + 0.210), (-0.060, y + 0.160)], 0.062, 0.122, 0.34), 0.006, s)
        k.add("head", TRIM, side([(0.010, y + 0.186), (0.044, y + 0.176), (-0.130, y + 0.360), (-0.150, y + 0.354)], 0.030, 0.044), 0.003, s, free=True)
        k.add("head", TRIM, side([(-0.120, y + 0.366), (-0.156, y + 0.366), (-0.270, y + 0.300), (-0.262, y + 0.290)], 0.028, 0.046), 0.002, s, free=True)


def head_lance(k, y):
    """All of it points: a spike over a short jaw, and two vanes that steer it."""
    k.add("head", FRAME, fr(y + 0.004, (-0.060, 0.050, -0.044, 0.044), y + 0.130, (-0.080, 0.070, -0.052, 0.052)), 0.006)
    k.add("head", PAINT, side([(-0.120, y + 0.110), (0.060, y + 0.078), (0.290, y + 0.088), (0.296, y + 0.102), (0.060, y + 0.196), (-0.080, y + 0.216), (-0.134, y + 0.180)], -0.060, 0.060, 0.0), 0.010)
    k.add("head", TRIM, side([(-0.020, y - 0.016), (0.070, y - 0.010), (0.140, y + 0.046), (-0.020, y + 0.062)], -0.036, 0.036), 0.006)
    for s in (1, -1):
        k.add("head", PAINT, slant([(-0.104, y + 0.050), (0.030, y + 0.040), (0.090, y + 0.090), (-0.030, y + 0.130), (-0.116, y + 0.130)], 0.050, 0.094, 0.12, -0.030, 0.000), 0.008, s)
        k.add("head", TRIM, [(0.000, y + 0.140, 0.048), (0.000, y + 0.140, 0.064), (-0.090, y + 0.140, 0.048), (-0.090, y + 0.140, 0.064), (-0.150, y + 0.226, 0.140), (-0.150, y + 0.226, 0.152), (-0.196, y + 0.226, 0.140), (-0.196, y + 0.226, 0.152)], 0.003, s, free=True)


def head_prism(k, y):
    """A crystal held by four claws."""
    k.add("head", FRAME, fr(y + 0.000, (-0.050, 0.040, -0.040, 0.040), y + 0.070, (-0.070, 0.060, -0.060, 0.060)), 0.006)
    k.add("head", PAINT, [(0.000, y + 0.036, -0.020), (0.000, y + 0.036, 0.020), (-0.030, y + 0.036, 0.000), (0.144, y + 0.126, -0.030), (0.144, y + 0.126, 0.030), (-0.124, y + 0.140, -0.044), (-0.124, y + 0.140, 0.044), (0.020, y + 0.136, -0.108), (0.020, y + 0.136, 0.108), (-0.016, y + 0.262, -0.026), (-0.016, y + 0.262, 0.026), (-0.070, y + 0.244, 0.000)], 0.008)
    for s in (1, -1):
        k.add("head", TRIM, side([(0.022, y + 0.010), (0.056, y + 0.006), (0.122, y + 0.058), (0.150, y + 0.130), (0.128, y + 0.128), (0.084, y + 0.066)], 0.034, 0.056), 0.004, s)
        k.add("head", TRIM, side([(-0.030, y + 0.010), (-0.066, y + 0.006), (-0.120, y + 0.070), (-0.134, y + 0.150), (-0.112, y + 0.140), (-0.086, y + 0.076)], 0.040, 0.062), 0.004, s)


def head_intake(k, y):
    """An engine without the rest of the aeroplane: four walls, open ahead, and something that turns far inside."""
    k.add("head", FRAME, fr(y + 0.000, (-0.056, 0.040, -0.044, 0.044), y + 0.060, (-0.070, 0.060, -0.060, 0.060)), 0.006)
    k.add("head", PAINT, side([(-0.120, y + 0.190), (0.190, y + 0.176), (0.214, y + 0.196), (0.060, y + 0.236), (-0.096, y + 0.236)], -0.104, 0.104), 0.009)
    k.add("head", PAINT, side([(-0.100, y + 0.030), (0.090, y + 0.016), (0.128, y + 0.034), (0.110, y + 0.058), (-0.110, y + 0.064)], -0.090, 0.090), 0.009)
    k.add("head", FRAME, side([(-0.136, y + 0.070), (-0.060, y + 0.050), (-0.060, y + 0.200), (-0.136, y + 0.200)], -0.074, 0.074), 0.006)
    k.add("head", METAL, disc((0.000, y + 0.122, 0), 0.056, 0.100, "x", 10), 0.003)
    k.add("head", LIGHT, disc((0.064, y + 0.122, 0), 0.024, 0.040, "x", 6), 0.003)
    for s in (1, -1):
        k.add("head", PAINT, side([(-0.126, y + 0.046), (0.076, y + 0.030), (0.160, y + 0.184), (-0.126, y + 0.204)], 0.068, 0.098, 0.06), 0.007, s)


def head_fork(k, y):
    """Two blades side by side and the sky between them."""
    k.add("head", FRAME, fr(y + 0.000, (-0.058, 0.044, -0.046, 0.046), y + 0.110, (-0.080, 0.070, -0.040, 0.040)), 0.006)
    k.add("head", TRIM, side([(-0.040, y - 0.016), (0.070, y - 0.012), (0.114, y + 0.030), (0.090, y + 0.066), (-0.040, y + 0.070)], -0.034, 0.034), 0.007)
    k.add("head", METAL, disc((-0.020, y + 0.120, 0), 0.034, 0.060, "z", 8), 0.003)
    for s in (1, -1):
        k.add("head", PAINT, slant([(-0.100, y + 0.064), (0.070, y + 0.040), (0.172, y + 0.084), (0.110, y + 0.164), (0.020, y + 0.214), (-0.110, y + 0.180)], 0.038, 0.090, 0.16, -0.010, 0.000), 0.009, s)
        k.add("head", PAINT, side([(-0.104, y + 0.172), (0.010, y + 0.206), (0.196, y + 0.330), (0.150, y + 0.336), (-0.060, y + 0.266), (-0.120, y + 0.214)], 0.046, 0.078, 0.06), 0.007, s, free=True)


SLOTS = {
    # What the blocks don't say by themselves: where the joints go.
    "feet": {"stock": (foot_stock, 0.150), "slab": (foot_slab, 0.182), "blade": (foot_blade, 0.118), "curve": (foot_curve, 0.146), "brute": (foot_brute, 0.178), "guard": (foot_guard, 0.160), "raptor": (foot_raptor, 0.126), "ace": (foot_ace, 0.152), "diva": (foot_diva, 0.186), "siren": (foot_siren, 0.208)},
    "legs": {"stock": (leg_stock, 0.410, 0.430), "slab": (leg_slab, 0.370, 0.385), "blade": (leg_blade, 0.470, 0.470), "curve": (leg_curve, 0.430, 0.460), "brute": (leg_brute, 0.352, 0.368), "guard": (leg_guard, 0.395, 0.410), "raptor": (leg_raptor, 0.455, 0.445), "ace": (leg_ace, 0.425, 0.430), "diva": (leg_diva, 0.455, 0.470), "siren": (leg_siren, 0.450, 0.475)},
    "hips": {"stock": (hips_stock, 0.112, 0.100), "slab": (hips_slab, 0.164, 0.110), "blade": (hips_blade, 0.086, 0.090), "curve": (hips_curve, 0.110, 0.105), "brute": (hips_brute, 0.152, 0.108), "guard": (hips_guard, 0.128, 0.105), "raptor": (hips_raptor, 0.094, 0.092), "ace": (hips_ace, 0.118, 0.104), "diva": (hips_diva, 0.110, 0.110), "siren": (hips_siren, 0.114, 0.114)},
    "core": {"stock": (core_stock, 0.350, 0.225, 0.100), "slab": (core_slab, 0.360, 0.300, 0.110), "blade": (core_blade, 0.360, 0.180, 0.110), "curve": (core_curve, 0.330, 0.168, 0.110), "brute": (core_brute, 0.370, 0.320, 0.094), "guard": (core_guard, 0.360, 0.258, 0.112), "raptor": (core_raptor, 0.345, 0.190, 0.114), "ace": (core_ace, 0.362, 0.238, 0.108), "diva": (core_diva, 0.338, 0.166, 0.124), "siren": (core_siren, 0.336, 0.176, 0.122)},
    "shoulders": {"stock": (shoulder_stock,), "slab": (shoulder_slab,), "blade": (shoulder_blade,), "curve": (shoulder_curve,), "brute": (shoulder_brute,), "guard": (shoulder_guard,), "raptor": (shoulder_raptor,), "ace": (shoulder_ace,), "diva": (shoulder_diva,), "siren": (shoulder_siren,)},
    "arms": {"stock": (arm_stock, 0.265, 0.245), "slab": (arm_slab, 0.275, 0.260), "blade": (arm_blade, 0.290, 0.280), "curve": (arm_curve, 0.265, 0.250), "brute": (arm_brute, 0.286, 0.284), "guard": (arm_guard, 0.268, 0.250), "raptor": (arm_raptor, 0.282, 0.272), "ace": (arm_ace, 0.268, 0.254), "diva": (arm_diva, 0.274, 0.262), "siren": (arm_siren, 0.276, 0.266)},
    "head": {"ram": (head_ram,), "cage": (head_cage,), "drum": (head_drum,), "crest": (head_crest,), "hare": (head_hare,), "swept": (head_swept,), "block": (head_block,), "visor": (head_visor,), "maul": (head_maul,), "bastion": (head_bastion,), "fang": (head_fang,), "fin": (head_fin,), "pony": (head_pony,), "bob": (head_bob,), "anvil": (head_anvil,), "mantis": (head_mantis,), "lance": (head_lance,), "prism": (head_prism,), "intake": (head_intake,), "fork": (head_fork,)},
}
R = math.sqrt(0.5)


def build(spec):
    """All blocks and bones of a robot: `spec` names a part for each slot."""
    k = Kit()
    foot, legs, hips, core, sh, arm, head = (SLOTS[x][spec[x]] for x in ("feet", "legs", "hips", "core", "shoulders", "arms", "head"))
    j = {"ankle": foot[1]}
    j["knee"] = j["ankle"] + legs[1]
    j["hip"] = j["knee"] + legs[2]
    # (Wide shoulders over thin arms and the other way round: the joint sits where the core puts it.)
    z, waist = hips[1], j["hip"] + hips[2]
    y = waist + core[1]
    zs, nk = core[2], y + core[3]
    j.update(waist=waist, shoulder=y, neck=nk, hip_z=z, shoulder_z=zs, thigh=legs[2], shin=legs[1], upper=arm[1], fore=arm[2])
    k.bone("pelvis", (0, j["hip"] + 0.02, 0), "")
    k.bone("chest", (0, waist, 0), "pelvis")
    k.bone("head", (-0.010, nk + 0.012, 0), "chest")
    k.slot = "hips"
    hips[0](k, j["hip"], waist, z)
    k.slot = "core"
    core[0](k, waist, y, zs)
    neck(k, y + 0.03, nk)
    k.slot = "head"
    head[0](k, nk + 0.012)
    place = lambda p: (p[0], y + R * p[1] + R * p[2], zs - R * p[1] + R * p[2])  # noqa: E731
    for n, s in (("r", 1), ("l", -1)):
        first = len(k.blocks)
        k.slot = "shoulders"
        sh[0](k, "arm_", s, place)
        k.slot = "arms"
        arm[0](k, s, place, arm[1], arm[2])
        k.slot = "legs"
        legs[0](k, j, z, s)
        k.slot = "feet"
        foot[0](k, "foot_", z, s)
        for b in k.blocks[first:]:
            b["bone"] += n
        at = lambda t: (0, y - R * t, s * (zs + R * t))  # noqa: E731
        k.bone("arm_" + n, at(0), "chest")
        k.bone("fore_" + n, at(arm[1]), "arm_" + n)
        k.bone("hand_" + n, at(arm[1] + arm[2]), "fore_" + n)
        k.bone("thigh_" + n, (0, j["hip"], s * z), "pelvis")
        k.bone("shin_" + n, (0, j["knee"], s * z), "thigh_" + n)
        k.bone("foot_" + n, (0, j["ankle"], s * z), "shin_" + n)
    # (All of them in a row at the end: src/fingers.rs turns them itself.)
    for n, s in (("r", 1), ("l", -1)):
        for b, p in k.digits:
            x, v, w = place(p)
            up = b[:-2] + str(int(b[-2]) - 1) + "_" if b[-2] != "0" else "hand_"
            k.bone(b + n, (x, v, s * w), up + n)
    k.j, k.spec = j, spec
    k.tall = max(p[1] for b in k.blocks for p in b["pts"])
    return k


def volume(pts):
    from scipy.spatial import ConvexHull
    return ConvexHull(np.array(pts)).volume


def sizes(k):
    """What the shapes make of it: weight in all and by slot, height, width, reach."""
    by = {"core": INSIDE}
    for b in k.blocks:
        by[b["slot"]] = by.get(b["slot"], 0) + volume(b["pts"]) * DENSITY[b["what"]]
    solid = [p for b in k.blocks for p in b["pts"]]
    j = k.j
    hung = max(abs(q[2]) for b in k.blocks if b["slot"] == "shoulders" for q in [hang(p, j) for p in b["pts"]])
    return dict(mass=sum(by.values()), by=by, tall=max(p[1] for p in solid), wide=2 * hung, reach=j["upper"] + j["fore"] + 0.15, leg=j["hip"], shoulder=j["shoulder"])


def hang(p, j):
    """Where a point of an arm (modelled at 45 degrees) is with the arm down."""
    s = 1 if p[2] > 0 else -1
    y, z = p[1] - j["shoulder"], abs(p[2]) - j["shoulder_z"]
    return (p[0], j["shoulder"] + R * (y - z), s * (j["shoulder_z"] + R * (y + z)))


# ---- Paint --------------------------------------------------------------------------------
# One material to a robot. A block's colour isn't a colour: red says what it is made of, green
# numbers it for the ink, blue says which limb coordinates it has (0 body, 1 arm).
SHADOW = (74, 58, 110)


def mixed(c, to, k):
    a = [int(c[i:i + 2], 16) for i in (1, 3, 5)]
    b = to if isinstance(to, tuple) else [int(to[i:i + 2], 16) for i in (1, 3, 5)]
    return "#%02x%02x%02x" % tuple(round(x + (y - x) * k) for x, y in zip(a, b))


# (For the page; the game has them in `robots/coat.txt`.) Each club's paint job: where the second colour (`b`) and the third (`c`) go, 0 to 1. `h` is the
# height as a share of the shoulder's, `u` ahead, `v` out to its right, `o` = |v|, all of the
# robot as it stands with its arms down, so a stripe runs on from plate to plate.
LIVERIES = {
    # A split diamond, thrown across the whole body.
    "kites": ("fract((h + 0.62 * v + 0.40 * u + 0.02) / 0.80)", "step(0.68, k)", "step(0.615, k) * step(k, 0.68)"),
    # Flight feathers: three slanted blades down each side.
    "herons": ("h + 0.85 * u - 0.55 * o", "step(0.5, fract(k * 4.6)) * step(0.12, o) * step(0.30, h)", "step(0.40, fract(k * 4.6)) * step(fract(k * 4.6), 0.5) * step(0.12, o) * step(0.30, h)"),
    # Eyespots on the shoulders and the thighs, on dusk that comes up from the feet.
    "moths": ("min(length(vec2<f32>(u, 1.55 * (h - 0.985))), length(vec2<f32>(u - 0.01, 1.55 * (h - 0.53)))) + step(o, 0.16) * step(0.7, h) + step(o, 0.10)", "max(step(k, 0.028), max(step(0.056, k) * step(k, 0.088), step(h, 0.36 + 0.5 * u)))", "step(0.028, k) * step(k, 0.056)"),
    # Two speed stripes, from the brow over the back to the heels.
    "hares": ("abs(o - 0.085)", "step(k, 0.022) + step(0.16, o) * step(abs(u + 0.02), 0.020)", "step(0.022, k) * step(k, 0.034) + step(0.16, o) * step(0.020, abs(u + 0.02)) * step(abs(u + 0.02), 0.034)"),
    # Dark above like the ray, with wings that sweep down to the sides; pale points.
    "mantas": ("h - 1.03 + 0.75 * o - 0.55 * u", "step(0.0, k) + step(h, 0.24)", "step(-0.045, k) * step(k, 0.0) + step(0.24, h) * step(h, 0.262)"),
    # A chequered band round the chest and round each shin.
    "lanterns": ("min(abs(h - 0.86), abs(h - 0.27))", "step(k, 0.052) * abs(step(0.5, fract((v + u) / 0.104)) - step(0.5, fract(h / 0.070)))", "step(0.052, k) * step(k, 0.068)"),
    # Flames from the feet up, one scorched arm.
    "salamanders": ("h - 0.42 - 0.34 * abs(fract((v + 0.9 * u) * 5.2) - 0.5) - 0.20 * abs(fract((v + 0.9 * u) * 2.3 + 0.3) - 0.5) + 0.5 * u", "max(step(k, 0.0), step(v, -0.165) * step(0.55, h))", "step(0.0, k) * step(k, 0.040)"),
    # Shaggy ice over the shoulders and down to a ragged hem.
    "yaks": ("h - 0.92 - 0.16 * abs(fract((v + u) * 7.0) - 0.5) - 0.10 * abs(fract((v + u) * 3.1) - 0.5)", "max(step(0.0, k), step(h, 0.20 + 0.10 * abs(fract((v + u) * 9.0) - 0.5)))", "step(-0.026, k) * step(k, 0.0)"),
}
CELLS = 8  # the sheet has 8 x 8 cells: digits 0 to 9, then logos and short names in the clubs' order


def scheme(club, away=False):
    """A club's colours on a robot, out of its kit."""
    c, kit = CLUBS[club], CLUBS[club]["kits"]["away" if away else "home"]
    dark = c["colors"]["dark"]
    a, b, t = kit["jersey"], kit["secondary"], kit["trim"]
    return dict(a=a, b=b, c=t, num=kit["number"], edge=kit["number_outline"], frame=mixed(mixed(dark, "#1c1b26", 0.62), "#000000", 0.05), metal=mixed("#8d90a8", dark, 0.28), glass=mixed("#2b3350", dark, 0.35), sole=mixed(dark, "#1c1b26", 0.35))


def material(name, k, club, number, away=False):
    """`k`: the built robot; its joints say where numbers and stripes sit. The formulas are `robots/coat.txt`, which the
    game (`src/forge.rs`) fills in the same way; here only what the clubs began with."""
    s, j = scheme(club, away), k.j
    ci = list(CLUBS).index(club)
    big, yc = {"slab": (0.250, 0.060), "stock": (0.205, 0.064), "blade": (0.150, 0.066), "curve": (0.150, 0.060), "brute": (0.225, 0.044), "guard": (0.190, 0.070), "raptor": (0.135, 0.040), "ace": (0.190, 0.042), "diva": (0.125, 0.070), "siren": (0.130, 0.056)}[k.spec["core"]]
    ss, sy, sx = {"slab": (0.170, -0.105, 0.0), "stock": (0.128, -0.070, 0.0), "blade": (0.084, -0.010, -0.030), "curve": (0.068, 0.006, 0.0), "brute": (0.165, -0.012, 0.000), "guard": (0.150, -0.040, 0.000), "raptor": (0.085, 0.004, -0.010), "ace": (0.130, -0.010, 0.000), "diva": (0.085, 0.016, 0.000), "siren": (0.075, 0.030, 0.000)}[k.spec["shoulders"]]
    hy, hx, hs = {"ram": (0.170, -0.040, 0.085), "cage": (0.178, -0.036, 0.105), "drum": (0.150, -0.02, 0.001), "crest": (0.150, -0.030, 0.085), "hare": (0.156, -0.055, 0.060), "swept": (0.150, -0.030, 0.075), "block": (0.140, -0.030, 0.078), "visor": (0.186, -0.022, 0.064), "maul": (0.134, 0.030, 0.070), "bastion": (0.194, 0.080, 0.056), "fang": (0.132, -0.040, 0.060), "fin": (0.142, -0.010, 0.070), "pony": (0.130, 0.050, 0.056), "bob": (0.060, 0.000, 0.090), "anvil": (0.176, -0.010, 0.060), "mantis": (0.165, -0.085, 0.044), "lance": (0.160, 0.010, 0.050), "prism": (0.150, -0.020, 0.001), "intake": (0.118, -0.020, 0.080), "fork": (0.126, 0.020, 0.075)}[k.spec["head"]]
    two = number > 9
    own = dict(dict.fromkeys("tx ta tm tz sa sb s_body sz sz0 xu ya s_figures s_cell s_picture t0 front sx sy on_trim bared m0 m1 m2 h0 hy ux vz vp fa mb mc ra rb".split(), 0.0),
               sc=-1.0, rc=1.0, s_from=-9.0, xa=1.0, yu=1.0, cx=8.0, cy=8.0, us=1.0,
               half=k.tall / 2, shoulder=j["shoulder"], shoulder_z=j["shoulder_z"], hs=1 / j["shoulder"], pattern=ci,
               two=two, d0=number // 10 % 10 if two else number % 10, d1=number % 10, sign=10 + ci, letters=18 + ci,
               chest_i=1 / big, chest_y=j["shoulder"] - yc, chest_from=j["waist"] + 0.05, chest_to=j["neck"] + 0.02,
               # (The Moths wear their eyespots there.)
               sleeve_i=1 / ss, sleeve_x=sx, sleeve_y=j["shoulder"] + sy, sleeve_from=99.0 if club == "moths" else j["shoulder"] - 0.24,
               sign_i=1 / hs, sign_x=hx, sign_y=j["neck"] + 0.012 + hy, sign_from=j["neck"] + 0.06,
               name_y=j["ankle"] + 0.52 * j["shin"], name_from=j["ankle"], name_to=j["knee"])
    own = {n: "%.4f" % x for n, x in own.items()}
    own.update({n: s[n] for n in ("a", "b", "c", "num", "edge", "glass", "metal", "sole")}, bare=s["frame"], lamp=mixed(s["frame"], "#ffffff", 0.16))
    vars_, more = [], {}
    for l in (HERE / "robots/coat.txt").read_text().splitlines():
        if l and not l.startswith("//"):
            l = re.sub(r"\{(\w+)\}", lambda m: own[m[1]], l)
            if l.startswith("= "):
                n, more[n] = l[2:].split(": ", 1)[0], l[2:].split(": ", 1)[1]
            else:
                vars_.append(l.split(" = ", 1))
    return '(name: "%s", image: "tex/robots.png", vars: [%s], color: "%s", glow: "%s", cel: Some((shade: "%s", ink: "%s"))),' % (name, ", ".join('("%s", "%s")' % tuple(x) for x in vars_), more["color"], more["glow"], more["shade"], more["ink"])


# ---- The sheet: digits, logos, short names -----------------------------------------------------
# Numbers cut from straight strokes, leaning into the run. Corners in a 10 x 16 box.
DIGITS = {
    "0": [[(2, 0), (8, 0), (10, 2), (10, 14), (8, 16), (2, 16), (0, 14), (0, 2)], [(3.6, 3.6), (6.4, 3.6), (6.4, 12.4), (3.6, 12.4)]],
    "1": [[(4, 0), (7.6, 0), (7.6, 16), (3.6, 16), (0.8, 13), (0.8, 10.4), (4, 11.6)]],
    "2": [[(0, 0), (10, 0), (10, 3.6), (4.6, 3.6), (10, 8.2), (10, 14), (8, 16), (2, 16), (0, 14), (0, 10.6), (3.6, 10.6), (3.6, 12.4), (6.4, 12.4), (6.4, 9.6), (0, 4)]],
    "3": [[(2, 0), (8, 0), (10, 2), (10, 7), (9, 8), (10, 9), (10, 14), (8, 16), (0, 16), (0, 12.4), (6.4, 12.4), (6.4, 9.6), (2.6, 9.6), (2.6, 6.4), (6.4, 6.4), (6.4, 3.6), (3.6, 3.6), (3.6, 5), (0, 5), (0, 2)]],
    "4": [[(6, 0), (9.6, 0), (9.6, 16), (6, 16), (6, 6.8), (3.6, 6.8), (3.6, 16), (0, 16), (0, 3.4), (6, 3.4)]],
    "5": [[(2, 0), (8, 0), (10, 2), (10, 8.2), (8, 10.2), (3.6, 10.2), (3.6, 12.4), (9.6, 12.4), (9.6, 16), (0, 16), (0, 6.8), (6.4, 6.8), (6.4, 3.6), (0, 3.6), (0, 2)]],
    "6": [[(2, 0), (8, 0), (10, 2), (10, 8), (8, 10), (3.6, 10), (3.6, 12.4), (9.4, 12.4), (9.4, 16), (2, 16), (0, 14), (0, 2)], [(3.6, 3.4), (6.4, 3.4), (6.4, 6.8), (3.6, 6.8)]],
    "7": [[(2, 0), (6, 0), (10, 11), (10, 16), (0, 16), (0, 12.4), (6.2, 12.4)]],
    "8": [[(2, 0), (8, 0), (10, 2), (10, 7), (9, 8), (10, 9), (10, 14), (8, 16), (2, 16), (0, 14), (0, 9), (1, 8), (0, 7), (0, 2)], [(3.6, 3.4), (6.4, 3.4), (6.4, 6.4), (3.6, 6.4)], [(3.6, 9.6), (6.4, 9.6), (6.4, 12.6), (3.6, 12.6)]],
    "9": [[(0.6, 0), (8, 0), (10, 2), (10, 14), (8, 16), (2, 16), (0, 14), (0, 8), (2, 6), (6.4, 6), (6.4, 3.6), (0.6, 3.6)], [(3.6, 9.2), (6.4, 9.2), (6.4, 12.6), (3.6, 12.6)]],
}


def sheet(out):
    from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont
    C = 256
    im = Image.new("RGBA", (C * CELLS, C * CELLS), (0, 0, 0, 0))
    big = 3

    def put(cell, mask, edge):
        """Red where it is filled, black in its outline."""
        fat = mask.filter(ImageFilter.MaxFilter(edge * 2 + 1)).resize((C, C), Image.LANCZOS)
        fill = mask.resize((C, C), Image.LANCZOS)
        im.paste(Image.merge("RGBA", (fill, fill, fill, fat)), (cell % CELLS * C, cell // CELLS * C))

    for i in range(10):
        m = Image.new("L", (C * big, C * big), 0)
        u = 12.4 * big
        for a, ring in enumerate(DIGITS[str(i)]):
            part = Image.new("L", m.size, 0)
            ImageDraw.Draw(part).polygon([(C * big / 2 + (x - 5 + 0.16 * (y - 8)) * u, C * big / 2 - (y - 8) * u) for x, y in ring], fill=255)
            m = ImageChops.subtract(m, part) if a else part
        put(i, m, 9 * big)
    logos = pathlib.Path(os.environ.get("TMPDIR", "/tmp")) / "robot_logos"
    logos.mkdir(exist_ok=True)
    subprocess.run(["node", str(HERE / "tools/logos.js"), str(HERE / "clubs/logos"), str(logos), str(C)], check=True)
    font = next(p for p in ("/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf", "C:/Windows/Fonts/arialbd.ttf") if pathlib.Path(p).exists())
    for i, (cid, c) in enumerate(CLUBS.items()):
        cell = 10 + i
        im.paste(Image.open(logos / (cid + ".png")).convert("RGBA").resize((C, C)), (cell % CELLS * C, cell // CELLS * C))
        m = Image.new("L", (C * big, C * big), 0)
        ImageDraw.Draw(m).text((C * big / 2, C * big / 2), c["short"], font=ImageFont.truetype(font, 100 * big), fill=255, anchor="mm")
        put(18 + i, m, 3 * big)
    im.save(out)


# ---- Poses --------------------------------------------------------------------------------
def rot(axis, deg):
    a = np.array(axis, float) / np.linalg.norm(axis)
    t = math.radians(deg)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + math.sin(t) * K + (1 - math.cos(t)) * K @ K


def turned(x=0, y=0, z=0):
    """Degrees: x leans to its left, y turns to its left, z tips it back (below 0: forward)."""
    return rot((0, 1, 0), y) @ rot((0, 0, 1), z) @ rot((1, 0, 0), x)


def degrees(m):
    """The engine's Euler angles (x, then y, then z)."""
    return tuple(math.degrees(v) for v in (math.atan2(m[2, 1], m[2, 2]), math.asin(max(-1, min(1, -m[2, 0]))), math.atan2(m[1, 0], m[0, 0])))


def frame(d, n):
    d = d / np.linalg.norm(d)
    n = n - d * (n @ d)
    n = n / np.linalg.norm(n)
    return np.column_stack([d, n, np.cross(d, n)])


def chain(rest, start, end, pole, side_rest):
    """Turns a chain of two from `rest` (three joints) so that it goes from start to end, its joint out towards `pole`."""
    u, v = rest[1] - rest[0], rest[2] - rest[1]
    a, b = np.linalg.norm(u), np.linalg.norm(v)
    d = end - start
    far = min(max(np.linalg.norm(d), abs(a - b) + 0.03), (a + b) * 0.998)
    w = d / np.linalg.norm(d)
    out = pole - w * (pole @ w)
    out /= np.linalg.norm(out)
    t = (a * a + far * far - b * b) / (2 * far)
    mid = w * t + out * math.sqrt(max(0, a * a - t * t))
    n = np.cross(out, w)
    return frame(mid, n) @ frame(u, side_rest).T, frame(w * far - mid, n) @ frame(v, side_rest).T


# Where things go, in shares of the robot's own arm and leg, so that a pose fits every mix.
# hips: how far down, ahead; body, chest, head: turned(); feet and hands, right then left: (ahead, up, out), and how
# the foot is tipped. Hands go from their shoulder.
POSES = {
    "stand": dict(drop=0.02, body=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), feet=[((0.05, 0, 0.09), 0, -14), ((-0.05, 0, 0.09), 0, 16)], hands=[(0.10, -0.90, 0.22), (0.06, -0.92, 0.22)]),
    "proud": dict(drop=0.03, body=(2, 8, 0), chest=(-2, 14, 3), head=(0, 16, -4), feet=[((-0.06, 0, 0.14), 0, -22), ((0.10, 0, 0.10), 0, 8)], hands=[(0.16, -0.66, 0.34), (0.02, -0.92, 0.26)]),
    "set": dict(drop=0.36, body=(0, 0, -30), chest=(0, 4, -40), head=(0, 0, -6), feet=[((0.10, 0, 0.20), 0, -10), ((-0.26, 0.02, 0.18), -14, 12)], hands=[(0.66, -0.30, 0.02), (0.62, -0.24, 0.06)]),
    "sprint": dict(drop=0.10, body=(0, 8, -14), chest=(0, -14, -18), head=(0, 0, -4), feet=[((0.42, 0.40, 0.0), 10, 0), ((-0.62, 0.20, 0.0), -58, 0)], hands=[(-0.44, -0.44, 0.12), (0.46, -0.24, -0.02)]),
    "throw": dict(drop=0.10, body=(0, -40, 2), chest=(0, -62, 6), head=(0, -4, 0), feet=[((-0.30, 0, 0.10), 0, -50), ((0.34, 0, 0.12), 0, 6)], hands=[(-0.20, 0.34, 0.42), (0.50, 0.04, 0.10)]),
    "reach": dict(drop=0.05, body=(6, -10, -4), chest=(8, -20, 6), head=(0, -8, 22), feet=[((-0.36, 0.14, 0.02), -40, 0), ((0.18, 0.0, 0.04), 0, 0)], hands=[(0.46, 0.76, -0.04), (0.40, 0.74, -0.06)]),
    "hip": dict(drop=0.02, body=(5, 10, 0), chest=(-5, 6, 2), head=(3, 14, 2), feet=[((0.02, 0, 0.04), 0, -8), ((0.06, 0, 0.22), 0, 26)], hands=[(0.02, -0.92, 0.22), (0.08, -0.56, 0.22)]),
}


def pose(k, name):
    """Bone turns (degrees) and the hips' move for a pose (its name, or what it says; `ankles`: where those are, in metres)."""
    p, j = POSES[name] if isinstance(name, str) else name, k.j
    at = {n: np.array(v) for n, v, _ in k.bones}
    up = {n: u for n, _, u in k.bones}
    G = {"pelvis": turned(*p["body"]), "chest": turned(*p["chest"]), "head": turned(*p["head"])}
    leg = j["thigh"] + j["shin"]
    hips = at["pelvis"] - np.array([0, p["drop"] * leg, 0])
    P = {"pelvis": hips}
    P["chest"] = hips + G["pelvis"] @ (at["chest"] - at["pelvis"])
    P["head"] = P["chest"] + G["chest"] @ (at["head"] - at["chest"])
    arm_ = j["upper"] + j["fore"]
    yaw = turned(0, p["chest"][1], 0)
    for i, (n, s) in enumerate((("r", 1), ("l", -1))):
        a = "thigh_" + n
        start = hips + G["pelvis"] @ (at[a] - at["pelvis"])
        (fx, fy, fo), tip, toe = p["feet"][i]
        end = np.array([fx * leg, j["ankle"] + fy * leg, s * (j["hip_z"] + fo * leg * 0.6)])
        if "ankles" in p:
            x, y, o = p["ankles"][i]
            end = np.array([x, y, s * (j["hip_z"] + o)])
        aim = turned(0, toe, 0)
        G[a], G["shin_" + n] = chain([at[a], at["shin_" + n], at["foot_" + n]], start, end, aim @ np.array([1.0, 0.12, 0.0]), np.array([0, 0, -1.0]))
        G["foot_" + n] = turned(0, toe, tip)
        # (The elbow points back and out.)
        b = "arm_" + n
        start = P["chest"] + G["chest"] @ (at[b] - at["chest"])
        x, y, z = p["hands"][i]
        end = start + yaw @ (np.array([x, y, s * z]) * arm_)
        G[b], G["fore_" + n] = chain([at[b], at["fore_" + n], at["hand_" + n]], start, end, yaw @ np.array([-0.75, -0.55, s * 0.55]), np.array([0, s * R, R]))
        G["hand_" + n] = G["fore_" + n]
    turn = {n: degrees((G[up[n]].T if up[n] else np.eye(3)) @ g) for n, g in G.items()}
    return turn, hips - at["pelvis"]


# ---- Text ---------------------------------------------------------------------------------
def num(x):
    return ("%.4f" % x).rstrip("0").rstrip(".") if abs(x) > 5e-5 else "0"


def vec(p):
    return "(%s)" % ", ".join(num(x) for x in p)


def part(name, k, poses):
    rows = []
    for i, b in enumerate(k.blocks):
        c = ((b["what"] + 0.5) / 10, (i % 58 + 1) / 60, 1.0 if b["bone"][:3] in ("arm", "for", "han") else 0.0)
        r = "round: %s, " % num(b["r"]) if b["r"] else ""
        rows.append('(name: "%s_%d", points: [%s], %scolor: Some(%s), material: "%s", bone: "%s", collide: false),' % (b["slot"], i, ", ".join(vec(p) for p in b["pts"]), r, vec(c), name, b["bone"]))
    rows.append('(name: "solid", box: (0.12, %s, 0.16), at: (0, %s, 0), render: false),' % (num(k.tall / 2), num(k.tall / 2)))
    bones = ", ".join('(name: "%s", pivot: %s, parent: "%s")' % (n, vec(p), u) for n, p, u in k.bones)
    clips = []
    for n in poses:
        turn, move = pose(k, n)
        clips.append('(name: "%s", length: 1, loop: true, tracks: [%s])' % (n, ", ".join('(bone: "%s", turn: [(0, %s)]%s)' % (b, vec(t), ", move: [(0, %s)]" % vec(move) if b == "pelvis" else "") for b, t in turn.items())))
    return '        (name: "%s", pieces: [\n            %s\n        ], bones: [%s], clips: [%s]),' % (name, "\n            ".join(rows), bones, ", ".join(clips))


def robot(club, number, away=False, **spec):
    k = build(spec)
    return dict(club=club, number=number, away=away, k=k)


def scene(cast, camera, sun=(0.70, 0.62, 0.42)):
    """`cast`: (robot, pose, (x, z), facing in degrees)."""
    mats, parts, spawn = [], [], []
    for i, (r, p, (x, z), yaw) in enumerate(cast):
        n = "bot%d" % i
        mats.append(material(n, r["k"], r["club"], r["number"], r["away"]))
        parts.append(part(n, r["k"], [p]))
        a = math.radians(yaw) / 2
        spawn.append('(components: {"Name": "%s", "Transform": (pos: %s, rot: (0, %s, 0, %s)), "Shape": (part: "%s"), "Animator": (clip: "%s")}),' % (n, vec((x, r["k"].tall / 2, z)), num(math.sin(a)), num(math.cos(a)), n, p))
    eye, target, fov = camera
    nl = "\n        "
    return """// The modular robot players. Generated by tools/gen_robots.py: edit that.
(
    name: "robots", fixed_hz: 120, frame_hz: 60, max_substeps: 4,
    systems: (fixed: ["animate"]),
    look: Some((sun: (dir: %s), sky: (zenith: (0.30, 0.55, 0.92), horizon: (0.36, 0.68, 0.98), clouds: 0), shadows: (ao: 0), ink: (wide: 0.006, most: 5, color: (0.07, 0.05, 0.12)))),
    materials: [
        %s
        (name: "ground", vars: [("yd", "abs(fract(p.x / 4.572 + 0.72) - 0.5) * 4.572")], color: "mix(mix(#a9dc9a, #9bd392, step(0.5, fract(p.x / 9.144 + 0.36))), #fffdf6, step(yd, 0.055))", cel: Some((shade: "lit * #b3b4e0", ink: "0"))),
    ],
    parts: [
%s
    ],
    spawn: [
        (components: {"Name": "camera", "Transform": (pos: %s), "Camera": (target: %s, fov_y_deg: %s)}),
        (components: {"Name": "ground", "Transform": (pos: (0, -0.5, 0)), "Shape": (box: (80, 0.5, 80)), "Material": (color: (0.7, 0.8, 0.9), shader: "ground")}),
        %s
    ],
)
""" % (vec(sun), nl.join(mats), "\n".join(parts), vec(eye), vec(target), num(fov), nl.join(spawn))


# ---- The body --------------------------------------------------------------------------------
LIMBS = ["pelvis", "chest", "head"] + [b + "_" + n for n in "rl" for b in ("arm", "fore", "hand", "thigh", "shin", "foot")]
# What a limb weighs at least, as a share of the whole: motors go down to the fingertips.
LEAST = {"head": 0.030, "arm": 0.020, "fore": 0.015, "hand": 0.008, "thigh": 0.070, "shin": 0.040, "foot": 0.013}


def filled(pts, n, rng):
    """`n` points spread evenly inside a block."""
    from scipy.spatial import ConvexHull
    P = np.array(pts)
    e = ConvexHull(P).equations
    out = np.empty((0, 3))
    while len(out) < n:
        q = rng.uniform(P.min(0), P.max(0), (4 * n, 3))
        out = np.vstack([out, q[(q @ e[:, :3].T + e[:, 3] <= 1e-9).all(1)]])
    return out[:n]


def boxes(k):
    """The one box each limb is to physics, by bone: (low, high) corners in the limb's own frame, and
    what it weighs. It holds what is drawn but for the last few percent, so that a spike doesn't make
    a wall. Arms are measured along the arm: (ahead, up the arm, out)."""
    rng = np.random.default_rng(7)
    j, out = k.j, {}
    for bone in LIMBS:
        if bone.endswith("_l"):
            continue
        own = [b for b in k.blocks if b["bone"] == bone or bone == "hand_r" and b["bone"].startswith("hand_") and b["bone"].endswith("_r")]
        vol = [volume(b["pts"]) for b in own]
        solid = [(b, v) for b, v in zip(own, vol) if not b["free"]]
        whole = sum(v for _, v in solid)
        q = np.vstack([filled(b["pts"], max(20, int(4000 * v / whole)), rng) for b, v in solid])
        if bone[:3] in ("arm", "for", "han"):
            y, z = q[:, 1] - j["shoulder"], q[:, 2] - j["shoulder_z"]
            q = np.column_stack([q[:, 0], R * (y - z), R * (y + z)])
        lo, hi = np.quantile(q, 0.03, 0), np.quantile(q, 0.97, 0)
        lo, hi = lo - (hi - lo) * 0.032, hi + (hi - lo) * 0.032
        out[bone] = (lo, hi, sum(v * DENSITY[b["what"]] for b, v in zip(own, vol)))
    return out


def body(k):
    """`doll:` of a robot: boxes that hang together as its joints do, and its weight."""
    j, box = k.j, boxes(k)
    whole = sizes(k)["mass"]
    kg = {b: v[2] for b, v in box.items()}
    kg["chest"] += 0.6 * INSIDE
    kg["pelvis"] += 0.4 * INSIDE
    kg = {b: max(v, LEAST.get(b.split("_")[0], 0) * whole) for b, v in kg.items()}
    out = []

    def limb(bone, a, b, wide, **more):
        share = kg[bone.replace("_l", "_r")] / whole
        out.append('(bone: "%s", from: Some(%s), to: %s, wide: %s, share: %s%s)' % (bone, vec(a), vec(b), num(wide), num(share), "".join(", %s: %s" % x for x in more.items())))

    def upright(bone, z=0.0, s=0, **more):
        lo, hi, _ = box[bone.replace("_l", "_r")]
        x, zm = (lo[0] + hi[0]) / 2, s * (lo[2] + hi[2]) / 2 if s else 0.0
        half = ((hi[0] - lo[0]) / 2, (hi[2] - lo[2]) / 2 if s else max(-lo[2], hi[2]))
        ends = [(x, hi[1], zm), (x, lo[1], zm)]
        limb(bone, *(ends if s else ends[::-1]), min(half), block="Some((%s, %s))" % tuple(num(v) for v in half), **more)

    upright("pelvis")
    upright("chest", swing=46, twist=62, rub=5)
    upright("head", swing=46, twist=78, rub=2)
    for n, s in (("r", 1), ("l", -1)):
        def along(bone, **more):
            lo, hi, _ = box[bone + "_r"]
            x, o = (lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2
            at = lambda t: (x, j["shoulder"] + R * (t + o), s * (j["shoulder_z"] + R * (o - t)))  # noqa: E731
            half = ((hi[0] - lo[0]) / 2, (hi[2] - lo[2]) / 2)
            if bone == "hand":
                # (Fingers and palm are round: that is what a ball is caught with.)
                limb(bone + "_" + n, at(hi[1]), at(lo[1]), 0.5 * (hi[0] - lo[0]), **more)
            else:
                limb(bone + "_" + n, at(hi[1]), at(lo[1]), min(half), block="Some((%s, %s))" % tuple(num(v) for v in half), **more)
        along("arm", cone="Some((0.62, -0.30, %.2f))" % (0.72 * s), swing=124, twist=80, rub=1.2)
        along("fore", hinge="Some((0, %.5f, %.5f))" % (R * s, R), least=-4, most=148, rub=0.6, apart="true")
        along("hand", swing=62, twist=100, rub=0.2, apart="true")
        upright("thigh_" + n, s=s, cone="Some((0.62, -0.77, %.2f))" % (0.12 * s), swing=74, twist=34, rub=3)
        upright("shin_" + n, s=s, hinge="Some((0, 0, -1))", least=-2, most=145, rub=1.5, apart="true")
        lo, hi, _ = box["foot_r"]
        z, h = s * (lo[2] + hi[2]) / 2, 0.5 * min(hi[1], 0.10)
        limb("foot_" + n, (lo[0], h, z), (hi[0], h, z), h, swing=42, twist=22, rub=0.8, apart="true", sole=num((hi[2] - lo[2]) / 2))
    return 'doll: Some((mass: %s, grip: (0, %s, 0), rise: ("still", "still"), limbs: [%s])),' % (num(whole), num(j["neck"]), ", ".join(out))


def player(name, r):
    """A robot that plays: drawn, with a body, and one clip that does nothing (physics moves it)."""
    # (Two of them, the same but for the lamps on its hands: `eyes` in its material.)
    still = 'clips: [%s], faces: Some((looks: [("off", 0, 0), ("on", 1, 0)]))' % ", ".join('(name: "%s", length: 1, loop: true, face: [(0, "%s")], tracks: [(bone: "head", turn: [(0, (0, 0, 0))])])' % x for x in (("still", "off"), ("holds", "on")))
    text = part(name, r["k"], [])
    assert text.count("clips: []") == 1
    return text.replace("clips: []", body(r["k"]) + " " + still)


FOUR = [
    robot("kites", 72, head="block", core="slab", shoulders="slab", arms="slab", hips="slab", legs="slab", feet="slab"),
    robot("kites", 7, head="cage", core="stock", shoulders="stock", arms="stock", hips="stock", legs="stock", feet="stock"),
    robot("kites", 24, head="swept", core="curve", shoulders="curve", arms="curve", hips="curve", legs="curve", feet="curve"),
    robot("kites", 11, head="crest", core="blade", shoulders="blade", arms="blade", hips="blade", legs="blade", feet="blade"),
]


def whole(line, head, **other):
    """A robot all of one line, but for what `other` names."""
    return dict({k: line for k in SLOTS if k != "head"}, head=head, **other)


MIX = [
    ("kites", 7, whole("stock", "ram", shoulders="slab"), "proud"), ("herons", 18, whole("curve", "visor", legs="blade", feet="blade"), "hip"),
    ("moths", 31, whole("stock", "drum", arms="slab"), "stand"), ("hares", 14, whole("blade", "hare", hips="curve"), "stand"),
    ("mantas", 9, whole("curve", "swept", shoulders="stock"), "hip"), ("lanterns", 55, whole("slab", "cage", legs="stock", feet="stock", hips="stock"), "proud"),
    ("salamanders", 80, whole("blade", "crest", shoulders="slab", arms="stock"), "stand"), ("yaks", 74, whole("slab", "block"), "proud"),
]
ACTION = [("salamanders", 80, whole("blade", "hare"), "sprint", 2.05, 50), ("kites", 12, whole("stock", "visor"), "throw", 0.72, 45), ("salamanders", 3, whole("curve", "swept"), "reach", -0.50, 40), ("kites", 66, whole("slab", "ram"), "set", -1.55, 50)]


def pictures():
    """The scenes that show them: four lines, eight clubs, at work, the heads."""
    zs = (1.56, 0.42, -0.50, -1.30)
    yield "robots", scene([(r, p, (0, z), yaw) for r, p, z, yaw in zip(FOUR, ("proud", "proud", "hip", "stand"), zs, (24, 28, 24, 30))], ((7.2, 1.30, 0.1), (0, 0.98, 0.1), 18.5))
    yield "robots_clubs", scene([(robot(c, n, **m), p, (0.35 * (i % 2), 3.22 - 0.92 * i), 26 - 3.5 * i) for i, (c, n, m, p) in enumerate(MIX)], ((11.5, 1.45, 0), (0, 0.97, 0), 15.2))
    yield "robots_action", scene([(robot(c, n, **m), p, (0, z), yaw) for c, n, m, p, z, yaw in ACTION], ((7.6, 1.25, 0.0), (0, 1.10, 0.0), 20))
    yield "robots_heads", scene([(robot(c, 10 + 11 * i, **whole("curve", h)), "stand", (0, 2.10 - 0.60 * i), 34) for i, (h, c) in enumerate(zip(SLOTS["head"], CLUBS))], ((9, 1.80, 0), (0, 1.76, 0), 7.4))


# ---- The page ------------------------------------------------------------------------------
def cut(pts, r):
    """A block with its edges taken off by `r`: points and triangles (flat faces, outward)."""
    from scipy.spatial import ConvexHull, HalfspaceIntersection
    P = np.array(pts)
    h = ConvexHull(P)
    if r > 0:
        planes = np.unique(np.round(h.equations, 5), axis=0)
        try:
            inner = HalfspaceIntersection(planes + np.array([0, 0, 0, r]), P[h.vertices].mean(0)).intersections
            near = np.abs(inner @ planes[:, :3].T + planes[:, 3] + r) < 1e-5
            P = np.unique(np.round([q + r * planes[i, :3] for q, on in zip(inner, near) for i in np.where(on)[0]], 4), axis=0)
            h = ConvexHull(P)
        except Exception:
            pass
    ids = {v: i for i, v in enumerate(h.vertices)}
    tris = []
    for t, e in zip(h.simplices, h.equations):
        a, b, c = P[t]
        tris.append([ids[i] for i in (t if np.cross(b - a, c - a) @ e[:3] > 0 else t[::-1])])
    return P[h.vertices], tris


def page(out):
    """Every part by itself, for the page that puts them together: points from their bone's joint."""
    parts = {}
    for slot, names in SLOTS.items():
        parts[slot] = {}
        for name, entry in names.items():
            k = build(whole(name if slot != "head" else "stock", name if slot == "head" else "ram"))
            at = {n: np.array(v) for n, v, _ in k.bones}
            blocks = []
            for b in k.blocks:
                if b["slot"] != slot or b["bone"].endswith("_l"):
                    continue
                P, T = cut(b["pts"], b["r"])
                # (The page has no fingers to bend: they belong to the hand there.)
                b = dict(b, bone="hand_r") if b["bone"].startswith("hand_") else b
                blocks.append([b["bone"].removesuffix("_r"), GLASS if b["what"] == LIGHT else b["what"], int(b["free"]), round(volume(b["pts"]) * DENSITY[b["what"]], 3), [round(float(x), 4) for x in (P - at[b["bone"]]).ravel()], [int(i) for t in T for i in t]])
            parts[slot][name] = dict(joints=entry[1:], blocks=blocks)
    glsl = lambda e: e.replace("vec2<f32>", "vec2")  # noqa: E731
    clubs = [dict(id=c, name=v["town"] + " " + v["name"], home=scheme(c), away=scheme(c, True), livery=[glsl(e) for e in LIVERIES[c]]) for c, v in CLUBS.items()]
    data = dict(inside=INSIDE, parts=parts, clubs=clubs, poses=POSES)
    out.write_text(json.dumps(data, separators=(",", ":")))


if __name__ == "__main__":
    (HERE / "scenes/tex").mkdir(parents=True, exist_ok=True)
    if "--no-sheet" not in sys.argv:
        sheet(HERE / "scenes/tex/robots.png")
    for name, text in pictures():
        # (Only the first is kept; the others are for the pictures on the page.)
        if name != "robots" and "--pictures" not in sys.argv:
            continue
        (HERE / "scenes" / (name + ".ron")).write_text(text)
    page(HERE / "robots/parts.json")
