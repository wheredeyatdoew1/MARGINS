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
const hoop = (loop, r, n = 6) => { // a closed ring of wire
  const m = loop.length, pts = [], faces = [];
  loop.forEach((p, i) => { const w = unit(add(loop[(i + 1) % m], loop[(i + m - 1) % m], -1)), u = unit(add([1, 0, 0], w, -w[0])), v = cross(w, u); for (let k = 0; k < n; k++) { const t = 2 * PI * k / n; pts.push(add(add(p, u, r * cos(t)), v, r * sin(t))); } });
  for (let i = 0; i < m; i++) for (let k = 0; k < n; k++) { const j = (i + 1) % m, q = (k + 1) % n; faces.push([i * n + k, i * n + q, j * n + q, j * n + k]); }
  return done(pts, faces);
};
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

// A cut stone: flat faces that stay flat, each with a thin border so that only its edges catch a rounded light.
function stone(points, faces) {
  const pts = [...points], mid = points.reduce((a, p) => add(a, p, 1 / points.length), [0, 0, 0]), out = [];
  for (let f of faces) {
    const c = f.reduce((a, i) => add(a, points[i], 1 / f.length), [0, 0, 0]), n = cross(add(points[f[1]], points[f[0]], -1), add(points[f[2]], points[f[0]], -1)), d = add(c, mid, -1);
    if (n[0] * d[0] + n[1] * d[1] + n[2] * d[2] < 0) f = [...f].reverse();
    const k = pts.length, m = f.length; f.forEach((i) => pts.push(points[i].map((v, a) => lerp(v, c[a], .10)))); out.push(f.map((_, i) => k + i)); f.forEach((i, j) => out.push([i, f[(j + 1) % m], k + (j + 1) % m, k + j]));
  }
  return { pts, faces: out };
}

// ---- Choices ----
const BODIES = { man: 'Man', woman: 'Woman' }, BUILDS = { slim: 'Slim', regular: 'Regular', stocky: 'Stocky' };
const FACE = { round: 'Round', square: 'Square', heart: 'Heart' };
const HAIR = { crop: 'Crop', sweep: 'Sweep', spikes: 'Spikes', curls: 'Curls', bob: 'Bob', long: 'Long', tail: 'Ponytail', buns: 'Buns' };
const LASH = { none: 'None', flick: 'Flick', wing: 'Wing', full: 'Full', doll: 'Doll' }, NOSE = { button: 'Button', round: 'Round', wide: 'Wide', long: 'Long', pointy: 'Pointy', diamond: 'Diamond', quarter: 'Quarter diamond', none: 'None' };
const STACHE = { none: 'None', classic: 'Classic', walrus: 'Walrus', handlebar: 'Handlebar', pencil: 'Pencil', horseshoe: 'Horseshoe' }, GLOVES = { on: 'On', off: 'Off' };
const EYEWEAR = { none: 'None', round: 'Round', square: 'Square' };
const SKIN = ['#fbe0c8', '#f2c49c', '#dda274', '#b97a4e', '#8a5434', '#5d3826'];
const TINT = ['#2a2230', '#5a3524', '#a5562c', '#e3b04b', '#c9c4d6', '#b8405a', '#4f7fd0'];
const EYE = ['#8a5230', '#3aa69b', '#4c86d8', '#5cad4c', '#8b63cb', '#d9962e'];
const DROP = .058; // (the head is worked out this much higher than it sits)
const CY = 1.275, HX = .186, HY = .205; // the head: its middle's height, and how far it reaches forward and up
const line = (pts, x) => { let i = 0; while (i < pts.length - 2 && x > pts[i + 1][0]) i++; const [a, b] = [pts[i], pts[i + 1]]; return a[1] + (b[1] - a[1]) * min(1, max(0, (x - a[0]) / (b[0] - a[0]))); };
const SHAPE = { round: { w: .208, jaw: .90, chin: 0 }, square: { w: .200, jaw: 1.02, chin: -.006 }, heart: { w: .206, jaw: .74, chin: -.008 } };

// A point of the head: around from the front (90 is its right side), up from its middle, and how far out (1 is the skin).
function skull(shape, az, el, out = 1) {
  const s = SHAPE[shape], c = cos(el * D), low = max(0, -sin(el * D)), k = lerp(1, s.jaw, low ** 1.2), e = .90;
  const back = cos(az * D) < 0 ? 1.06 : 1;
  return [HX * back * k * out * c ** .82 * pw(cos(az * D), e) + low * .012, CY + (HY + (el < 0 ? -s.chin : 0)) * out * sin(el * D), s.w * k * out * c ** .82 * pw(sin(az * D), e)];
}
const HEADN = 16;
const headNet = (shape) => rings([-58, -34, -12, 10, 32, 56].map((el) => Array.from({ length: HEADN }, (_, i) => skull(shape, i * 360 / HEADN, el, 1.03))), skull(shape, 0, 90, 1.02), skull(shape, 0, -90, 1.0));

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
const STAND = {
  sit: [[[.02, .715, .240], [.215, .725, .165], [.5, .5, -.3]], [[.02, .715, -.240], [.215, .725, -.165], [.5, .5, .3]]],
  COOL: [[[-.015, .735, .232], [.035, .570, .236], [.1, -1, 0]], [[-.060, .735, -.275], [.065, .655, -.185], [.6, -.2, .6]]],
  GRITTY: [[[-.015, .735, .246], [.060, .580, .256], [.5, -1, -.1]], [[-.015, .735, -.246], [.060, .580, -.256], [.5, -1, .1]]],
  SHOWY: [[[.020, .778, .300], [.100, .955, .385], [.1, 1, .05]], [[-.060, .735, -.275], [.065, .655, -.185], [.6, -.2, .6]]],
  HOT: [[[-.080, .735, .246], [.090, .680, .250], [1, .15, -.1]], [[-.080, .735, -.246], [.090, .680, -.250], [1, .15, .1]]],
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
const colour = (key, kit, spec) => ({ ...kit, white: '#f6f2ea', dark: '#2f2a3d', black: '#17131f', gear: '#35304a', skin: SKIN[spec.skin], hair: TINT[spec.tint] })[key];

/** The pilot as pieces: which cage, on the head or the body, its colour's name, and `paint` for those with a print on them. */
function build(spec, pose = 'COOL') {
  const { body = 'man', build: heavy = 'regular', face = 'round', hair = 'crop', wear = 'none', nose = 'button', stache = 'none', gloves = 'on' } = spec, out = [];
  const put = (role, net, on = 'body', steps = 2, paint) => { if (on === 'head') net.pts = net.pts.map(([x, y, z]) => [x, y - DROP, z]); out.push({ role, net, on, steps, paint }); }, g = { slim: .90, regular: 1, stocky: 1.16 }[heavy], w = body === 'woman', sit = pose === 'sit';
  // The body under the clothes: half deep, half wide and shift forward, by height.
  const T = w ? [[.50, .092, .138, 0], [.56, .100, .146, 0], [.62, .092, .132, 0], [.70, .080, .106, 0], [.78, .087, .108, .005], [.845, .096, .115, .008], [.90, .090, .117, .005], [.955, .071, .087, 0], [1.0, .052, .060, -.004], [1.05, .044, .050, -.004]]
    : [[.50, .092, .126, 0], [.56, .098, .130, 0], [.62, .096, .128, 0], [.70, .098, .130, 0], [.78, .104, .134, .002], [.845, .107, .140, .003], [.90, .100, .143, .002], [.955, .078, .106, 0], [1.0, .056, .066, -.004], [1.05, .048, .055, -.004]];
  const at = (k) => T.map((r) => [r[0], r[k]]), A = at(1), B = at(2), X = at(3), belly = (y) => 1 + ({ stocky: .12, slim: -.13 }[heavy] || 0) * Math.exp(-(((y - .69) / .10) ** 2));
  const size = (y) => { const k = 1 + (g - 1) * min(1, max(0, (1.04 - y) / .12)), b = belly(y); return [line(A, y) * k * b, line(B, y) * k * b, line(X, y) + max(0, b - 1) * .06]; };
  // The arms' line: from the shoulder over the elbow to the wrist, and the hand on its end.
  const r0 = (w ? .040 : .047) * g ** .7, arms = STAND[pose].map(([elbow, hand, aim], i) => {
    const s = i ? -1 : 1, S = [.002, .888, s * (size(.90)[1] + .032)], E = [elbow[0], elbow[1], elbow[2] + s * (.010 + (g - 1) * .20)], H = [hand[0], hand[1], hand[2] + s * (sit ? 0 : .008 + (g - 1) * .18)];
    return { s, S, E, H, a: unit(aim), along: unit(add(H, E, -1)), near: (p, q, k) => p.map((v, c) => lerp(v, q[c], k)) };
  });
  const sleeve = (loose, end = 1, flare = 0) => arms.map(({ s, S, E, H, near, along }) => { // `end`: 1 is the wrist, less is short of it
    const way = [[S, 1.10], [add(near(S, E, .28), [0, .004, s * .015]), 1.06], [near(S, E, .62), 1.02], [E, .98], [near(E, H, .5), .90], [add(H, along, -.030), .80]];
    const part = end < 1 ? [way[0], way[1], [near(S, E, end * 1.7), 1.06]] : way; return { path: part.map((q) => q[0]), radii: part.map((q, i) => r0 * q[1] + loose + (end < 1 ? flare * i / 2 : 0)) };
  });
  const wrap = (role, rows, more = {}, paint, steps) => put(role, garment({ rows, size, ...more }), 'body', steps, paint);
  put('skin', tube([[-.004, .95, 0], [-.004, 1.01, 0], [0, 1.10, 0]], [.050, .046, .050]));
  // A light space suit in layers: a dark soft suit that shows at the elbows and knees, over it a one-piece shell in the
  // club's colour with white sides, and on the outside long gloves, boots and a slim pack.
  const shoulders = .030; // how far the shell stands off the chest, for the harness
  wrap('dark', [[.700, -.010], [.78, .002], [.845, .003], [.90, .003], [.955, .004], [.988, .004], [.998, -.002]], { sleeves: sleeve(.002) });
  const shell = { style: 'suit', wide: size(.78)[1] + .024 };
  wrap('a', [[.585, -.012], [.605, .004], [.635, .013], [.70, .020], [.78, .021], [.845, .019], [.90, .017], [.955, .014], [.982, .012], [.990, .004]], { sleeves: sleeve(.008, .40, .004) }, shell);
  put('c', garment({ rows: [[.964, .020], [.972, .030], [.992, .030], [1.000, .020]], size: () => [.054, .064, -.004], open: 16, thick: .016 })); // the neck ring, split at the throat
  put('b', garment({ rows: [[.700, -.010], [.712, .004], [.80, .006], [.885, .004], [.900, -.010]], size: (y) => { const [a, b, x] = size(y); return [.026, b * .56, x - a - .034]; } })); // a slim pack on the back
  if (gloves === 'on') arms.forEach(({ E, H, near, along }) => {
    put('b', tube([near(E, H, .30), near(E, H, .33), near(E, H, .66), add(H, along, -.008), add(H, along, -.004)], [.86, 1.16, 1.04, .94, .74].map((q) => r0 * q)));
    put('c', tube([.27, .285, .37, .385].map((t) => near(E, H, t)), [1.0, 1.24, 1.24, 1.0].map((q) => r0 * q)), 'body', 1);
  });
  else arms.forEach(({ E, H, near, along }) => put('dark', tube([near(E, H, .30), near(E, H, .34), near(E, H, .70), add(H, along, -.004), add(H, along, .002)], [.84, 1.04, 1.0, .96, .80].map((q) => r0 * q)))); // the cuffs of the under-suit
  arms.forEach(({ s, H, a, along }) => { // hands are balls, with a smaller one sunk in where the thumb would be, so that only its top shows
    const R = r0 * 1.27, c = add(H, along, .022), up = a[1] > .7 ? [.35, .25, -s] : unit(cross([0, 0, s], a)), role = gloves === 'on' ? 'white' : 'skin', q = unit(add(add(up, along, .55), [0, 0, -s], .25));
    put(role, ball(c, [R, R, R])); put(role, ball(add(c, q, R * .92), [1, 1, 1].map(() => R * .34), 8));
  });
  if (sit) for (const s of [1, -1]) { // the harness
    const over = (y, c) => { const [p, q, x] = size(y); return [x + (p + shoulders + .012) * pw(cos(c * D), .85), y, s * (q + shoulders + .012) * pw(sin(c * D), .85)]; };
    put('gear', tube([over(.60, 30), over(.70, 34), over(.80, 32), over(.88, 33), over(.945, 42), [.012, .992, s * .092], [-.07, .965, s * .088]], Array(7).fill([.005, .016]), 8), 'body', 2);
  } else {
    const z = FEET[pose] * (w ? .94 : 1), row = (y, d) => { const [a, b, x] = size(y); return Array.from({ length: 16 }, (_, i) => [x + (a + d) * pw(cos(i * 22.5 * D), .85), y, (b + d) * pw(sin(i * 22.5 * D), .85)]); };
    const top = size(.52)[1] * .50, leg = (list) => list.map(([y, r, f = 0]) => { const k = min(1, (.50 - y) / .36); return [[.004 + .010 * sin(k * PI) + f, y, max(lerp(top, z, k), r * g ** .8 + .003)], r * g ** .8 * (w ? .97 : 1), r * g ** .8]; });
    const hips = (d) => [row(.665, d - .004), row(.64, d), row(.59, d), row(.545, d)];
    put('dark', trousersLegs(leg, [[.40, .050], [.36, .058], [.26, .052], [.17, .046], [.10, .042]]));
    put('a', trousers(hips(.010), leg([[.455, .076], [.38, .072], [.315, .070], [.308, .062]]), .500), 'body', 2, shell);
    put('white', trousersLegs(leg, [[.292, .064], [.296, .073], [.318, .075], [.322, .066]]));
    put('b', trousersLegs(leg, [[.060, .044], [.12, .047], [.19, .057], [.232, .064], [.238, .056]])); put('c', trousersLegs(leg, [[.216, .060], [.219, .069], [.240, .071], [.243, .062]])); // boots
    for (const s of [1, -1]) {
      const sole = (y, k) => Array.from({ length: 12 }, (_, i) => { const t = 2 * PI * i / 12, c = cos(t); return [.026 + (c > 0 ? .108 : .080) * k * pw(c, .82), y, s * (z + (.046 + .010 * c) * k * pw(sin(t), .82) + .006 * max(0, c))]; });
      const upper = ([y, a, b, x]) => level(y, a, b, x).map(([X, Y, Z]) => [X, Y, s * (z + Z)]);
      put('white', rings([sole(0, .98), sole(.004, 1.06), sole(.028, 1.07), sole(.034, .98)]), 'body', 1);
      put('b', rings([sole(.026, .90), sole(.040, .985), sole(.056, .93), upper([.078, .078, .046, .014]), upper([.100, .054, .043, -.002]), upper([.112, .048, .041, -.006]), upper([.116, .040, .034, -.006])]));
    }
  }
  // Head.
  put('skin', headNet(face), 'head', 2, { style: 'face' });
  const on = (y, z, o = 0) => { const t = (y - CY) / HY, x = HX * max(0, (1 - t * t) ** .911 - (abs(z) / SHAPE[face].w) ** 2.222) ** .45; return [x + o, y, z]; }, Y = CY - .020; // the face's front at a height and a width; the eyes' height
  const N = Y - .050, big = w ? .75 : .83, snout = (list) => put('skin', tube(list.map(([y, o]) => on(N + y, 0, o)), list.map(([, , a, b]) => [a * big * 1.2, b * big * 1.25]), 8), 'head', 2, { style: 'nose' });
  if (nose === 'button') put('skin', ball(on(N, 0, .010), [.031 * big, .027 * big, .032 * big]), 'head', 2, { style: 'nose' });
  else if (nose === 'round') put('skin', ball(on(N, 0, .018), [.044 * big, .040 * big, .044 * big]), 'head', 2, { style: 'nose' });
  else if (nose === 'wide') { put('skin', ball(on(N, 0, .014), [.038 * big, .030 * big, .035 * big]), 'head', 2, { style: 'nose' }); for (const s of [1, -1]) put('skin', ball(on(N - .004, s * .034 * big, .008), [.024 * big, .021 * big, .023 * big]), 'head', 2, { style: 'nose' }); }
  else if (nose === 'long') snout([[.066, -.004, .008, .009], [.050, .004, .014, .013], [.016, .016, .020, .018], [-.012, .024, .026, .025], [-.030, .008, .016, .018]]);
  else if (nose === 'diamond' || nose === 'quarter') { // cut like a stone: four facets round a tip, or only the upper two over a flat underside
    const at = (y, z, o) => on(N + y * big, z * big, o * big), back = add(on(N, 0, 0), [-.040, 0, 0]);
    put('skin', nose === 'diamond' ? stone([at(.052, 0, -.004), at(0, .040, -.004), at(-.052, 0, -.004), at(0, -.040, -.004), at(0, 0, .050), back], [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], [0, 1, 5], [1, 2, 5], [2, 3, 5], [3, 0, 5]])
      : stone([at(.052, 0, -.004), at(-.026, .040, -.004), at(-.026, 0, .054), at(-.026, -.040, -.004), add(at(-.026, 0, 0), [-.040, 0, 0])], [[0, 1, 2], [0, 2, 3], [1, 2, 3, 4], [0, 1, 4], [0, 3, 4]]), 'head', 0, { style: 'nose' });
  } else if (nose === 'pointy') put('skin', tube([on(N, 0, -.012), on(N, 0, .006), on(N + .003, 0, .030), on(N + .006, 0, .050), on(N + .007, 0, .058)], [[.038, .036], [.035, .033], [.021, .020], [.008, .008], [.004, .004]].map((q) => q.map((v) => v * big)), 8, [0, 1, 0]), 'head', 2, { style: 'nose' });
  // What grows under the nose: a line from its middle outwards (down, out, off the skin, half its height, half its depth), on both sides.
  const HAIRS = {
    classic: [[0, -.004, .006, .014, .012], [.001, .018, .009, .017, .014], [.008, .042, .008, .014, .012], [.018, .062, .004, .005, .005]],
    walrus: [[.006, -.006, .008, .022, .016], [.008, .020, .012, .026, .019], [.016, .046, .010, .025, .017], [.032, .066, .006, .016, .012], [.046, .072, .002, .005, .005]],
    handlebar: [[0, -.004, -.006, .011, .018], [.004, .022, .008, .014, .013], [.012, .050, .010, .011, .011], [.008, .078, .008, .008, .008], [-.010, .092, .008, .006, .006], [-.024, .086, .010, .003, .003]],
    pencil: [[-.002, -.004, .002, .008, .010], [-.001, .022, .005, .009, .009], [.003, .046, .005, .007, .008], [.006, .066, .003, .003, .004]],
    horseshoe: [[0, -.004, .006, .012, .011], [.001, .024, .009, .014, .013], [.012, .048, .008, .014, .013], [.042, .058, .006, .012, .012], [.074, .054, .004, .011, .011], [.086, .052, .002, .005, .005]],
  };
  for (const s of HAIRS[stache] ? [1, -1] : []) put('hair', tube(HAIRS[stache].map(([y, z, o]) => on(N - .036 * ({ round: 1.12, button: .88, wide: .92, long: .96, diamond: 1.25, quarter: .75, none: .60 }[nose] || .84) - y, s * z, o)), HAIRS[stache].map((q) => [q[3], q[4]]), 8, [0, 1, 0]), 'head');
  for (const s of [1, -1]) put('skin', ball(add(skull(face, s * 94, -8, .99), [0, 0, 0]), [.030, .040, .020]), 'head');
  for (const net of STYLES[hair](face)) put('hair', net, 'head');
  if (hair === 'tail') put('c', tube([[-.168, 1.405, 0], [-.170, 1.406, 0], [-.196, 1.418, 0], [-.198, 1.419, 0]], [.030, .042, .042, .030], 8, [0, 1, 0]), 'head', 1);
  if (wear !== 'none') { // thin black frames, bent a little round the face
    const at = (y, z) => [.013 + max(HX * sqrt(max(0, 1 - (z / .208) ** 2 - ((y - CY) / HY) ** 2)), .55 * HX * sqrt(max(0, 1 - (z / .208) ** 2)) + .078), y, z];
    for (const s of [1, -1]) {
      const rim = Array.from({ length: 20 }, (_, i) => { const t = 2 * PI * i / 20, e = wear === 'round' ? 1 : .42; return at(Y + (wear === 'round' ? .077 : .066) * pw(sin(t), e), s * (.092 + (wear === 'round' ? .077 : .077) * pw(cos(t), e))); });
      put('black', hoop(rim, .0030), 'head', 1);
      const side = at(Y + .012, s * .168), ear = skull(face, s * 88, 2, 1.05); put('black', tube([side, [side[0] - .03, side[1], s * .190], ear], [.0030, .0030, .0030], 6), 'head', 1);
    }
    put('black', tube([-.016, -.006, .006, .016].map((z) => at(Y + .012 - z * z * 6, z)), Array(4).fill(.0030), 6), 'head', 1);
  }
  // Headset: a band over the crown, a cup on each ear and a microphone.
  const puff = { curls: .10, long: .04, bob: .05, sweep: .06, buns: .02 }[hair] || 0, ear = (s, o) => skull(face, s * 94, -8, o), arc = [-94, -60, -30, 0, 30, 60, 94];
  put('gear', tube(arc.map((a) => { const e = 90 - abs(a), p = skull(face, sign(a || 1) * 92, e, 1.17 + puff); return [p[0] - .004, p[1], p[2]]; }), arc.map(() => [.024, .010]), 6), 'head');
  for (const s of [1, -1]) { const p = ear(s, 1.02 + puff), q = ear(s, 1.24 + puff); put('gear', tube([p, add(p, [0, 0, s * .004]), add(q, [0, 0, -s * .004]), q], [.050, .062, .062, .050], 10), 'head', 1); put('c', tube([q, add(q, [0, 0, s * .002]), add(q, [0, 0, s * .010]), add(q, [0, 0, s * .012])], [.030, .038, .038, .030], 10), 'head', 1); }
  const m = ear(-1, 1.12); put('gear', tube([add(m, [.03, -.03, 0]), add(m, [.085, -.085, .012]), [HX * .80, CY - .150, -.140]], [.007, .007, .007], 6), 'head', 1); put('gear', ball([HX * .84, CY - .151, -.132], [.012, .012, .018], 6), 'head', 1);
  return out;
}
// How far below the eyes the mouth sits (in face.js's units): a moustache pushes it down.
const down = ({ stache }) => ({ classic: .66, walrus: .72, handlebar: .65, pencil: .62, horseshoe: .64 }[stache] || .57);
root.Pilot = { build, down, colour, LASH, NOSE, STACHE, GLOVES, EYEWEAR, subdivide, skull, BODIES, BUILDS, FACE, HAIR, SKIN, TINT, EYE, CY: CY - DROP, HX, HY, NECK: [0, 1.045, 0], EYES: CY - DROP - .020, UNIT: .196 };
})(typeof window === 'undefined' ? globalThis : window);
