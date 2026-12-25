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
function rings(list, tip, tail) { // rings of as many corners each, closed by a point or a flat face at each end; made to face outward
  const n = list[0].length, pts = list.flat(), faces = [], last = (list.length - 1) * n;
  for (let k = 0; k < list.length - 1; k++) for (let i = 0; i < n; i++) { const j = (i + 1) % n; faces.push([k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i]); }
  // An end is closed by a small grid of squares rather than a fan: many edges meeting in one corner never come out smooth.
  const close = (from, turn, top) => {
    const r = Array.from({ length: n }, (_, i) => from + i), at = (f) => faces.push(turn ? f.reverse() : f);
    if (n % 4) { if (top) { pts.push(top); const t = pts.length - 1; r.forEach((i, k) => at([i, r[(k + 1) % n], t])); } else at(r); return; }
    const m = n / 4, mid = r.reduce((c, i) => add(c, pts[i], 1 / n), [0, 0, 0]), up = top ? add(top, mid, -1) : [0, 0, 0], grid = [];
    for (let j = 0; j <= m; j++) for (let i = 0; i <= m; i++) {
      const edge = j === 0 ? i : i === m ? m + j : j === m ? 3 * m - i : i === 0 ? 4 * m - j : -1;
      if (edge >= 0) { grid.push(r[edge % n]); continue; }
      const u = i / m, v = j / m, P = (k) => pts[r[k % n]], U = 2 * u - 1, W = 2 * v - 1; let p = [0, 0, 0];
      for (const [q, w] of [[P(i), 1 - v], [P(3 * m - i), v], [P(4 * m - j), 1 - u], [P(m + j), u], [P(0), -(1 - u) * (1 - v)], [P(m), -u * (1 - v)], [P(2 * m), -u * v], [P(3 * m), -(1 - u) * v]]) p = add(p, q, w);
      grid.push(pts.push(add(p, up, sqrt((1 - U * U) * (1 - W * W)))) - 1);
    }
    for (let j = 0; j < m; j++) for (let i = 0; i < m; i++) { const o = j * (m + 1) + i; at([grid[o], grid[o + 1], grid[o + m + 2], grid[o + m + 1]]); }
  };
  close(0, true, tail); close(last, false, tip);
  let vol = 0; for (const f of faces) for (let i = 1; i < f.length - 1; i++) vol += dot(pts[f[0]], cross(pts[f[i]], pts[f[i + 1]]));
  return { pts, faces: vol < 0 ? faces.map((f) => f.reverse()) : faces };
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
const SKIN = ['#fbe0c8', '#f2c49c', '#dda274', '#b97a4e', '#8a5434', '#5d3826'];
const TINT = ['#2a2230', '#5a3524', '#a5562c', '#e3b04b', '#c9c4d6', '#b8405a', '#4f7fd0'];
const EYE = [['#3a2230', '#a8653a'], ['#2c6f8c', '#69cfc0'], ['#2f4f9e', '#7fb4f2'], ['#2f7044', '#9bd46a'], ['#5a3a8e', '#b58ae6'], ['#8e5a14', '#f0bc4a']];
const CY = 1.275, HX = .186, HY = .205; // the head: its middle's height, and how far it reaches forward and up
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
const STAND = {
  sit: [[[.02, .74, .27], [.215, .74, .165], [.5, .5, -.3]], [[.02, .74, -.27], [.215, .74, -.165], [.5, .5, .3]]],
  COOL: [[[-.03, .76, .24], [.03, .585, .25], [.1, -1, 0]], [[-.07, .75, -.31], [.06, .665, -.185], [.6, -.2, .6]]],
  GRITTY: [[[-.03, .75, .27], [.07, .61, .29], [.5, -1, -.1]], [[-.03, .75, -.27], [.07, .61, -.29], [.5, -1, .1]]],
  SHOWY: [[[.03, .92, .35], [.07, 1.13, .345], [.1, 1, .05]], [[-.07, .75, -.31], [.06, .665, -.185], [.6, -.2, .6]]],
  HOT: [[[-.10, .76, .27], [.10, .72, .275], [1, .15, -.1]], [[-.10, .76, -.27], [.10, .72, -.275], [1, .15, .1]]],
};
// How wide the feet stand, by the same names.
const FEET = { COOL: .075, GRITTY: .115, SHOWY: .085, HOT: .120 };

/** The pilot as pieces: which cage, on the head or the body, and which colour it takes. */
function build(spec, pose = 'COOL') {
  const { body = 'man', build: size = 'regular', face = 'round', hair = 'crop' } = spec, out = [];
  const put = (role, net, on = 'body', steps = 2) => out.push({ role, net, on, steps }), g = { slim: .90, regular: 1, stocky: 1.17 }[size], w = body === 'woman', sit = pose === 'sit';
  // Torso: a short flight jacket over trousers. (height, half deep, half wide, forward)
  const T = w ? [[.605, .098, .142, 0], [.66, .090, .124, 0], [.725, .084, .108, 0], [.80, .098, .122, .006], [.875, .102, .134, .008], [.945, .084, .130, 0], [.995, .062, .090, -.004], [1.035, .046, .054, -.004]]
    : [[.605, .098, .130, 0], [.66, .100, .132, 0], [.725, .102, .138, 0], [.80, .110, .154, .002], [.875, .112, .170, .002], [.945, .094, .166, 0], [.995, .068, .112, -.004], [1.035, .050, .060, -.004]];
  const belly = size === 'stocky' ? [1.10, 1.12, 1.10, 1.04, 1, 1, 1, 1] : [1, 1, 1, 1, 1, 1, 1, 1];
  put('suit', rings(T.map(([y, a, b, x], i) => level(y, a * g * belly[i], b * g * belly[i], x + (belly[i] - 1) * .06))));
  const hip = w ? [.098, .146] : [.096, .126];
  put('belt', rings([[.578, 1.04], [.584, 1.10], [.612, 1.10], [.618, 1.04]].map(([y, k]) => level(y, T[0][1] * g * belly[0] * k, T[0][2] * g * belly[0] * k, (belly[0] - 1) * .06))), 'body', 1);
  put('pants', rings([[.49, .62], [.525, .92], [.575, 1.02], [.62, .94]].map(([y, k]) => level(y, hip[0] * g * k, hip[1] * g * k))));
  put('collar', rings([[.985, .080, .086], [1.000, .092, .098], [1.040, .090, .094], [1.062, .080, .084], [1.040, .066, .070]].map(([y, a, b]) => level(y, a, b, .002))));
  put('skin', tube([[-.004, 1.00, 0], [-.004, 1.06, 0], [0, 1.13, 0]], [.052, .050, .054]));
  // Arms and hands.
  const sho = [0, .930, (w ? .118 : .152) * g], r = (w ? .047 : .055) * sqrt(g) * g ** .4;
  STAND[pose].forEach(([elbow, hand, aim], i) => {
    const s = i ? -1 : 1, S = [sho[0], sho[1], s * sho[2]], E = [elbow[0], elbow[1], elbow[2] + s * (g - 1) * .12], H = [hand[0], hand[1], hand[2] + s * (g - 1) * .10], a = unit(aim), along = unit(add(H, E, -1));
    const near = (p, q, k) => p.map((v, c) => lerp(v, q[c], k));
    put('sleeve', tube([add(S, [0, .010, -s * .035]), S, near(S, E, .5), E, near(E, H, .55), add(H, along, -.022)], [r * .8, r * 1.16, r * 1.02, r * .96, r * .92, r * .86]));
    put('cuff', tube([add(H, along, -.036), add(H, along, -.034), add(H, along, -.004), add(H, along, -.002)], [r * .80, r * 1.02, r * 1.02, r * .80]), 'body', 1);
    const side = unit(cross(a, [0, 0, s])), k = w ? .92 : 1, palm = [add(H, along, -.014), add(H, a, .024 * k), add(H, a, .056 * k), add(H, a, .084 * k), add(H, a, .096 * k)];
    put('glove', tube(palm, [[.026, .024], [.040 * k, .032 * k], [.044 * k, .034 * k], [.036 * k, .029 * k], [.018, .015]], 8, side));
    put('glove', tube([add(add(H, a, .020), side, .022), add(add(H, a, .044), side, .044), add(add(H, a, .066), side, .050)], [.014, .017, .010], 6), 'body', 2);
  });
  if (!sit) for (const s of [1, -1]) {
    const z = s * FEET[pose] * (w ? .94 : 1), top = [0, .555, s * hip[1] * .48 * g], q = (w ? .072 : .070) * g;
    put('pants', tube([add(top, [0, .03, 0]), top, [.012, .40, lerp(top[2], z, .4)], [.014, .30, lerp(top[2], z, .65)], [.002, .17, z], [0, .105, z]], [q * .8, q * 1.02, q * .94, q * .82, q * .76, q * .74]));
    const sole = (y, k) => Array.from({ length: 12 }, (_, i) => { const t = 2 * PI * i / 12, c = cos(t); return [.030 + (c > 0 ? .112 : .088) * k * pw(c, .8), y, z + (.050 + .009 * c) * k * pw(sin(t), .8) + s * .006 * max(0, c)]; });
    put('boot', rings([sole(.020, .92), sole(.045, 1.0), sole(.072, .94), ...[[.100, .070, .052, .008], [.128, .058, .053, .002], [.150, .062, .059, 0], [.160, .056, .054, 0]].map(([y, a, b, x]) => level(y, a, b, x).map(([X, Y, Z]) => [X, Y, Z + z]))]));
    put('sole', rings([sole(0, 1.0), sole(.004, 1.07), sole(.026, 1.07), sole(.032, 1.0)]), 'body', 1);
  }
  // Head.
  put('face', headNet(face), 'head');
  const nose = skull(face, 0, -11, 1); put('skin', ball([nose[0] - .002, nose[1], 0], w ? [.017, .013, .015] : [.021, .016, .019], 8), 'head');
  for (const s of [1, -1]) put('skin', ball(add(skull(face, s * 94, -8, .99), [0, 0, 0]), [.030, .040, .020]), 'head');
  for (const net of STYLES[hair](face)) put('hair', net, 'head');
  if (hair === 'tail') put('trim', tube([[-.168, 1.405, 0], [-.170, 1.406, 0], [-.196, 1.418, 0], [-.198, 1.419, 0]], [.030, .042, .042, .030], 8, [0, 1, 0]), 'head', 1);
  // Headset: a band over the crown, a cup on each ear and a microphone.
  const puff = { curls: .10, long: .04, bob: .05, sweep: .06, buns: .02 }[hair] || 0, ear = (s, o) => skull(face, s * 94, -8, o), arc = [-94, -60, -30, 0, 30, 60, 94];
  put('gear', tube(arc.map((a) => { const e = 90 - abs(a), p = skull(face, sign(a || 1) * 92, e, 1.17 + puff); return [p[0] - .004, p[1], p[2]]; }), arc.map(() => [.024, .010]), 6), 'head');
  for (const s of [1, -1]) { const p = ear(s, 1.02 + puff), q = ear(s, 1.24 + puff); put('gear', tube([p, add(p, [0, 0, s * .004]), add(q, [0, 0, -s * .004]), q], [.050, .062, .062, .050], 10), 'head', 1); put('trim', tube([q, add(q, [0, 0, s * .002]), add(q, [0, 0, s * .010]), add(q, [0, 0, s * .012])], [.030, .038, .038, .030], 10), 'head', 1); }
  const m = ear(-1, 1.12); put('gear', tube([add(m, [.03, -.03, 0]), add(m, [.085, -.085, .012]), [HX * .80, CY - .165, -.150]], [.007, .007, .007], 6), 'head', 1); put('gear', ball([HX * .84, CY - .166, -.142], [.012, .012, .018], 6), 'head', 1);
  return out;
}
root.Pilot = { build, subdivide, skull, BODIES, BUILDS, FACE, HAIR, SKIN, TINT, EYE, CY, HX, HY, NECK: [0, 1.10, 0], EYES: CY - .006, UNIT: .196, MOUTH: .55 };
})(typeof window === 'undefined' ? globalThis : window);
