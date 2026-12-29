// node clubs/check.js: every pair of clubs can be told apart and every number can be read.
// With --write it also stores the logos as SVG files in clubs/logos.
const fs = require('fs'), path = require('path');
// (Of the clubs drawn by hand. The game has everybody in their home kit so far, so nobody has looked at how the others'
// away kits get along: some of them don't.)
const clubs = JSON.parse(fs.readFileSync(path.join(__dirname, 'clubs.json'), 'utf8')).clubs.filter(c => c.logo);
const C = require('./draw.js');
let bad = 0, low = [Infinity];
const fail = m => { bad++; console.log('FAIL ' + m); };
for (const c of clubs) for (const [n, k] of Object.entries(c.kits)) {
  for (const [f, v] of Object.entries(k)) if (!/^#[0-9A-Fa-f]{6}$/.test(v)) fail(`${c.id} ${n} ${f}: ${v}`);
  // A number reads by itself or through its outline.
  const r = Math.max(C.contrast(k.number, k.jersey), C.contrast(k.number, k.number_outline));
  if (r < 4.5) fail(`${c.id} ${n}: number contrast ${r.toFixed(1)}`);
}
for (const h of clubs) for (const g of clubs) if (h !== g) {
  const n = C.visitorKit(h, g), d = C.dist(h.kits.home.jersey, g.kits[n].jersey);
  if (d < low[0]) low = [d, `${g.id} (${n}) at ${h.id}`];
  if (d < C.CLEAR) fail(`${g.id} (${n}) at ${h.id}: jerseys only ${d.toFixed(1)} apart`);
  if (n === 'home') console.log(`note ${g.id} wear home colours at ${h.id}`);
}
if (process.argv.includes('--write')) {
  fs.mkdirSync(path.join(__dirname, 'logos'), { recursive: true });
  for (const c of clubs) fs.writeFileSync(path.join(__dirname, 'logos', c.id + '.svg'), C.logoSvg(c) + '\n');
}
console.log(`${bad ? 'FAIL' : 'PASS'}: ${clubs.length} clubs, closest pair ${low[1]} at ${low[0].toFixed(1)} (needs ${C.CLEAR})`);
process.exit(bad ? 1 : 0);
