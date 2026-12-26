// The pilots for their windows in the game: node tools/gen_crew.js writes scenes/crew/<side>_<number>.bin (their cages,
// seated) and .png (their faces, open and shut, and the front of the suit). Who they are: robots/crew.json.
// (Wants `npm install -g @napi-rs/canvas`.)
const fs = require('fs'), path = require('path'), { execSync } = require('child_process');
const HERE = path.dirname(__dirname), at = (p) => path.join(HERE, p), json = (p) => JSON.parse(fs.readFileSync(at(p)));
require(at('robots/face.js')); require(at('robots/pilot.js'));
const { Pilot: P, PilotFace: F } = globalThis, CLUBS = json('robots/parts.json').clubs, MATCH = json('clubs/clubs.json'), MINDS = json('robots/minds.json'), CREW = json('robots/crew.json');
const HALF = .235, MID = P.CY - .045, CELL = 256, SLOTS = MINDS.slots.map((s) => s.id);
const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));

function cages(spec, kit) { // the pieces, those of the head apart from those of the body
  const list = [], data = [], u16 = (v) => data.push(v & 255, v >> 8 & 255);
  for (const { role, net, on, steps, paint } of P.build(spec, 'sit')) {
    list.push({ head: on === 'head', color: rgb(P.colour(role, kit, spec)), paint: { face: 1, suit: 2 }[paint?.style] || 0, steps, points: net.pts.length, faces: net.faces.length });
    for (const p of net.pts) for (const v of p) u16(Math.round(v * 16000)); // (a sixteenth of a millimetre)
    for (const f of net.faces) { data.push(f.length); f.forEach(u16); }
  }
  return [list, Buffer.from(data)];
}

(async () => {
  const { createCanvas, loadImage } = require(path.join(execSync('npm root -g').toString().trim(), '@napi-rs/canvas')), sheet = await loadImage(at('scenes/tex/robots.png')), N = CELL;
  fs.mkdirSync(at('scenes/crew'), { recursive: true });
  for (const [k, side] of ['home', 'away'].entries()) {
    const id = MATCH.test_match[k], club = MATCH.clubs.findIndex((c) => c.id === id), kit = CLUBS[club].home;
    for (const [number, { temper, look, faces = {} }] of Object.entries(CREW[side])) {
      const set = { ...MINDS.sets[temper], ...faces }, names = SLOTS.map((s) => set[s]); names.forEach((n) => { if (!F.FACES[n]) throw Error(`${side} ${number}: no face "${n}"`); });
      const [pieces, data] = cages(look, kit), wide = pieces.find((p) => p.paint === 2) && P.build(look, 'sit').find((p) => p.paint?.style === 'suit').paint.wide;
      const head = Buffer.from(JSON.stringify({ slots: MINDS.slots.map((x) => [x.rank, x.hold]), neck: [P.NECK[0], P.NECK[1], P.NECK[2]], a: rgb(kit.a), c: rgb(kit.c), half: HALF, mid: MID, faces: names.map((n) => { const f = F.face(n); return [f.nod, f.turn, f.roll, f.shake]; }), pieces }));
      const size = Buffer.alloc(4); size.writeUInt32LE(head.length); fs.writeFileSync(at(`scenes/crew/${side}_${number}.bin`), Buffer.concat([size, head, data]));
      const w = look.body === 'woman', tint = P.TINT[look.tint], a = rgb(kit.a), s = { ...look, iris: P.EYE[look.eye], skin: P.SKIN[look.skin], eyeH: w ? .365 : .335, browW: w ? .056 : .084 };
      const cv = createCanvas(4 * N, 6 * N), c = cv.getContext('2d'), k = N / 2 / HALF * P.UNIT, E = P.EYES - MID;
      const dark = [0x1c, 0x14, 0x28]; s.brow = '#' + rgb(tint).map((v, j) => Math.round(v * .62 + dark[j] * .38).toString(16).padStart(2, '0')).join('');
      [...names, ...names].forEach((name, j) => {
        c.save(); c.translate((j % 4) * N, Math.floor(j / 4) * N); c.beginPath(); c.rect(2, 2, N - 4, N - 4); c.clip(); c.translate(N / 2, N / 2 - E * N / 2 / HALF); c.scale(k, -k); c.lineCap = c.lineJoin = 'round';
        let p = F.face(name); if (j >= names.length && p.top > .3 && p.squeeze < .5 && p.spiral < .5) p = { ...p, top: .1, arc: 0 };
        F.draw(c, p, s); c.restore();
      });
      // The suit's front, half a metre each way: white sides, a seam, and the logo on the left of the chest (robots/crew.js).
      const M = 2 * N, y0 = 4 * N, im = c.getImageData(0, y0, M, M), put = (i, rgb) => im.data.set([...rgb, 255], i * 4);
      for (let y = 0; y < M; y++) for (let x = 0; x < M; x++) {
        const z = Math.abs((x + .5) / M * .5 - .25), Y = 1.06 - (y + .5) / M * .5;
        if ((z > wide || Y < .74) && z > wide * .56 + .55 * Math.max(0, Y - .70) && Y < .84) put(y * M + x, [246, 242, 234]); else if (z < .0028) put(y * M + x, a.map((v, j) => v * [.80, .78, .86][j]));
      }
      c.putImageData(im, 0, y0);
      const C = sheet.width / 8, cell = 10 + club, W = .084 / .5 * M; c.save(); c.translate((-.066 + .25) / .5 * M, y0 + (1.06 - .880) / .5 * M); c.scale(-1, 1); // (seen from in front, +z is on the left)
      c.imageSmoothingQuality = 'high'; c.drawImage(sheet, (cell % 8) * C, Math.floor(cell / 8) * C, C, C, -W / 2, -W / 2, W, W); c.restore();
      fs.writeFileSync(at(`scenes/crew/${side}_${number}.png`), cv.toBuffer('image/png'));
    }
  }
})();
