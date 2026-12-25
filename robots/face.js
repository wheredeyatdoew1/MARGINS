// A pilot's face, drawn flat: eyes with their brows, from numbers that can be anything between two
// expressions. The page draws it live; tools/pilot_sheet.js draws the same faces into the game's sheets.
// Units: 1 is half the face's width; (0, 0) is between the eyes; y is up.
(function (root) {
const REST = {
  top: 1, bot: 0, tilt: 0, arc: 0, squeeze: 0, spiral: 0, wink: 0, pupil: 1, x: 0, y: 0, // eyes: lids, their slant, shut as a smile (1) or asleep (0)
  brow: 0, slant: 0, bend: .25, lift: 0, // brows: height, inner end down (+) or up (-), how curved, one higher than the other
  blush: 0, sweat: 0, tear: 0,
  nod: 0, turn: 0, roll: 0, shake: 0, // the head, in degrees, and how much it trembles
};
// The library: sixteen faces, by the names a player's set uses.
const FACES = {
  calm: { top: .86, bot: .02 },
  bored: { top: .46, y: -.10, brow: -.04, bend: .05, roll: 5, nod: 3 },
  smirk: { top: .72, bot: .14, tilt: .16, lift: .13, x: .10, roll: -5, turn: -6 },
  focus: { top: .70, bot: .20, tilt: .24, slant: .20, brow: -.09, bend: .06, pupil: .94, nod: 4 },
  glare: { top: .58, bot: .26, tilt: .50, slant: .46, brow: -.15, bend: 0, pupil: .80, nod: 8 },
  grit: { top: .62, bot: .30, tilt: .44, slant: .42, brow: -.13, bend: .02, pupil: .84, sweat: .6, shake: .5, nod: 6 },
  squeeze: { squeeze: 1, slant: .36, brow: -.16, sweat: 1, shake: 1, nod: 7, roll: 4 },
  worry: { top: .96, tilt: -.24, slant: -.34, brow: .06, bend: .10, pupil: .80, sweat: 1, x: .12, turn: 5 },
  gasp: { top: 1.18, slant: -.10, brow: .24, bend: .34, pupil: .62, nod: -6 },
  wince: { top: .60, bot: .30, wink: 1, tilt: .20, slant: .26, brow: -.10, roll: 9, turn: 8, nod: 5 },
  dazed: { spiral: 1, slant: -.16, brow: .10, roll: -10, nod: 6 },
  grin: { top: .92, bot: .40, brow: .12, bend: .40, blush: .5, nod: -3 },
  laugh: { top: .02, arc: 1, brow: .16, bend: .42, blush: 1, nod: -9, roll: 4 },
  sulk: { top: .62, tilt: .10, slant: .18, brow: -.06, x: .42, y: .06, blush: .6, turn: 14, roll: 4 },
  sad: { top: .70, tilt: -.42, slant: -.44, brow: .02, bend: .08, y: -.20, tear: 1, nod: 9 },
  shout: { top: .98, bot: .06, tilt: .52, slant: .50, brow: -.03, bend: .02, pupil: .74, shake: .6, nod: -2 },
};
const INK = '#1c1428';
const mix = (a, b, k) => { const o = {}; for (const n in REST) { const u = a[n] ?? REST[n], v = b[n] ?? REST[n]; o[n] = u + (v - u) * k; } return o; };
const face = (name) => ({ ...REST, ...FACES[name] });

function stroke(c, pts, w, ends = 1) { // a brush line that thins towards its ends
  const n = pts.length - 1; c.fillStyle = c.strokeStyle;
  for (let i = 0; i < n; i++) { const [a, b] = [pts[i], pts[i + 1]], m = Math.max(2, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / .008));
    for (let j = 0; j <= m; j++) { const k = (i + j / m) / n, r = w / 2 * (1 - ends + ends * Math.max(.3, Math.sin(Math.PI * k) ** .6)); c.beginPath(); c.arc(a[0] + (b[0] - a[0]) * j / m, a[1] + (b[1] - a[1]) * j / m, r, 0, 7); c.fill(); } }
}
const curve = (f, n = 20) => Array.from({ length: n + 1 }, (_, i) => f(i / n));

// Lashes: where along the lid each grows (0 is the nose's side), and how far it reaches out and up, in eye sizes.
const LASHES = {
  none: [], flick: [[.90, .46, .10], [.78, .40, .28]], wing: [[.94, .66, .20]],
  full: [[.94, .42, .04], [.84, .42, .20], [.72, .32, .32], [.58, .18, .36]], doll: [[.90, .42, .12], [.76, .34, .30], [-.84, .28, -.16], [-.70, .16, -.24]],
};
function eyes(c, p, s) {
  const lash = s.lash || 'none';
  const w = s.eyeW ?? .252, h = s.eyeH ?? .36, gap = s.gap ?? .465;
  for (const side of [1, -1]) {
    c.save(); c.translate(side * gap, 0); c.scale(side, 1); // (+x is outward)
    const shutBy = side < 0 ? p.wink : 0, sq = Math.max(p.squeeze, 0), top = p.top * (1 - shutBy) ;
    c.strokeStyle = INK;
    if (p.spiral > .5) {
      c.fillStyle = '#fffdf6'; c.beginPath(); c.arc(0, 0, w * 1.08, 0, 7); c.fill();
      stroke(c, curve((k) => [w * k * Math.cos(k * 15) * side, w * k * Math.sin(k * 15)], 60), .030, 0);
      stroke(c, curve((k) => [w * 1.1 * Math.cos(k * 6.283), w * 1.1 * Math.sin(k * 6.283)], 30), .026, 0);
    } else if (sq > .5) {
      stroke(c, [[w * .95, h * .50], [-w * .75, 0], [w * .95, -h * .50]], .052, .5);
    } else if (top < .16) {
      const a = p.arc > .5 ? 1 : -.7;
      stroke(c, curve((k) => { const x = -1.08 + 2.16 * k; return [x * w, (1 - x * x) * h * .62 * a - (a > 0 ? h * .22 : -h * .02)]; }), .056, .7);
      LASHES[lash].forEach(([k, x, y]) => { if (k > 0) { const q = (k * 2 - 1) * w * 1.04, b = (1 - (q / w) ** 2) * h * .62 * a - (a > 0 ? h * .22 : -h * .02); stroke(c, [[q, b], [q + w * x, b + h * y * (a > 0 ? 1 : -.8)]], .030, .6); } });
    } else {
      const big = Math.max(1, top), lid = (x) => h * (-1 + 2 * Math.min(1, top)) + p.tilt * h * .62 * (x / w), low = (x) => -h * big + 2 * h * p.bot * (1 - (.25 + Math.max(0, p.bot - .2) * 2) * (x / w) ** 2);
      const oval = () => { c.beginPath(); c.ellipse(0, 0, w * (1 + (big - 1) * .5), h * big, 0, 0, 7); };
      c.save(); oval(); c.clip();
      c.beginPath(); c.moveTo(-1, low(-w)); curve((k) => [-w * 1.3 + 2.6 * w * k, 0]).forEach(([x]) => c.lineTo(x, low(x))); c.lineTo(1, low(w));
      if (top < 1 || p.tilt > 0) { c.lineTo(1, lid(w * 1.3)); c.lineTo(-1, lid(-w * 1.3)); } else { c.lineTo(1, 1); c.lineTo(-1, 1); } c.closePath(); c.clip();
      c.fillStyle = '#fffdf6'; c.fillRect(-1, -1, 2, 2);
      const ix = side * p.x * w * .62 - w * .06, iy = p.y * h * .5, rw = w * .70 * Math.sqrt(p.pupil), rh = h * .72 * Math.sqrt(p.pupil);
      c.fillStyle = s.iris; c.beginPath(); c.ellipse(ix, iy, rw, rh, 0, 0, 7); c.fill(); // one flat colour, a pupil and one light
      c.fillStyle = INK; c.beginPath(); c.ellipse(ix, iy, rw * .52 * p.pupil, rh * .52 * p.pupil, 0, 0, 7); c.fill();
      c.fillStyle = '#fff'; c.beginPath(); c.arc(ix - side * rw * .34, iy + rh * .34, .036, 0, 7); c.fill();
      c.restore();
      // Lines: heavy above, a thin one below.
      c.strokeStyle = INK;
      const W = w * (1 + (big - 1) * .5), H = h * big, rim = (x) => H * Math.sqrt(Math.max(0, 1 - (x / W) ** 2));
      const tops = curve((k) => { const x = -W * 1.0 + 2.03 * W * k; return [x, Math.min(rim(Math.max(-W, Math.min(W, x))), top < 1 || p.tilt > 0 ? lid(x) : 9)]; }, 26).map(([x, y]) => [x, Math.max(y, -rim(x))]);
      stroke(c, tops, lash === 'none' ? .050 : .062, .62);
      stroke(c, curve((k) => { const x = W * (-.62 + 1.24 * k); return [x, Math.max(-rim(x), low(x))]; }), .024, .8);
      LASHES[lash].forEach(([k, x, y]) => { // (from the upper lid; a negative place is on the lower one)
        const q = tops[Math.round(Math.abs(k) * 26)], b = k > 0 ? q : [q[0], Math.max(-rim(q[0]), low(q[0]))]; stroke(c, [b, [b[0] + w * x, b[1] + h * y]], .032, .6); });
    }
    // Brow.
    c.strokeStyle = s.brow; const up = h * 1.36 + p.brow * .9 + (side > 0 ? p.lift : -p.lift * .3) - (p.arc > .5 ? .02 : 0);
    stroke(c, curve((k) => { const x = -w * .86 + w * 2.0 * k; return [x, up + p.slant * .42 * (k - .55) + p.bend * .22 * (1 - (2 * k - 1) ** 2) - .02]; }), s.browW ?? .062, .55);
    if (p.blush > .05) { c.globalAlpha = p.blush * .5; c.fillStyle = '#ee6a6a'; c.beginPath(); c.ellipse(w * .62, -h * 1.34, .115, .058, 0, 0, 7); c.fill(); c.globalAlpha = 1; }
    const drop = (x, y, r, a) => { c.globalAlpha = Math.min(1, a * 1.4); c.fillStyle = '#a9def8'; c.strokeStyle = '#4a7fb8'; c.lineWidth = .012; c.beginPath(); c.moveTo(x, y + r * 2.2); c.quadraticCurveTo(x + r * 1.5, y, x, y - r); c.quadraticCurveTo(x - r * 1.5, y, x, y + r * 2.2); c.fill(); c.stroke(); c.globalAlpha = 1; };
    if (p.sweat > .05 && side < 0) drop(w * 1.62, h * .62, .046, p.sweat);
    if (p.tear > .05) drop(w * .72, -h * 1.10, .040, p.tear);
    c.restore();
  }
}

root.PilotFace = { REST, FACES, mix, face, eyes, LASHES };
})(typeof window === 'undefined' ? globalThis : window);
