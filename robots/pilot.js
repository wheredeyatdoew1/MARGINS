// The pilots' bodies: smooth cages worked out from a few choices. The page subdivides them itself; tools/gen_pilots.js
// hands the same cages to RUSSET, which does the same subdivision. Metres; x is forward, y up, +z the pilot's right.
(function (root) {
const { sin, cos, PI, abs, sqrt, max, min, sign } = Math, D = PI / 180;
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => { const l = sqrt(dot(a, a)) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const lerp = (a, b, k) => a + (b - a) * k, pw = (v, e) => sign(v) * abs(v) ** e;
const through = (pts, x) => { let i = 0; while (i < pts.length - 2 && x > pts[i + 1][0]) i++; const [a, b] = [pts[i], pts[i + 1]], k = min(1, max(0, (x - a[0]) / (b[0] - a[0]))); return a[1] + (b[1] - a[1]) * k * k * (3 - 2 * k); };

// ---- Nets ----
// An end is closed by a small grid of squares rather than a fan: many edges meeting in one corner never come out smooth.
function close(pts, faces, r, turn, top) {
  const n = r.length, at = (f) => faces.push(turn ? f.reverse() : f);
  if (n % 4) { if (top) { pts.push(top); const t = pts.length - 1; r.forEach((i, k) => at([i, r[(k + 1) % n], t])); } else at(r.slice()); return; }
  const m = n / 4, mid = r.reduce((c, i) => add(c, pts[i], 1 / n), [0, 0, 0]), up = top ? add(top, mid, -1) : [0, 0, 0], grid = [];
  for (let j = 0; j <= m; j++) for (let i = 0; i <= m; i++) {
    const edge = j === 0 ? i : i === m ? m + j : j === m ? 3 * m - i : i === 0 ? 4 * m - j : -1;
    if (edge >= 0) { grid.push(r[edge % n]); continue; }
    const u = i / m, v = j / m, P = (k) => pts[r[k % n]], U = 2 * u - 1, W = 2 * v - 1; let p = [0, 0, 0];
    for (const [q, w] of [[P(i), 1 - v], [P(3 * m - i), v], [P(4 * m - j), 1 - u], [P(m + j), u], [P(0), -(1 - u) * (1 - v)], [P(m), -u * (1 - v)], [P(2 * m), -u * v], [P(3 * m), -(1 - u) * v]]) p = add(p, q, w);
    grid.push(pts.push(add(p, up, sqrt((1 - U * U) * (1 - W * W)))) - 1);
  }
  for (let j = 0; j < m; j++) for (let i = 0; i < m; i++) { const o = j * (m + 1) + i; at([grid[o], grid[o + 1], grid[o + m + 2], grid[o + m + 1]]); }
}
function done(pts, faces) { // only the corners in use, facing outward
  let vol = 0; for (const f of faces) for (let i = 1; i < f.length - 1; i++) vol += dot(pts[f[0]], cross(pts[f[i]], pts[f[i + 1]]));
  const to = new Map(), out = []; faces = faces.map((f) => f.map((i) => { if (!to.has(i)) to.set(i, out.push(pts[i]) - 1); return to.get(i); }));
  return { pts: out, faces: vol < 0 ? faces.map((f) => f.reverse()) : faces };
}
function rings(list, tip, tail) { // rings of as many corners each, closed at both ends, up to a point if one is given
  const n = list[0].length, pts = list.flat(), faces = [], ring = (k) => Array.from({ length: n }, (_, i) => k * n + i);
  for (let k = 0; k < list.length - 1; k++) for (let i = 0; i < n; i++) { const j = (i + 1) % n; faces.push([k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i]); }
  close(pts, faces, ring(0), true, tail); close(pts, faces, ring(list.length - 1), false, tip);
  return done(pts, faces);
}
function tube(path, size, n = 8, up = [1, 0, 0]) { // along a path; a size is a radius or [along up, across]; both ends rounded off
  let u = up; const out = path.map((p, i) => {
    const w = unit(add(path[min(i + 1, path.length - 1)], path[max(i - 1, 0)], -1)); u = unit(add(u, w, -dot(u, w))); const v = cross(w, u), [a, b] = [].concat(size[i], size[i]);
    return Array.from({ length: n }, (_, j) => { const t = 2 * PI * j / n; return add(add(p, u, a * cos(t)), v, (Array.isArray(size[i]) ? size[i][1] : b) * sin(t)); });
  });
  return rings(out);
}
const ball = (c, r, n = 8) => { const [a, b, d] = [].concat(r, r, r).slice(0, 3); const R = Array.isArray(r) ? r : [a, b, d]; return rings([-50, 0, 50].map((e) => Array.from({ length: n }, (_, j) => { const t = 2 * PI * j / n; return [c[0] + R[0] * 1.1 * cos(e * D) * cos(t), c[1] + R[1] * 1.1 * sin(e * D), c[2] + R[2] * 1.1 * cos(e * D) * sin(t)]; })), [c[0], c[1] + R[1] * 1.08, c[2]], [c[0], c[1] - R[1] * 1.08, c[2]]); };
const level = (y, hx, hz, x = 0, e = .85, n = 12) => Array.from({ length: n }, (_, i) => { const t = 2 * PI * i / n; return [x + hx * pw(cos(t), e), y, hz * pw(sin(t), e)]; });
const flip = (net) => ({ pts: net.pts.map(([x, y, z]) => [x, y, -z]), faces: net.faces.map((f) => f.slice().reverse()) });

function subdivide({ pts, faces }) { // one step of Catmull and Clark's rule
  const E = new Map(), key = (a, b) => (a < b ? a * 1e5 + b : b * 1e5 + a), mean = (l) => l.reduce((s, p) => add(s, p), [0, 0, 0]).map((v) => v / l.length);
  const F = faces.map((f) => mean(f.map((i) => pts[i]))), vf = pts.map(() => []), ve = pts.map(() => []);
  faces.forEach((f, k) => f.forEach((a, i) => { vf[a].push(F[k]); const b = f[(i + 1) % f.length], id = key(a, b); if (!E.has(id)) { E.set(id, { a, b, f: [] }); const m = mean([pts[a], pts[b]]); ve[a].push(m); ve[b].push(m); } E.get(id).f.push(F[k]); }));
  const out = pts.map((p, i) => { const n = vf[i].length, q = mean(vf[i]), r = mean(ve[i]); return p.map((v, c) => (q[c] + 2 * r[c] + (n - 3) * v) / n); });
  const at = F.map((p) => out.push(p) - 1); for (const e of E.values()) e.i = out.push(mean([pts[e.a], pts[e.b], ...e.f])) - 1;
  return { pts: out, faces: faces.flatMap((f, k) => f.map((a, i) => [a, E.get(key(a, f[(i + 1) % f.length])).i, at[k], E.get(key(f[(i + f.length - 1) % f.length], a)).i])) };
}

// ---- Choices ----
const BODIES = { man: 'Man', woman: 'Woman' }, BUILDS = { slim: 'Slim', regular: 'Regular', stocky: 'Stocky' };
const FACE = { round: 'Round', square: 'Square', heart: 'Heart' };
const HAIR = { crop: 'Crop', sweep: 'Sweep', spikes: 'Spikes', curls: 'Curls', bob: 'Bob', long: 'Long', tail: 'Ponytail', buns: 'Buns' };
const OUTFIT = { bomber: 'Bomber', vest: 'Vest', street: 'Street', wind: 'Windbreaker' };
const SKIN = ['#fbe0c8', '#f2c49c', '#dda274', '#b97a4e', '#8a5434', '#5d3826'];
const TINT = ['#2a2230', '#5a3524', '#a5562c', '#e3b04b', '#c9c4d6', '#b8405a', '#4f7fd0'];
const EYE = [['#3a2230', '#a8653a'], ['#2c6f8c', '#69cfc0'], ['#2f4f9e', '#7fb4f2'], ['#2f7044', '#9bd46a'], ['#5a3a8e', '#b58ae6'], ['#8e5a14', '#f0bc4a']];
const DROP = .024; // (the head is worked out this much higher than it sits)
const CY = 1.275, HX = .186, HY = .205; // the head: its middle's height, and how far it reaches forward and up
// The head's outline, seen from the front (w) and from the side (x), by height from -1 (under the chin) to 1 (the crown):
// a wide brow, a dip at the eyes, full cheeks set low, and a small chin.
const WIDE = [[-1, 0], [-.97, .048], [-.88, .088], [-.72, .140], [-.52, .182], [-.32, .196], [-.10, .190], [.12, .186], [.34, .195], [.58, .180], [.80, .135], [.94, .076], [1, 0]];
const DEEP = [[-1, 0], [-.97, .100], [-.88, .142], [-.72, .160], [-.52, .168], [-.32, .177], [-.10, .170], [.12, .166], [.34, .184], [.58, .172], [.80, .132], [.94, .076], [1, 0]];
const BACK = [[-1, 0], [-.97, .030], [-.88, .060], [-.72, .100], [-.52, .142], [-.32, .172], [-.10, .190], [.12, .200], [.34, .198], [.58, .178], [.80, .132], [.94, .076], [1, 0]];
const SHAPE = { round: { w: 1.03, jaw: 1.03, chin: 0, cheek: .110 }, square: { w: 1, jaw: 1.09, chin: .003, cheek: .080 }, heart: { w: 1.01, jaw: .90, chin: .010, cheek: .100 } };
const line = (pts, x) => { let i = 0; while (i < pts.length - 2 && x > pts[i + 1][0]) i++; const [a, b] = [pts[i], pts[i + 1]]; return a[1] + (b[1] - a[1]) * min(1, max(0, (x - a[0]) / (b[0] - a[0]))); };

// A point of the head: around from the front (90 is its right side), up from its middle, and how far out (1 is the skin).
function skull(shape, az, el, out = 1) {
  const s = SHAPE[shape], t = sin(el * D), a = ((az + 540) % 360) - 180, bump = (A, E, r) => Math.exp(-(((abs(a) - A) / r) ** 2) - ((el - E) / (r * .78)) ** 2), jaw = lerp(1, s.jaw, min(1, max(0, -t - .3) / .35));
  const k = out * (1 + s.cheek * bump(46, -26, 24) - .125 * bump(50, 6, 22) + .040 * bump(40, 31, 24)), front = cos(a * D) >= 0;
  return [line(front ? DEEP : BACK, t) * k * pw(cos(a * D), front ? .88 : .95), CY + (HY + (t < 0 ? s.chin * -t : 0)) * out * t, line(WIDE, t) * s.w * jaw * k * pw(sin(a * D), .92)];
}
const HEADN = 24;
const headNet = (shape) => rings([-66, -54, -41, -28, -15, -2, 11, 24, 39, 56].map((el) => Array.from({ length: HEADN }, (_, i) => skull(shape, i * 360 / HEADN, el, 1.012))), skull(shape, 0, 90, 1.0), skull(shape, 0, -90, 1.0));

// Hair that covers the head from the crown down to `edge(around)`, `thick` beyond the skin.
function cap(shape, edge, thick, n = 24, low = 0) {
  const at = (k, f) => Array.from({ length: n }, (_, i) => { const a = i * 360 / n, s = a > 180 ? a - 360 : a, e = edge(s); return f(a, s, e); });
  const rows = [at(0, (a, s, e) => skull(shape, a, e + 6, .93)), at(0, (a, s, e) => skull(shape, a, e, 1 + thick(s, 0) * .55 + low))];
  for (const k of [.12, .35, .6, .82]) rows.push(at(k, (a, s, e) => skull(shape, a, lerp(e, 90, k), 1 + thick(s, k))));
  return rings(rows, skull(shape, 0, 90, 1 + thick(0, 1)));
}
// A lock from one place on the head to another: [around, up, out] three or four times, wide and thick in metres.
const lock = (shape, way, wide, thick, n = 6) => { const p = way.map((w) => skull(shape, ...w)), m = p.length - 1; return tube(p, p.map((_, i) => { const k = i / m, f = k < .5 ? lerp(.75, 1, k * 2) : lerp(1, .12, (k - .5) * 2); return [thick * f, wide * f]; }), n, unit(add(p[0], [0, CY, 0], -1))); };
const STYLES = {
  crop: (h) => [cap(h, (s) => through([[0, 38], [38, 34], [62, 12], [80, 8], [100, -4], [140, -34], [180, -38]], abs(s)), (s, k) => .06 + .07 * k + (abs(s) < 40 ? .05 * (1 - k) : 0)),
    lock(h, [[30, 60, 1.12], [18, 50, 1.22], [2, 42, 1.22], [-18, 34, 1.12]], .050, .030), lock(h, [[-8, 66, 1.12], [-20, 52, 1.22], [-36, 42, 1.20], [-52, 30, 1.10]], .046, .028)],
  sweep: (h) => [cap(h, (s) => through([[-180, -40], [-130, -36], [-100, -6], [-78, 6], [-60, 14], [-34, 24], [0, 34], [30, 44], [56, 26], [78, 6], [100, -6], [130, -36], [180, -40]], s), (s, k) => .08 + .08 * k),
    lock(h, [[42, 62, 1.10], [14, 58, 1.28], [-22, 38, 1.27], [-56, 12, 1.13]], .064, .036), lock(h, [[38, 74, 1.10], [-10, 74, 1.27], [-52, 48, 1.26], [-80, 14, 1.14]], .060, .034), lock(h, [[48, 56, 1.10], [62, 40, 1.18], [74, 20, 1.14], [82, 2, 1.06]], .036, .022)],
  spikes: (h) => [cap(h, (s) => through([[0, 36], [40, 30], [64, 10], [90, 2], [120, -24], [180, -36]], abs(s)), (s, k) => .07 + .05 * k),
    ...[[0, 46, 30], [38, 40, 26], [-38, 40, 26], [0, 78, 34], [62, 60, 30], [-62, 60, 30], [100, 40, 28], [-100, 40, 28], [140, 46, 30], [-140, 46, 30], [180, 30, 28], [180, 66, 32]].map(([a, e, l]) => { const p = skull(h, a, e, 1.0), o = unit(add(p, [-.02, CY - .06, 0], -1)), t = add(add(p, o, l * .0046), [-.012, .020, 0]); return tube([p, add(add(p, o, l * .0022), [0, .004, 0]), t], [.052, .036, .004], 6); })],
  curls: (h) => [cap(h, (s) => through([[0, 40], [44, 32], [70, 8], [100, -10], [140, -34], [180, -38]], abs(s)), () => .08),
    ...[[0, 44], [32, 42], [-32, 42], [62, 34], [-62, 34], [88, 14], [-88, 14], [16, 66], [-22, 68], [60, 62], [-64, 62], [104, 44], [-104, 44], [118, 6], [-118, 6], [140, 34], [-140, 34], [180, 40], [152, -14], [-152, -14], [180, 2], [180, 74], [120, 70], [-120, 70]].map(([a, e], i) => ball(skull(h, a, e, 1.13), .056 + .009 * sin(i * 7.3), 6))],
  bob: (h) => [cap(h, (s) => through([[0, 17], [30, 17], [44, 12], [54, -22], [62, -50], [80, -56], [110, -56], [180, -56]], abs(s)) + (abs(s) < 36 ? (Math.round(abs(s) / 15) % 2 ? 4 : 0) : 0), (s, k) => .10 + .06 * k + (abs(s) > 48 ? .20 * (1 - k) ** 2 : 0), 24, .05)],
  long: (h) => [cap(h, (s) => through([[0, 44], [22, 28], [42, 8], [54, -18], [66, -40], [90, -46], [180, -50]], abs(s)), (s, k) => .09 + .07 * k + (abs(s) > 50 ? .10 * (1 - k) : 0), 24, .03),
    rings([[1.32, 1], [1.20, 1.08], [1.06, 1.06], [.92, .96], [.82, .74], [.78, .40]].map(([y, k], i) => level(y, .072 * k, .215 * k, -.125 - .012 * i + (i > 3 ? .012 : 0), .9, 12))),
    ...[1, -1].map((g) => tube([skull(h, g * 60, 6, 1.10), skull(h, g * 66, -30, 1.20), [.055, 1.05, g * .172], [.062, .93, g * .150], [.055, .86, g * .132]], [[.034, .030], [.036, .036], [.030, .034], [.022, .026], [.004, .005]], 6)),
    lock(h, [[4, 80, 1.10], [20, 58, 1.22], [40, 34, 1.22], [58, 4, 1.12]], .052, .028), lock(h, [[-4, 80, 1.10], [-20, 58, 1.22], [-40, 34, 1.22], [-58, 4, 1.12]], .052, .028)],
  tail: (h) => [cap(h, (s) => through([[0, 34], [40, 30], [60, 8], [78, 2], [100, -10], [140, -34], [180, -40]], abs(s)), (s, k) => .06 + .07 * k),
    tube([[-.150, 1.40, 0], [-.225, 1.43, 0], [-.275, 1.33, 0], [-.270, 1.17, .01], [-.245, 1.02, .02], [-.215, .92, .03]], [.030, .060, .076, .068, .044, .006], 8, [0, 1, 0]),
    lock(h, [[34, 66, 1.10], [10, 54, 1.24], [-18, 36, 1.22], [-42, 16, 1.10]], .054, .030), lock(h, [[36, 60, 1.10], [46, 40, 1.18], [54, 20, 1.14], [62, -8, 1.06]], .034, .022), lock(h, [[-44, 52, 1.10], [-56, 32, 1.16], [-64, 8, 1.12], [-68, -20, 1.06]], .032, .020)],
  buns: (h) => [cap(h, (s) => through([[0, 20], [34, 18], [52, 6], [66, -10], [90, -14], [130, -34], [180, -40]], abs(s)) + (abs(s) < 40 && Math.round(s / 15) % 2 ? 5 : 0), (s, k) => .08 + .06 * k, 24, .04),
    ...[1, -1].map((g) => ball(add(skull(h, g * 104, 52, 1.22), [0, .02, g * .01]), .078)), ...[1, -1].map((g) => lock(h, [[g * 58, 24, 1.12], [g * 62, 0, 1.18], [g * 60, -30, 1.16], [g * 52, -52, 1.12]], .026, .018))],
};

// Where the arms go: elbow, hand, and which way the hand points, for the right and the left; `sit` is in the cockpit.
const trousersLegs = (leg, list) => { const l = leg(list), one = (s) => rings(l.map(([c, a, b]) => Array.from({ length: 12 }, (_, i) => [c[0] + a * cos(i * 30 * D), c[1], s * (c[2] + b * sin(i * 30 * D))]))), p = one(1), q = one(-1); return { pts: [...p.pts, ...q.pts], faces: [...p.faces, ...q.faces.map((f) => f.map((i) => i + p.pts.length))] }; };
const trousersCuff = (leg, low, high, r, r1) => trousersLegs(leg, [[low, r1 * .92], [low + .004, r1 + .004], [high - .004, r + .006], [high, r * .92]]);
const STAND = {
  sit: [[[.02, .74, .27], [.215, .74, .165], [.5, .5, -.3]], [[.02, .74, -.27], [.215, .74, -.165], [.5, .5, .3]]],
  COOL: [[[-.03, .76, .264], [.03, .585, .266], [.1, -1, 0]], [[-.07, .75, -.31], [.06, .665, -.185], [.6, -.2, .6]]],
  GRITTY: [[[-.03, .75, .29], [.07, .61, .30], [.5, -1, -.1]], [[-.03, .75, -.29], [.07, .61, -.30], [.5, -1, .1]]],
  SHOWY: [[[.03, .92, .35], [.07, 1.13, .345], [.1, 1, .05]], [[-.07, .75, -.31], [.06, .665, -.185], [.6, -.2, .6]]],
  HOT: [[[-.10, .76, .27], [.10, .72, .275], [1, .15, -.1]], [[-.10, .76, -.27], [.10, .72, -.275], [1, .15, .1]]],
};
// How wide the feet stand, by the same names.
const FEET = { COOL: .075, GRITTY: .115, SHOWY: .085, HOT: .120 };

// ---- Clothes ----
// One net for a whole garment: a body, and sleeves that grow out of it. `rows` are (height, how far off the body); `size`
// gives the body's half depth, half width and shift at a height. `open`: how far around from the front its edges stand.
function garment({ rows, size, open, sleeves, thick = .010 }) {
  const cols = open ? [open, (open + 67.5) / 2, 67.5, 90, 112.5, 135, 157.5, 180, 202.5, 225, 247.5, 270, 292.5, 360 - (open + 67.5) / 2, 360 - open] : Array.from({ length: 16 }, (_, i) => i * 22.5), n = cols.length;
  const spot = (y, d, c) => { const [a, b, x] = size(y); return [x + (a + d) * pw(cos(c * D), .85), y, (b + d) * pw(sin(c * D), .85)]; };
  const pts = rows.flatMap(([y, d]) => cols.map((c) => spot(y, d, c))), faces = [], R = rows.length, V = (r, j) => r * n + (j % n), I = (r, j) => R * n + r * n + j;
  const a = sleeves ? rows.findIndex(([y]) => y > .83) : -9, near = open ? 2 : 3, hole = (r, j) => (r === a || r === a + 1) && (j === near || j === near + 1 || j === n - near - (open ? 2 : 1) || j === n - near - (open ? 3 : 2));
  for (let r = 0; r < R - 1; r++) for (let j = 0; j < (open ? n - 1 : n); j++) if (!hole(r, j)) faces.push([V(r, j), V(r, j + 1), V(r + 1, j + 1), V(r + 1, j)]);
  if (open) {
    for (const [y, d] of rows) for (const c of cols) pts.push(spot(y, d - thick, c + (c < 180 ? 1.5 : c > 180 ? -1.5 : 0)));
    for (let j = 0; j < n - 1; j++) { for (let r = 0; r < R - 1; r++) faces.push([I(r, j), I(r + 1, j), I(r + 1, j + 1), I(r, j + 1)]); faces.push([V(0, j + 1), V(0, j), I(0, j), I(0, j + 1)], [V(R - 1, j), V(R - 1, j + 1), I(R - 1, j + 1), I(R - 1, j)]); }
    for (let r = 0; r < R - 1; r++) faces.push([V(r, 0), V(r + 1, 0), I(r + 1, 0), I(r, 0)], [V(r + 1, n - 1), V(r, n - 1), I(r, n - 1), I(r + 1, n - 1)]);
  } else { close(pts, faces, cols.map((_, j) => V(0, j)), true); close(pts, faces, cols.map((_, j) => V(R - 1, j)), false); }
  (sleeves || []).forEach(({ path, radii }, side) => { // (the left arm is worked out as a right one and mirrored)
    const g = side ? -1 : 1, last = open ? n - 1 : n, C = [near, near + 1, near + 2].map((j) => (side ? (last - j) % n : j)), p = path.map(([x, y, z]) => [x, y, z * g]);
    let from = [[a, 0], [a, 1], [a, 2], [a + 1, 2], [a + 2, 2], [a + 2, 1], [a + 2, 0], [a + 1, 0]].map(([r, c]) => V(r, C[c])), u = [0, 1, 0];
    p.forEach((c, i) => {
      let w = unit(i ? add(p[min(i + 1, p.length - 1)], p[i - 1], -1) : add(unit(add(p[1], p[0], -1)), [0, 0, 1])); if (i === 1) w = unit(add(w, [0, 0, .7])); u = unit(add(u, w, -dot(u, w))); const v = cross(u, w), ring = [];
      for (let k = 0; k < 8; k++) { const t = (135 + 45 * k) * D, q = add(add(c, u, radii[i] * cos(t)), v, radii[i] * sin(t)); ring.push(pts.push([q[0], q[1], q[2] * g]) - 1); }
      for (let k = 0; k < 8; k++) { const f = [from[k], from[(k + 1) % 8], ring[(k + 1) % 8], ring[k]]; faces.push(side ? f.reverse() : f); }
      from = ring;
    });
    close(pts, faces, from, !!side);
  });
  return done(pts, faces);
}
// Trousers, shorts or tights: a waist that splits into two legs. `legs`: (centre, half deep, half wide) down one leg.
function trousers(waist, legs, crotch) {
  const n = 16, pts = waist.flat(), faces = [], L = (waist.length - 1) * n; // (rows from the waist down)
  for (let r = 0; r < waist.length - 1; r++) for (let j = 0; j < n; j++) faces.push([r * n + j, r * n + (j + 1) % n, (r + 1) * n + (j + 1) % n, (r + 1) * n + j]);
  close(pts, faces, Array.from({ length: n }, (_, j) => j), true);
  const mid = [-.045, 0, .045].map((x) => pts.push([x, crotch, 0]) - 1);
  for (const side of [0, 1]) {
    let from = [...Array.from({ length: 9 }, (_, k) => L + (side ? (n - k) % n : k)), ...mid];
    for (const [c, a, b] of legs) {
      const ring = Array.from({ length: 12 }, (_, k) => { const t = (30 * k - 30) * D; return pts.push([c[0] + a * cos(t), c[1], (c[2] + b * sin(t)) * (side ? -1 : 1)]) - 1; });
      for (let k = 0; k < 12; k++) { const f = [from[k], from[(k + 1) % 12], ring[(k + 1) % 12], ring[k]]; faces.push(side ? f.reverse() : f); }
      from = ring;
    }
    close(pts, faces, from, !!side);
  }
  return done(pts, faces);
}
/** What a piece's colour is called, as a colour. */
const colour = (key, kit, spec) => ({ ...kit, white: '#f6f2ea', dark: '#2f2a3d', grey: '#a39db3', denim: '#4c6296', sand: '#cdb58f', gear: '#35304a', skin: SKIN[spec.skin], hair: TINT[spec.tint] })[key];

/** The pilot as pieces: which cage, on the head or the body, its colour's name, and `paint` for those with a print on them. */
function build(spec, pose = 'COOL') {
  const { body = 'man', build: heavy = 'regular', face = 'round', hair = 'crop', outfit = 'bomber' } = spec, out = [];
  const put = (role, net, on = 'body', steps = 2, paint) => { if (on === 'head') net.pts = net.pts.map(([x, y, z]) => [x, y - DROP, z]); out.push({ role, net, on, steps, paint }); }, g = { slim: .90, regular: 1, stocky: 1.16 }[heavy], w = body === 'woman', sit = pose === 'sit';
  // The body under the clothes: half deep, half wide and shift forward, by height.
  const T = w ? [[.50, .092, .138, 0], [.56, .100, .146, 0], [.62, .092, .132, 0], [.70, .080, .106, 0], [.78, .088, .112, .005], [.845, .098, .124, .008], [.90, .092, .124, .005], [.955, .074, .100, 0], [1.0, .054, .066, -.004], [1.05, .044, .050, -.004]]
    : [[.50, .092, .126, 0], [.56, .098, .130, 0], [.62, .096, .128, 0], [.70, .098, .130, 0], [.78, .106, .142, .002], [.845, .110, .152, .003], [.90, .102, .152, .002], [.955, .082, .124, 0], [1.0, .058, .076, -.004], [1.05, .048, .055, -.004]];
  const at = (k) => T.map((r) => [r[0], r[k]]), A = at(1), B = at(2), X = at(3), belly = (y) => (heavy === 'stocky' ? 1 + .12 * Math.exp(-(((y - .68) / .11) ** 2)) : 1);
  const size = (y) => { const k = 1 + (g - 1) * min(1, max(0, (1.04 - y) / .12)), b = belly(y); return [line(A, y) * k * b, line(B, y) * k * b, line(X, y) + (b - 1) * .06]; };
  // The arms' line: from the shoulder over the elbow to the wrist, and the hand on its end.
  const r0 = (w ? .040 : .047) * g ** .7, arms = STAND[pose].map(([elbow, hand, aim], i) => {
    const s = i ? -1 : 1, S = [.002, .902, s * (size(.90)[1] + .028)], E = [elbow[0], elbow[1], elbow[2] + s * (g - 1) * .12], H = [hand[0], hand[1], hand[2] + s * (g - 1) * .10];
    return { s, S, E, H, a: unit(aim), along: unit(add(H, E, -1)), near: (p, q, k) => p.map((v, c) => lerp(v, q[c], k)) };
  });
  const sleeve = (loose, end = 1, flare = 0) => arms.map(({ s, S, E, H, near, along }) => { // `end`: 1 is the wrist, less is short of it
    const way = [[S, 1.18], [add(near(S, E, .28), [0, .008, s * .022]), 1.10], [near(S, E, .62), 1.02], [E, .98], [near(E, H, .5), .90], [add(H, along, -.030), .80]];
    const part = end < 1 ? [way[0], way[1], [near(S, E, end * 1.7), 1.06]] : way; return { path: part.map((q) => q[0]), radii: part.map((q, i) => r0 * q[1] + loose + (end < 1 ? flare * i / 2 : 0)) };
  });
  const cuff = (role, loose, from, to) => arms.forEach(({ H, along }) => put(role, tube([from, from + .002, to - .002, to].map((t) => add(H, along, t)), [.82, 1, 1, .82].map((k) => (r0 * .84 + loose) * k)), 'body', 1));
  const band = (role, k, loose) => arms.forEach(({ s, S, E, near }) => put(role, tube([k - .07, k - .06, k + .06, k + .07].map((t) => add(near(S, E, t), [0, .003, s * .009])), [.9, 1, 1, .9].map((q) => (r0 * 1.05 + loose) * q)), 'body', 1));
  const wrap = (role, rows, more = {}, paint, steps) => put(role, garment({ rows, size, ...more }), 'body', steps, paint);
  const print = (style, d) => ({ style, wide: size(.78)[1] + d + .012 });
  put('skin', tube([[-.004, .97, 0], [-.004, 1.04, 0], [0, 1.14, 0]], [.050, .046, .050]));
  let shoulders = .030; // how far the clothes stand off the chest, for the harness
  if (outfit === 'bomber') { // an open jacket over a striped tee
    wrap('white', [[.555, .012], [.60, .012], [.70, .010], [.79, .008], [.88, .006], [.955, .006], [.995, .004], [1.004, -.002]], {}, print('stripe', .01));
    wrap('a', [[.612, .020], [.640, .036], [.70, .038], [.775, .034], [.845, .024], [.90, .022], [.955, .020], [.992, .018]], { open: 24, sleeves: sleeve(.009), thick: .014 }, print('badge', .036));
    wrap('b', [[.586, .016], [.590, .024], [.622, .024], [.626, .016]], { open: 22, thick: .016 }, null, 1);
    put('b', garment({ rows: [[.978, .020], [1.004, .026], [1.028, .024], [1.036, .016]], size: () => [.054, .064, -.004], open: 34, thick: .014 })); cuff('b', .010, -.040, -.006); band('c', .60, .019);
  } else if (outfit === 'vest') { // a padded vest over a hooded top
    wrap('b', [[.560, .012], [.575, .020], [.62, .022], [.70, .020], [.78, .016], [.845, .014], [.90, .012], [.955, .010], [.992, .008], [1.002, 0]], { sleeves: sleeve(.010) }); cuff('b', .004, -.036, -.006);
    const puff = []; for (let i = 0; i < 6; i++) { const y = .622 + i * .058; puff.push([y, .026], [y + .029, i > 4 ? .034 : .046]); } wrap('a', [[.612, .020], ...puff, [.972, .020]], { open: 27, thick: .018 }, print('badge', .05));
    put('b', tube([[.070, .968, .060], [.040, 1.000, .086], [-.030, 1.016, .098], [-.092, 1.012, .062], [-.112, 1.004, 0], [-.092, 1.012, -.062], [-.030, 1.016, -.098], [.040, 1.000, -.086], [.070, .968, -.060]], [[.012, .012], [.020, .024], [.026, .032], [.034, .044], [.038, .052], [.034, .044], [.026, .032], [.020, .024], [.012, .012]], 8, [0, 1, 0]));
    for (const s of [1, -1]) put('white', tube([[.078, .965, s * .030], [size(.90)[0] + .018, .90, s * .032], [size(.85)[0] + .022, .845, s * .030]], [.005, .005, .006], 6), 'body', 1);
    shoulders = .044;
  } else if (outfit === 'street') { // a boxy tee over long sleeves
    wrap('white', [[.80, .002], [.845, .003], [.90, .003], [.955, .003], [.992, .005], [1.012, .004], [1.020, -.002]], { sleeves: sleeve(.004) }); cuff('c', .004, -.034, -.008);
    wrap('a', [[.545, .030], [.552, .036], [.62, .034], [.70, .034], [.78, .026], [.845, .018], [.90, .015], [.955, .013], [.985, .010], [.992, .002]], { sleeves: sleeve(.016, .40, .010) }, print('chest', .03));
  } else { // a light jacket in two colours, half zipped, a long shirt showing under it
    wrap('white', [[.500, .026], [.506, .032], [.56, .024], [.64, .012], [.70, .006]], {});
    wrap('a', [[.572, .020], [.580, .036], [.62, .034], [.70, .030], [.78, .025], [.845, .021], [.90, .018], [.955, .015], [.990, .012], [.998, .004]], { sleeves: sleeve(.013) }, print('block', .055)); cuff('c', .007, -.036, -.006);
    put('b', garment({ rows: [[.975, .018], [1.005, .026], [1.034, .030], [1.044, .024]], size: () => [.052, .060, -.002], open: 20, thick: .014 }));
  }
  arms.forEach(({ H, a, along }, i) => {
    // A palm, four fingers and a thumb; the thumb is on the `side`, and the fingers bend towards `n`.
    const s = i ? -1 : 1, side = a[1] > .7 ? [0, 0, -s] : unit(cross([0, 0, s], a)), n = cross(side, a).map((v) => v * s), k = w ? .92 : 1.02, fist = sit || pose === 'HOT', go = (x, y, z) => add(add(add(H, a, x * k), side, y * k), n, z * k);
    put('skin', tube([add(H, along, -.030), go(.004, 0, 0), go(.026, 0, 0), go(.048, 0, 0), go(.056, 0, .001)], [[.022, .020], [.024, .018], [.034 * k, .019 * k], [.036 * k, .017 * k], [.028 * k, .012 * k]], 8, side));
    [[-.0255, .030], [-.0085, .037], [.0085, .039], [.0255, .034]].forEach(([y, l]) => put('skin', tube(fist ? [go(.046, y, 0), go(.066, y, .006), go(.066, y, .026), go(.046, y, .030)] : [go(.044, y, 0), go(.052 + l * .45, y * 1.06, .002), go(.052 + l, y * 1.08, .008)], fist ? [.0105, .0115, .0115, .009].map((v) => v * k) : [.0105, .0108, .0075].map((v) => v * k), 6, side)));
    put('skin', tube(fist ? [go(.012, .020, .006), go(.034, .036, .018), go(.052, .026, .034)] : [go(.008, .018, .002), go(.028, .041, .006), go(.046, .050, .010)], [.0125, .0125, .0085].map((v) => v * k), 6));
  });
  if (sit) for (const s of [1, -1]) { // the harness
    const over = (y, c) => { const [p, q, x] = size(y); return [x + (p + shoulders + .012) * pw(cos(c * D), .85), y, s * (q + shoulders + .012) * pw(sin(c * D), .85)]; };
    put('gear', tube([over(.60, 30), over(.70, 34), over(.80, 32), over(.88, 33), over(.945, 42), [.012, .992, s * .092], [-.07, .965, s * .088]], Array(7).fill([.005, .016]), 8), 'body', 2);
  } else {
    const z = FEET[pose] * (w ? .94 : 1), row = (y, d) => { const [a, b, x] = size(y); return Array.from({ length: 16 }, (_, i) => [x + (a + d) * pw(cos(i * 22.5 * D), .85), y, (b + d) * pw(sin(i * 22.5 * D), .85)]); };
    const top = size(.52)[1] * .50, leg = (list) => list.map(([y, r, f = 0]) => { const k = min(1, (.50 - y) / .36); return [[.004 + .010 * sin(k * PI) + f, y, max(lerp(top, z, k), r * g ** .8 + .003)], r * g ** .8 * (w ? .97 : 1), r * g ** .8]; });
    const hips = (d) => [row(.665, d - .004), row(.64, d), row(.59, d), row(.545, d)];
    if (outfit === 'bomber') { put('dark', trousers(hips(.004), leg([[.455, .072], [.36, .068], [.26, .063], [.17, .056], [.125, .052]]), .505)); put('b', trousersCuff(leg, .100, .134, .048, .044)); }
    else if (outfit === 'vest') { put('denim', trousers(hips(.006), leg([[.455, .076], [.36, .074], [.26, .074], [.16, .074], [.092, .076], [.086, .070]]), .500)); put('white', trousersCuff(leg, .080, .106, .080, .080)); }
    else if (outfit === 'street') { put('dark', trousers(hips(.008), leg([[.455, .084], [.38, .087], [.315, .090], [.308, .084]]), .490)); put('skin', trousersLegs(leg, [[.36, .050], [.29, .052], [.22, .048], [.13, .036], [.08, .034]])); put('white', trousersLegs(leg, [[.215, .048], [.209, .053], [.180, .052], [.13, .042], [.08, .040]])); }
    else { put('dark', trousers(hips(0), leg([[.455, .068], [.36, .060], [.27, .055], [.18, .046], [.10, .040]]), .510)); }
    for (const s of [1, -1]) {
      const sole = (y, k) => Array.from({ length: 12 }, (_, i) => { const t = 2 * PI * i / 12, c = cos(t); return [.026 + (c > 0 ? .108 : .080) * k * pw(c, .82), y, s * (z + (.046 + .010 * c) * k * pw(sin(t), .82) + .006 * max(0, c))]; });
      const upper = ([y, a, b, x]) => level(y, a, b, x).map(([X, Y, Z]) => [X, Y, s * (z + Z)]);
      put('white', rings([sole(0, .98), sole(.004, 1.06), sole(.028, 1.07), sole(.034, .98)]), 'body', 1);
      put(outfit === 'street' ? 'c' : outfit === 'wind' ? 'b' : 'a', rings([sole(.026, .90), sole(.040, .985), sole(.056, .93), upper([.078, .078, .046, .014]), upper([.100, .054, .043, -.002]), upper([.112, .048, .041, -.006]), upper([.116, .040, .034, -.006])]));
      put('white', tube([[.108, .062, s * (z + .004)], [.082, .080, s * (z + .002)], [.052, .104, s * z], [.046, .122, s * z]], [[.008, .026], [.012, .027], [.012, .026], [.007, .020]], 8, [1, 1, 0]));
    }
  }
  // Head.
  put('skin', headNet(face), 'head', 2, { style: 'face' });
const nose = skull(face, 0, -14, 1); put('skin', ball([nose[0] - .003, nose[1], 0], w ? [.013, .010, .011] : [.015, .012, .014], 8), 'head', 2, { style: 'nose' });
  for (const s of [1, -1]) put('skin', ball(add(skull(face, s * 94, -8, .99), [0, 0, 0]), [.030, .040, .020]), 'head');
  for (const net of STYLES[hair](face)) put('hair', net, 'head');
  if (hair === 'tail') put('c', tube([[-.168, 1.405, 0], [-.170, 1.406, 0], [-.196, 1.418, 0], [-.198, 1.419, 0]], [.030, .042, .042, .030], 8, [0, 1, 0]), 'head', 1);
  // Headset: a band over the crown, a cup on each ear and a microphone.
  const puff = { curls: .10, long: .04, bob: .05, sweep: .06, buns: .02 }[hair] || 0, ear = (s, o) => skull(face, s * 94, -8, o), arc = [-94, -60, -30, 0, 30, 60, 94];
  put('gear', tube(arc.map((a) => { const e = 90 - abs(a), p = skull(face, sign(a || 1) * 92, e, 1.17 + puff); return [p[0] - .004, p[1], p[2]]; }), arc.map(() => [.024, .010]), 6), 'head');
  for (const s of [1, -1]) { const p = ear(s, 1.02 + puff), q = ear(s, 1.24 + puff); put('gear', tube([p, add(p, [0, 0, s * .004]), add(q, [0, 0, -s * .004]), q], [.050, .062, .062, .050], 10), 'head', 1); put('c', tube([q, add(q, [0, 0, s * .002]), add(q, [0, 0, s * .010]), add(q, [0, 0, s * .012])], [.030, .038, .038, .030], 10), 'head', 1); }
  const m = ear(-1, 1.12); put('gear', tube([add(m, [.03, -.03, 0]), add(m, [.085, -.085, .012]), [HX * .80, CY - .150, -.140]], [.007, .007, .007], 6), 'head', 1); put('gear', ball([HX * .84, CY - .151, -.132], [.012, .012, .018], 6), 'head', 1);
  return out;
}
root.Pilot = { build, colour, OUTFIT, subdivide, skull, BODIES, BUILDS, FACE, HAIR, SKIN, TINT, EYE, CY: CY - DROP, HX, HY, NECK: [0, 1.075, 0], EYES: CY - DROP - .020, UNIT: .196, MOUTH: .50 };
})(typeof window === 'undefined' ? globalThis : window);
