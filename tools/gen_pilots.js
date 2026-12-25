// The robots' pilots for RUSSET: node tools/gen_pilots.js writes scenes/pilots.ron and their faces, scenes/tex/pilot_*.png.
// Bodies and faces come from robots/pilot.js and robots/face.js, which the garage page draws with too.
const fs = require('fs'), path = require('path'), { execSync } = require('child_process');
const HERE = path.dirname(__dirname);
require(path.join(HERE, 'robots/face.js')); require(path.join(HERE, 'robots/pilot.js'));
const { Pilot: P, PilotFace: F } = globalThis, CLUBS = JSON.parse(fs.readFileSync(path.join(HERE, 'robots/parts.json'))).clubs, NAMES = Object.keys(F.FACES);
const CAST = [ // club, looks, stance, face
  ['Kites', { body: 'man', build: 'regular', face: 'round', hair: 'crop', freckles: 'few', nose: 'long', stache: 'classic', skin: 1, tint: 1, eye: 0 }, 'COOL', 'calm'],
  ['Salamanders', { body: 'woman', build: 'regular', face: 'heart', hair: 'tail', lash: 'full', nose: 'quarter', shadow: 'gold', lips: 'rose', gloves: 'off', skin: 3, tint: 0, eye: 5 }, 'SHOWY', 'grin'],
  ['Moths', { body: 'man', build: 'stocky', face: 'square', hair: 'curls', nose: 'wide', stache: 'walrus', wear: 'round', skin: 5, tint: 0, eye: 0 }, 'GRITTY', 'focus'],
  ['Herons', { body: 'woman', build: 'slim', face: 'round', hair: 'bob', lash: 'wing', nose: 'button', freckles: 'many', blush: 'soft', lips: 'red', wear: 'round', skin: 0, tint: 5, eye: 1 }, 'COOL', 'smirk'],
  ['Hares', { body: 'man', build: 'slim', face: 'heart', hair: 'sweep', nose: 'round', stache: 'handlebar', gloves: 'off', wear: 'square', skin: 2, tint: 3, eye: 3 }, 'SHOWY', 'laugh'],
  ['Yaks', { body: 'woman', build: 'stocky', face: 'round', hair: 'buns', lash: 'doll', nose: 'diamond', mark: 'black', skin: 4, tint: 6, eye: 4 }, 'HOT', 'glare'],
];
const TALL = 1.5, HALF = .235, n = (v) => (Math.abs(v) < 5e-5 ? '0' : String(+v.toFixed(4))), f = (v) => v.toFixed(4), vec = (p) => `(${p.map(n).join(', ')})`;
const rgb = (h) => vec([1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255));
const INK = '1.0 + floor(fract(dot(base.rgb, vec3<f32>(7.13, 3.37, 5.71))) * 50.0)', toon = (c, ink) => `color: "${c}", cel: Some((shade: "mix((${c}) * vec3<f32>(0.90, 0.85, 0.91), #4a3a6e, 0.05)", ink: "${ink}"))`;

const print = (name, wide, club) => // the suit's shell: a seam down the front and the logo on the upper left chest, as crew.js paints it
  `(name: "${name}", image: "tex/robots.png", vars: [("y", "p.y + ${f(TALL / 2)}"), ("on", "step(0.0, p.x) * step(abs(p.z), ${f(wide)})"), ("l", "sheet(vec2<f32>(0.5 + (p.z + 0.066) / 0.084, 0.5 + (y - 0.880) / 0.084), vec2<f32>(8.0, 8.0), ${10 + club}.0)"), ("k", "mix(base.rgb, #f6f2ea, max(step(abs(p.z), ${f(wide)}), step(y, 0.74)) * step(${f(wide * .56)} + 0.55 * max(0.0, y - 0.70), abs(p.z)) * step(y, 0.84))"), ("c", "mix(mix(k, k * vec3<f32>(0.80, 0.78, 0.86), on * step(abs(p.z), 0.0028)), l.rgb, l.a * on)")], ${toon('c', '7.0')}),`;
const faceMat = (i) => `(name: "face${i}", image: "tex/pilot_${i}.png", vars: [("y", "p.y + ${f(TALL / 2)}"), ("f", "sheet(vec2<f32>(0.5 + p.z / ${f(2 * HALF)}, (y - ${f(P.CY - .045 - HALF)}) / ${f(2 * HALF)}), vec2<f32>(4.0, 4.0), eyes)"), ("c", "mix(base.rgb, f.rgb, f.a * step(0.12, n.x))")], ${toon('c', '3.0')}),`;
function part(i, spec, kit, club, stance, look) {
  const mats = [faceMat(i)], rows = P.build(spec, stance).map(({ role, net, on, steps, paint }, k) => {
    if (steps === 1) net = P.subdivide(net); // (small round things: one step is all they need)
    let m = 'cloth'; if (paint?.style === 'face') m = 'face' + i; else if (paint?.style === 'suit') mats.push(print(m = `print${i}_${k}`, paint.wide, club));
    return `(name: "${role}_${k}", cage: Some((points: [${net.pts.map(vec).join(', ')}], faces: [${net.faces.map((q) => `[${q.join(', ')}]`).join(', ')}]${steps < 2 ? ', flat: true' : ''})), color: Some(${rgb(P.colour(role, kit, spec))}), material: "${m}", bone: "${on}", collide: false),`; });
  rows.push(`(name: "solid", box: (0.12, ${TALL / 2}, 0.16), at: (0, ${TALL / 2}, 0), render: false),`);
  return [mats, `        (name: "pilot${i}", detail: "1.5 mm", pieces: [\n            ${rows.join('\n            ')}\n        ], bones: [(name: "body", pivot: (0, 0.6, 0), parent: ""), (name: "head", pivot: ${vec(P.NECK)}, parent: "body")], faces: Some((looks: [${NAMES.map((q, k) => `("${q}", ${k}, 0)`).join(', ')}])), clips: [(name: "still", length: 1, loop: true, tracks: [], face: [(0, "${look}")])]),`];
}
async function sheets() { // sixteen faces to a pilot, in the library's order
  const { chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright')), b = await chromium.launch(), page = await b.newPage();
  await page.addScriptTag({ path: path.join(HERE, 'robots/face.js') });
  for (const [i, [, s]] of CAST.entries()) {
    const url = await page.evaluate(({ s, w, tint, eye, skin, down, HALF, U, E }) => {
      const F = window.PilotFace, N = 512, cv = Object.assign(document.createElement('canvas'), { width: 4 * N, height: 4 * N }), c = cv.getContext('2d'), k = N / 2 / HALF * U;
      const dark = [0x1c, 0x14, 0x28], brow = '#' + [1, 3, 5].map((q, j) => Math.round(parseInt(tint.slice(q, q + 2), 16) * .62 + dark[j] * .38).toString(16).padStart(2, '0')).join('');
      Object.keys(F.FACES).forEach((name, j) => { c.save(); c.translate((j % 4) * N, Math.floor(j / 4) * N); c.beginPath(); c.rect(1, 1, N - 2, N - 2); c.clip(); c.translate(N / 2, N / 2 - E * N / 2 / HALF); c.scale(k, -k); c.lineCap = c.lineJoin = 'round';
        const p = F.face(name); F.draw(c, p, { ...s, iris: eye, brow, skin, down, eyeH: w ? .365 : .335, browW: w ? .056 : .084 }); c.restore(); });
      return cv.toDataURL('image/png');
    }, { s, w: s.body === 'woman', tint: P.TINT[s.tint], eye: P.EYE[s.eye], skin: P.SKIN[s.skin], down: P.down(s), HALF, U: P.UNIT, E: P.EYES - P.CY + .045 });
    fs.writeFileSync(path.join(HERE, `scenes/tex/pilot_${i}.png`), Buffer.from(url.split(',')[1], 'base64'));
  }
  await b.close();
}
const mats = [], parts = [], spawn = [];
CAST.forEach(([name, spec, stance, look], i) => {
  const club = CLUBS.findIndex((c) => c.name.endsWith(name)), kit = CLUBS[club].home, a = (24 - 6 * i) * Math.PI / 360;
  const [m, body] = part(i, spec, kit, club, stance, look); mats.push(...m); parts.push(body);
  spawn.push(`(components: {"Name": "pilot${i}", "Transform": (pos: (0, ${TALL / 2}, ${n(1.75 - .70 * i)}), rot: (0, ${n(Math.sin(a))}, 0, ${n(Math.cos(a))})), "Shape": (part: "pilot${i}"), "Animator": (clip: "still")}),`);
});
fs.writeFileSync(path.join(HERE, 'scenes/pilots.ron'), `// The robots' pilots. Generated by tools/gen_pilots.js: edit that.
(
    name: "pilots", fixed_hz: 120, frame_hz: 60, max_substeps: 4,
    systems: (fixed: ["animate"]),
    look: Some((sun: (dir: (0.70, 0.62, 0.42)), sky: (zenith: (0.30, 0.55, 0.92), horizon: (0.36, 0.68, 0.98), clouds: 0), shadows: (ao: 0), ink: (wide: 0.005, most: 5, color: (0.07, 0.05, 0.12)))),
    materials: [
        ${mats.join('\n        ')}
        (name: "cloth", ${toon('base.rgb', INK)}),
        (name: "ground", vars: [("yd", "abs(fract(p.x / 4.572 + 0.72) - 0.5) * 4.572")], color: "mix(mix(#a9dc9a, #9bd392, step(0.5, fract(p.x / 9.144 + 0.36))), #fffdf6, step(yd, 0.055))", cel: Some((shade: "lit * #b3b4e0", ink: "0"))),
    ],
    parts: [
${parts.join('\n')}
    ],
    spawn: [
        (components: {"Name": "camera", "Transform": (pos: (7.4, 1.25, 0)), "Camera": (target: (0, 0.80, 0), fov_y_deg: 15.4)}),
        (components: {"Name": "ground", "Transform": (pos: (0, -0.5, 0)), "Shape": (box: (80, 0.5, 80)), "Material": (color: (0.7, 0.8, 0.9), shader: "ground")}),
        ${spawn.join('\n        ')}
    ],
)
`);
if (!process.argv.includes('--no-sheet')) sheets();
