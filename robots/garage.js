// Puts a robot together from parts.json (tools/gen_robots.py writes it) and paints it as the game does.
{
const $ = (id) => document.getElementById(id), T = THREE, V = (a) => new T.Vector3(...a), R = Math.SQRT1_2;
const LINES = { slab: 'Slab', stock: 'Stock', curve: 'Curve', blade: 'Blade' };
const HEADS = { ram: 'Ram', cage: 'Cage', lens: 'Lens', crest: 'Crest', hare: 'Hare', swept: 'Swept', block: 'Block', visor: 'Visor' };
const SLOTS = { head: 'Head', core: 'Chest', shoulders: 'Shoulders', arms: 'Arms', hips: 'Hips', legs: 'Legs', feet: 'Feet' };
const POSE = { proud: 'Stand', sprint: 'Sprint', set: 'Stance', reach: 'Catch', throw: 'Throw' };
const BIG = { slab: .25, stock: .205, blade: .15, curve: .15 }, LOW = { slab: .06, stock: .064, blade: .066, curve: .06 };
const SHO = { slab: [.17, -.105, 0], stock: [.128, -.07, 0], blade: [.084, -.01, -.03], curve: [.068, .006, 0] };
const LOGO = { ram: [.17, -.04, .085], cage: [.178, -.036, .105], lens: [.15, -.02, .001], crest: [.15, -.03, .085], hare: [.156, -.055, .06], swept: [.15, -.03, .075], block: [.14, -.03, .078], visor: [.15, -.03, .07] };
let D, S = { spec: { head: 'ram', core: 'stock', shoulders: 'slab', arms: 'stock', hips: 'stock', legs: 'stock', feet: 'stock' }, club: 0, away: false, num: 7, pose: 'proud', hits: false };
const past = [];
let yaw = .45, tilt = .06, spin = true, dirty = true;

const renderer = new T.WebGLRenderer({ canvas: $('view'), antialias: true });
renderer.shadowMap.enabled = true; renderer.shadowMap.type = T.PCFShadowMap;
renderer.outputColorSpace = T.LinearSRGBColorSpace; // (colours go to the screen just as painted)
T.ColorManagement.enabled = false;
const scene = new T.Scene(), cam = new T.PerspectiveCamera(20, 1, 1, 40), sun = new T.DirectionalLight(0xffffff, 1);
scene.background = new T.Color('#9fd0f5');
sun.position.set(4.2, 5, 2.5); sun.castShadow = true; sun.shadow.mapSize.set(2048, 2048); sun.shadow.bias = -.002; sun.shadow.normalBias = .01;
Object.assign(sun.shadow.camera, { left: -1.7, right: 1.7, top: 1.7, bottom: -1.7, near: 1, far: 12 });
sun.target.position.set(0, .9, 0);
scene.add(sun, sun.target);

const VERT = `attribute vec3 rest; attribute vec3 restn; attribute vec2 kind; varying vec3 vp, vn, wn; varying vec2 vk;
#include <common>
#include <shadowmap_pars_vertex>
void main(){ vp = rest; vn = restn; vk = kind;
#include <beginnormal_vertex>
#include <defaultnormal_vertex>
#include <begin_vertex>
#include <project_vertex>
#include <worldpos_vertex>
#include <shadowmap_vertex>
wn = normalize(mat3(modelMatrix) * normal); }`;
const HEAD = `
#include <common>
#include <packing>
#include <lights_pars_begin>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
uniform vec3 sunDir; varying vec3 wn;
float sun(){ return smoothstep(.02, .07, dot(normalize(wn), sunDir)) * smoothstep(.35, .65, getShadowMask()); }
`;
const paintCode = (livery) => HEAD + `
varying vec3 vp, vn; varying vec2 vk;
uniform sampler2D tex; uniform vec3 A, B, C, num, edge, frame, metal, eye, sole; uniform vec4 J; // shoulder y, z, waist, neck
uniform vec3 sho; uniform vec3 logo; uniform vec2 big; uniform vec3 shin; uniform float digits[2]; uniform float two, cell;
#define sat(x) clamp(x, 0., 1.)
vec4 sheet(vec2 uv, float k){ vec2 dx = dFdx(uv) / 8., dy = dFdy(uv) / 8.; if (min(uv.x, uv.y) < 0. || max(uv.x, uv.y) > 1.) return vec4(0.);
  vec2 at = vec2(mod(k, 8.), floor(k / 8.)); vec2 u = clamp(vec2(uv.x, 1. - uv.y), .004, .996); return textureGrad(tex, (at + u) / 8., dx, dy); }
void number(inout vec3 c, float x, float y, float high, float on){ for (int i = 0; i < 2; i++) { if (i == 1 && two < .5) break;
  float off = (float(i) - .5 * two) * .62 * high; vec4 s = sheet(vec2(.5 + (x - off) / high, .5 + y / high), digits[i]); c = mix(c, mix(edge, num, s.r), s.a * on); } }
void main(){ vec3 p = vp, n = normalize(vn); float role = floor(vk.x + .5), arm = vk.y, sg = p.z > 0. ? 1. : -1.;
  float dy = p.y - J.x, dz = abs(p.z) - J.y;
  vec3 q = vec3(p.x, mix(p.y, J.x + .70711 * (dy - dz), arm), sg * mix(abs(p.z), J.y + .70711 * (dy + dz), arm));
  vec3 m = vec3(n.x, mix(n.y, .70711 * (n.y - n.z * sg), arm), mix(n.z, sg * .70711 * (n.y + n.z * sg), arm));
  float h = q.y / J.x, u = q.x, v = q.z, o = abs(q.z);
  float k = ${livery[0]}; float lb = sat(${livery[1]}); float lc = sat(${livery[2]}) * (1. - lb);
  vec3 c = mix(mix(A, B, lb), C, lc);
  number(c, -p.z * sign(n.x), p.y - big.y, big.x, step(.45, abs(n.x)) * (1. - arm) * step(J.z + .05, p.y) * step(p.y, J.w + .02));
  number(c, (q.x - sho.z) * sg, q.y - J.x - sho.y, sho.x, step(.6, abs(m.z)) * arm * step(J.x - .24, q.y) * step(.5, abs(cell - 2.))); // (the Moths wear their eyespots there)
  vec4 l = sheet(vec2(.5 + (p.x - logo.y) * sg / logo.z, .5 + (p.y - logo.x) / logo.z), 10. + cell); c = mix(c, l.rgb, l.a * step(.45, abs(n.z)) * (1. - arm) * step(J.w + .06, p.y));
  vec4 w = sheet(vec2(.5 + (p.y - shin.z) / .17, .5 - (p.x - .006) * sg / .17), 18. + cell); c = mix(c, mix(edge, num, w.r), w.a * step(.6, n.z * sg) * (1. - arm) * step(p.y, shin.y) * step(shin.x, p.y));
  if (role > .5) c = role < 1.5 ? frame : role < 2.5 ? metal : role < 3.5 ? eye : role < 4.5 ? mix(B, C, lb) : sole;
  bool glows = role > 2.5 && role < 3.5; float up = glows ? 0. : step(.55, m.y);
  vec3 lit = mix(mix(c, vec3(1.), .26 * up), vec3(.29, .227, .431), .3 * step(m.y, -.45));
  vec3 shade = glows ? c : mix(c * .62, vec3(.29, .227, .431), .3) + .04 * up;
  gl_FragColor = vec4(mix(shade, lit, sun()), 1.); }`;
const uniforms = (more) => T.UniformsUtils.merge([T.UniformsLib.lights, { sunDir: { value: sun.position.clone().sub(sun.target.position).normalize() } }, more]);
const inkMat = new T.ShaderMaterial({ side: T.BackSide, vertexShader: `attribute vec3 fat; void main(){ vec4 a = projectionMatrix * modelViewMatrix * vec4(position, 1.); vec3 n = normalize(normalMatrix * fat); a.xy += normalize(n.xy + 1e-5) * vec2(projectionMatrix[0][0], projectionMatrix[1][1]) * .0062 * min(1., length(n.xy) * 2.) ; a.z += .0004 * a.w; gl_Position = a; }`, fragmentShader: 'void main(){ gl_FragColor = vec4(.07, .05, .12, 1.); }' });
const ground = new T.Mesh(new T.PlaneGeometry(60, 60).rotateX(-Math.PI / 2), new T.ShaderMaterial({ lights: true, uniforms: uniforms({}),
  vertexShader: `varying vec3 wn, wp;
#include <common>
#include <shadowmap_pars_vertex>
void main(){
#include <beginnormal_vertex>
#include <defaultnormal_vertex>
#include <begin_vertex>
#include <project_vertex>
#include <worldpos_vertex>
#include <shadowmap_vertex>
wn = vec3(0., 1., 0.); wp = worldPosition.xyz; }`,
  fragmentShader: 'varying vec3 wp;' + HEAD + `void main(){ vec3 c = mix(vec3(.663, .863, .604), vec3(.608, .827, .573), step(.5, fract(wp.x / 9.144 + .36)));
  c = mix(c, vec3(1., .99, .96), step(abs(fract(wp.x / 4.572 + .72) - .5) * 4.572, .055)); gl_FragColor = vec4(mix(c * vec3(.70, .705, .88), c, sun()), 1.); }` }));
ground.receiveShadow = true; scene.add(ground);
const bot = new T.Group(); scene.add(bot);

// ---- Joints and poses, as in gen_robots.py ----
function joints(s) {
  const P = (k) => D.parts[k][s[k]].joints, a = P('feet')[0], [sh, th] = P('legs'), [hz, up] = P('hips'), [tall, sz, nk] = P('core'), [ua, fa] = P('arms');
  const knee = a + sh, hip = knee + th, waist = hip + up, y = waist + tall;
  const at = { pelvis: [0, hip + .02, 0], chest: [0, waist, 0], head: [-.01, y + nk + .012, 0] }, on = { pelvis: '', chest: 'pelvis', head: 'chest' };
  for (const [n, g] of [['_r', 1], ['_l', -1]]) {
    const arm = (t) => [0, y - R * t, g * (sz + R * t)];
    Object.assign(at, { ['arm' + n]: arm(0), ['fore' + n]: arm(ua), ['hand' + n]: arm(ua + fa), ['thigh' + n]: [0, hip, g * hz], ['shin' + n]: [0, knee, g * hz], ['foot' + n]: [0, a, g * hz] });
    Object.assign(on, { ['arm' + n]: 'chest', ['fore' + n]: 'arm' + n, ['hand' + n]: 'fore' + n, ['thigh' + n]: 'pelvis', ['shin' + n]: 'thigh' + n, ['foot' + n]: 'shin' + n });
  }
  return { at, on, ankle: a, knee, hip, waist, y, sz, hz, neck: y + nk, leg: sh + th, arm: ua + fa };
}
const rad = Math.PI / 180, turned = (x = 0, y = 0, z = 0) => new T.Quaternion().setFromAxisAngle(V([0, 1, 0]), y * rad).multiply(new T.Quaternion().setFromAxisAngle(V([0, 0, 1]), z * rad)).multiply(new T.Quaternion().setFromAxisAngle(V([1, 0, 0]), x * rad));
const frameOf = (d, n) => { d = d.clone().normalize(); n = n.clone().addScaledVector(d, -n.dot(d)).normalize(); return new T.Matrix4().makeBasis(d, n, d.clone().cross(n)); };
const between = (d, n, u, k) => new T.Quaternion().setFromRotationMatrix(frameOf(d, n).multiply(frameOf(u, k).transpose()));
function chain(j, start, end, pole, k) {
  const u = j[1].clone().sub(j[0]), v = j[2].clone().sub(j[1]), a = u.length(), b = v.length(), d = end.clone().sub(start);
  const far = Math.min(Math.max(d.length(), Math.abs(a - b) + .03), (a + b) * .998), w = d.normalize(), out = pole.clone().addScaledVector(w, -pole.dot(w)).normalize();
  const t = (a * a + far * far - b * b) / (2 * far), mid = w.clone().multiplyScalar(t).addScaledVector(out, Math.sqrt(Math.max(0, a * a - t * t))), n = out.clone().cross(w);
  return [between(mid, n, u, k), between(w.clone().multiplyScalar(far).sub(mid), n, v, k)];
}
function posed(J, name) {
  const p = D.poses[name], at = Object.fromEntries(Object.entries(J.at).map(([k, v]) => [k, V(v)])), G = { pelvis: turned(...p.body), chest: turned(...p.chest), head: turned(...p.head) };
  const P = { pelvis: at.pelvis.clone().sub(V([0, p.drop * J.leg, 0])) }, off = (b, a) => at[b].clone().sub(at[a]).applyQuaternion(G[a]).add(P[a]);
  P.chest = off('chest', 'pelvis'); P.head = off('head', 'chest');
  const yawed = turned(0, p.chest[1]);
  [['_r', 1], ['_l', -1]].forEach(([n, s], i) => {
    const [[fx, fy, fo], tip, toe] = p.feet[i], aim = turned(0, toe), a = 'thigh' + n, b = 'arm' + n;
    P[a] = off(a, 'pelvis');
    [G[a], G['shin' + n]] = chain([at[a], at['shin' + n], at['foot' + n]], P[a], V([fx * J.leg, J.ankle + fy * J.leg, s * (J.hz + fo * J.leg * .6)]), V([1, .12, 0]).applyQuaternion(aim), V([0, 0, -1]));
    G['foot' + n] = turned(0, toe, tip); P['shin' + n] = off('shin' + n, a); P['foot' + n] = off('foot' + n, 'shin' + n);
    P[b] = off(b, 'chest');
    const [x, y, z] = p.hands[i];
    [G[b], G['fore' + n]] = chain([at[b], at['fore' + n], at['hand' + n]], P[b], V([x, y, s * z]).multiplyScalar(J.arm).applyQuaternion(yawed).add(P[b]), V([-.75, -.55, s * .55]).applyQuaternion(yawed), V([0, s * R, R]));
    G['hand' + n] = G['fore' + n]; P['fore' + n] = off('fore' + n, b); P['hand' + n] = off('hand' + n, 'fore' + n);
  });
  return { G, P };
}

// ---- Putting it together ----
function blocksOf(s) {
  const out = [];
  for (const slot in s) for (const b of D.parts[slot][s[slot]].blocks) {
    if (['pelvis', 'chest', 'head'].includes(b[0])) out.push({ bone: b[0], b, g: 1, slot }); else for (const g of [1, -1]) out.push({ bone: b[0] + (g > 0 ? '_r' : '_l'), b, g, slot });
  }
  return out;
}
const hung = (p, J) => { const y = p[1] - J.y, z = Math.abs(p[2]) - J.sz; return J.sz + R * (y + z); };
function measure(s) {
  const J = joints(s); let kg = D.inside, tall = 0, wide = 0;
  for (const { bone, b, g, slot } of blocksOf(s)) {
    kg += b[3]; const o = J.at[bone];
    for (let i = 0; i < b[4].length; i += 3) { tall = Math.max(tall, b[4][i + 1] + o[1]); if (slot === 'shoulders') wide = Math.max(wide, 2 * hung([0, b[4][i + 1] + o[1], g * b[4][i + 2] + o[2]], J)); }
  }
  return { kg, tall, wide, reach: J.arm + .15 };
}
function build() {
  bot.traverse((m) => m.geometry?.dispose()); bot.clear();
  const J = joints(S.spec), { G, P } = posed(J, S.pose), club = D.clubs[S.club], c = S.away ? club.away : club.home, col = (h) => ({ value: new T.Color(h) }), n = Math.max(0, Math.min(99, S.num | 0));
  const sp = S.spec, lg = LOGO[sp.head], sh = J.knee - J.ankle;
  const mat = new T.ShaderMaterial({ lights: true, vertexShader: VERT, fragmentShader: paintCode(club.livery), uniforms: uniforms({ A: col(c.a), B: col(c.b), C: col(c.c), num: col(c.num), edge: col(c.edge), frame: col(c.frame), metal: col(c.metal), eye: col(c.eye), sole: col(c.sole),
    J: { value: new T.Vector4(J.y, J.sz, J.waist, J.neck) }, sho: { value: V(SHO[sp.shoulders]) }, logo: { value: V([J.neck + .012 + lg[0], lg[1], lg[2]]) }, big: { value: new T.Vector2(BIG[sp.core], J.y - LOW[sp.core]) },
    shin: { value: V([J.ankle, J.knee, J.ankle + .52 * sh]) }, digits: { value: n > 9 ? [Math.floor(n / 10), n % 10] : [n, 0] }, two: { value: n > 9 ? 1 : 0 }, cell: { value: S.club } }) });
  mat.uniforms.tex = { value: sheetTex };
  const by = {};
  for (const x of blocksOf(sp)) (by[x.bone] ||= []).push(x);
  for (const bone in by) {
    const pos = [], nor = [], rest = [], kind = [], fat = [], o = J.at[bone], arm = /arm|fore|hand/.test(bone) ? 1 : 0, boxes = {}, a45 = new T.Quaternion().setFromAxisAngle(V([1, 0, 0]), arm ? (bone.endsWith('r') ? 1 : -1) * Math.PI / 4 : 0);
    for (const { b, g, slot } of by[bone]) {
      const box = (boxes[slot] ||= new T.Box3());
      const p = [], idx = b[5], soft = [];
      for (let i = 0; i < b[4].length; i += 3) { const v = V([b[4][i], b[4][i + 1], b[4][i + 2] * g]); p.push(v); soft.push(V([0, 0, 0])); if (!b[2]) box.expandByPoint(v.clone().applyQuaternion(a45)); }
      const mid = p.reduce((s, v) => s.add(v), V([0, 0, 0])).multiplyScalar(1 / p.length);
      const face = [];
      for (let i = 0; i < idx.length; i += 3) { const t = g > 0 ? [idx[i], idx[i + 1], idx[i + 2]] : [idx[i], idx[i + 2], idx[i + 1]]; const m = p[t[1]].clone().sub(p[t[0]]).cross(p[t[2]].clone().sub(p[t[0]])).normalize(); face.push([t, m]); }
      p.forEach((v, i) => { const seen = []; for (const [t, m] of face) if (t.includes(i) && !seen.some((q) => q.dot(m) > .999)) { seen.push(m); soft[i].add(m); } soft[i].normalize(); });
      for (const [t, m] of face) for (const i of t) { const v = p[i]; pos.push(v.x, v.y, v.z); nor.push(m.x, m.y, m.z); rest.push(v.x + o[0], v.y + o[1], v.z + o[2]); kind.push(b[1], arm); fat.push(soft[i].x, soft[i].y, soft[i].z); }
    }
    const geo = new T.BufferGeometry();
    for (const [k, a, w] of [['position', pos, 3], ['normal', nor, 3], ['rest', rest, 3], ['restn', nor, 3], ['kind', kind, 2], ['fat', fat, 3]]) geo.setAttribute(k, new T.Float32BufferAttribute(a, w));
    const at = new T.Group(); at.position.copy(P[bone]); at.quaternion.copy(G[bone]);
    const m = new T.Mesh(geo, mat); m.castShadow = m.receiveShadow = true; at.add(m, new T.Mesh(geo, inkMat));
    if (S.hits) for (const box of Object.values(boxes)) {
      if (box.isEmpty()) continue;
      const size = box.getSize(V([0, 0, 0])), e = new T.BoxGeometry(size.x, size.y, size.z), h = new T.Group();
      h.add(new T.Mesh(e, new T.MeshBasicMaterial({ color: '#ffe14d', transparent: true, opacity: .22, depthTest: false })), new T.LineSegments(new T.EdgesGeometry(e), new T.LineBasicMaterial({ color: '#17131f', depthTest: false })));
      h.children.forEach((x) => { x.position.copy(box.getCenter(V([0, 0, 0]))); x.renderOrder = 5; }); h.quaternion.copy(a45).invert(); at.add(h);
    }
    bot.add(at);
  }
  dirty = true;
}

// ---- Controls ----
const press = (box, on) => box.querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', b.dataset.v === String(on)));
let range;
function show() {
  for (const k in SLOTS) press($('s-' + k), S.spec[k]);
  press($('poses'), S.pose); press($('clubs'), S.club); $('away').setAttribute('aria-pressed', S.away); $('hits').setAttribute('aria-pressed', S.hits); $('undo').disabled = !past.length;
  if (document.activeElement !== $('num')) $('num').value = S.num;
  const c = D.clubs[S.club]; $('bay').style.setProperty('--a', c.home.a);
  const m = measure(S.spec);
  for (const [k, f] of [['kg', (v) => Math.round(v) + ' kg'], ['tall', (v) => v.toFixed(2) + ' m'], ['wide', (v) => v.toFixed(2) + ' m'], ['reach', (v) => v.toFixed(2) + ' m']]) { const [lo, hi] = range[k]; $('b-' + k).style.width = 8 + 92 * (m[k] - lo) / (hi - lo) + '%'; $('v-' + k).textContent = f(m[k]); }
  build();
  try { localStorage.setItem('garage', JSON.stringify(S)); } catch { /* not kept */ }
}
function set(change) { past.push(JSON.stringify(S)); if (past.length > 60) past.shift(); change(S); show(); }
function start() {
  const opts = (k, names) => Object.entries(names).map(([v, t]) => `<button data-v="${v}">${t}</button>`).join('');
  $('slots').innerHTML = Object.entries(SLOTS).map(([k, t]) => `<div class="row"><b>${t}</b><div class="opts" id="s-${k}">${opts(k, k === 'head' ? HEADS : LINES)}</div></div>`).join('');
  $('stats').innerHTML = [['kg', 'Weight'], ['tall', 'Height'], ['wide', 'Shoulders'], ['reach', 'Arm reach']].map(([k, t]) => `<div class="stat"><b>${t}</b><div><i id="b-${k}"></i></div><span id="v-${k}"></span></div>`).join('');
  $('poses').innerHTML = opts('', POSE);
  $('clubs').innerHTML = D.clubs.map((c, i) => `<button class="club" data-v="${i}"><i><s style="background:${c.home.a}"></s><s style="background:${c.home.b}"></s><s style="background:${c.home.c}"></s></i>${c.name.split(' ').pop()}</button>`).join('');
  for (const k in SLOTS) $('s-' + k).onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) set((s) => { s.spec[k] = v; }); };
  $('poses').onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) set((s) => { s.pose = v; }); };
  $('clubs').onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) set((s) => { s.club = +v; }); };
  $('away').onclick = () => set((s) => { s.away = !s.away; }); $('hits').onclick = () => set((s) => { s.hits = !s.hits; });
  $('num').oninput = (e) => { if (e.target.value !== '') set((s) => { s.num = Math.max(0, Math.min(99, +e.target.value | 0)); }); };
  $('undo').onclick = () => { if (past.length) { S = JSON.parse(past.pop()); show(); } };
  const any = (o) => { const k = Object.keys(o); return k[Math.floor(Math.random() * k.length)]; };
  $('mix').onclick = () => set((s) => { for (const k in SLOTS) s.spec[k] = any(k === 'head' ? HEADS : LINES); s.club = +any(D.clubs); s.num = Math.floor(Math.random() * 100); });
  // What the bars run between: the least and the most any build can have.
  const all = []; for (const h in HEADS) for (const l in LINES) all.push(measure({ head: h, core: l, shoulders: l, arms: l, hips: l, legs: l, feet: l }));
  range = {}; for (const k of ['kg', 'tall', 'wide', 'reach']) range[k] = [Math.min(...all.map((m) => m[k])), Math.max(...all.map((m) => m[k]))];
  for (const c of Object.keys(LINES)) for (const s of Object.keys(LINES)) { const w = measure({ ...S.spec, core: c, shoulders: s }).wide; range.wide = [Math.min(range.wide[0], w), Math.max(range.wide[1], w)]; }
  try { const o = JSON.parse(localStorage.getItem('garage')); if (o && Object.keys(SLOTS).every((k) => D.parts[k][o.spec[k]]) && D.clubs[o.club] && POSE[o.pose]) S = o; } catch { /* a fresh start */ }
  $('wait').remove(); show();
}
let held = null;
const cv = $('view');
cv.onpointerdown = (e) => { held = [e.clientX, e.clientY]; spin = false; cv.setPointerCapture(e.pointerId); };
cv.onpointermove = (e) => { if (held) { yaw += (e.clientX - held[0]) * .01; tilt = Math.max(0, Math.min(.9, tilt + (e.clientY - held[1]) * .005)); held = [e.clientX, e.clientY]; dirty = true; } };
cv.onpointerup = cv.onpointercancel = () => { held = null; };
const size = new ResizeObserver(() => { const w = cv.parentElement.clientWidth, h = cv.parentElement.clientHeight; renderer.setPixelRatio(Math.min(2, devicePixelRatio)); renderer.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); dirty = true; });
size.observe(cv.parentElement);
if (matchMedia('(prefers-reduced-motion:reduce)').matches) spin = false;
const t0 = performance.now(); let then = t0;
function tick(now) {
  if (spin && D) { yaw += Math.cos((now - t0) / 2600) * (now - then) * .00022; dirty = true; }
  then = now;
  if (dirty) { const far = 6.6 * Math.max(1, .72 / cam.aspect); cam.position.set(far * Math.cos(tilt), 1.12 + far * Math.sin(tilt), 0); cam.lookAt(0, .96, 0); bot.rotation.y = yaw; renderer.render(scene, cam); dirty = false; }
  requestAnimationFrame(tick);
}
const sheetTex = new T.TextureLoader().load('sheet.png', () => { dirty = true; });
sheetTex.flipY = false; sheetTex.anisotropy = 8;
fetch('parts.json').then((r) => r.json()).then((d) => { D = d; start(); requestAnimationFrame(tick); }).catch((e) => { $('wait').textContent = 'The parts did not load. Reload the page to try again.'; console.error(e); });
}
