// Puts a robot together from parts.json (tools/gen_robots.py writes it) and paints it as the game does.
{
const $ = (id) => document.getElementById(id), T = THREE, V = (a) => new T.Vector3(...a), R = Math.SQRT1_2;
const LINES = { slab: 'Slab', stock: 'Stock', curve: 'Curve', blade: 'Blade' };
const HEADS = { ram: 'Ram', cage: 'Cage', drum: 'Drum', crest: 'Crest', hare: 'Hare', swept: 'Swept', block: 'Block', visor: 'Visor' };
const SLOTS = { head: 'Head', core: 'Chest', shoulders: 'Shoulders', arms: 'Arms', hips: 'Hips', legs: 'Legs', feet: 'Feet' };
const POSE = { proud: 'Stand', sprint: 'Sprint', set: 'Stance', reach: 'Catch', throw: 'Throw' };
const BIG = { slab: .25, stock: .205, blade: .15, curve: .15 }, LOW = { slab: .06, stock: .064, blade: .066, curve: .06 };
const SHO = { slab: [.17, -.105, 0], stock: [.128, -.07, 0], blade: [.084, -.01, -.03], curve: [.068, .006, 0] };
const LOGO = { ram: [.17, -.04, .085], cage: [.178, -.036, .105], drum: [.15, -.02, .001], crest: [.15, -.03, .085], hare: [.156, -.055, .06], swept: [.15, -.03, .075], block: [.14, -.03, .078], visor: [.15, -.03, .07] };
let D, S = { spec: { head: 'ram', core: 'stock', shoulders: 'slab', arms: 'stock', hips: 'stock', legs: 'stock', feet: 'stock' }, club: 0, away: false, num: 7, pose: 'proud', hits: false,
  tab: 'robot', pilot: { body: 'woman', build: 'regular', face: 'heart', hair: 'tail', lash: 'flick', nose: 'button', stache: 'none', wear: 'none', gloves: 'on', blush: 'none', freckles: 'none', shadow: 'none', lips: 'none', mark: 'none', skin: 1, tint: 2, eye: 1 }, mood: 'COOL', own: {} };
const TABS = { robot: 'Robot', pilot: 'Pilot', minds: 'Expressions' }, MOODS = { COOL: 'Cool', GRITTY: 'Gritty', SHOWY: 'Showy', HOT: 'Hot' }, P = window.Pilot, F = window.PilotFace;
const LOOKS = { body: ['Body', P.BODIES], build: ['Build', P.BUILDS], face: ['Face', P.FACE], hair: ['Hair', P.HAIR], lash: ['Lashes', P.LASH], nose: ['Nose', P.NOSE], stache: ['Moustache', P.STACHE], wear: ['Glasses', P.EYEWEAR], gloves: ['Gloves', P.GLOVES], blush: ['Blush', F.BLUSH], freckles: ['Freckles', F.FRECKLES], shadow: ['Eyeshadow', F.SHADOW], lips: ['Lipstick', F.LIPS], mark: ['Face mark', F.MARK] }, DYES = { skin: ['Skin', P.SKIN], tint: ['Hair colour', P.TINT], eye: ['Eyes', P.EYE] };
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
uniform sampler2D tex; uniform vec3 A, B, C, num, edge, frame, metal, glass, sole; uniform vec4 J; // shoulder y, z, waist, neck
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
  if (role > .5) c = role < 1.5 ? frame : role < 2.5 ? metal : role < 3.5 ? mix(glass, vec3(1.), .34 * step(fract((p.y + .9 * p.z * sg) / .21 + .1), .16)) : role < 4.5 ? mix(B, C, lb) : sole;
  bool shiny = role > 2.5 && role < 3.5; float up = shiny ? 0. : step(.55, m.y);
  vec3 lit = mix(mix(c, vec3(1.), .26 * up), vec3(.29, .227, .431), .3 * step(m.y, -.45));
  vec3 shade = shiny ? c : mix(c * .62, vec3(.29, .227, .431), .3) + .04 * up;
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
  bot.traverse((m) => m.geometry?.dispose()); bot.clear(); limbs = {};
  const J = joints(S.spec), club = D.clubs[S.club], c = S.away ? club.away : club.home, col = (h) => ({ value: new T.Color(h) }), n = Math.max(0, Math.min(99, S.num | 0));
  const sp = S.spec, lg = LOGO[sp.head], sh = J.knee - J.ankle;
  const mat = new T.ShaderMaterial({ lights: true, vertexShader: VERT, fragmentShader: paintCode(club.livery), uniforms: uniforms({ A: col(c.a), B: col(c.b), C: col(c.c), num: col(c.num), edge: col(c.edge), frame: col(c.frame), metal: col(c.metal), glass: col(c.glass), sole: col(c.sole),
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
    const at = new T.Group(); limbs[bone] = at;
    const m = new T.Mesh(geo, mat); m.castShadow = m.receiveShadow = true; at.add(m, new T.Mesh(geo, inkMat));
    if (S.hits) for (const box of Object.values(boxes)) {
      if (box.isEmpty()) continue;
      const size = box.getSize(V([0, 0, 0])), e = new T.BoxGeometry(size.x, size.y, size.z), h = new T.Group();
      h.add(new T.Mesh(e, new T.MeshBasicMaterial({ color: '#ffe14d', transparent: true, opacity: .22, depthTest: false })), new T.LineSegments(new T.EdgesGeometry(e), new T.LineBasicMaterial({ color: '#17131f', depthTest: false })));
      h.children.forEach((x) => { x.position.copy(box.getCenter(V([0, 0, 0]))); x.renderOrder = 5; }); h.quaternion.copy(a45).invert(); at.add(h);
    }
    bot.add(at);
  }
  frame.J = J; place(S.pose);
  dirty = true;
}
// The robot in a pose, or part of the way from the turns it has to a new one's.
let limbs = {}, frame = { J: null, G: null, from: null, to: null, k: 1, y: 0, y0: 0, y1: 0 };
function place(name, ease) {
  const { G, P } = posed(frame.J, name); frame.to = G; frame.y1 = P.pelvis.y; frame.from = ease && frame.G ? frame.G : null; frame.y0 = frame.y; frame.k = frame.from ? 0 : 1; stand();
}
function stand() {
  const { J, from, to } = frame, k = frame.k * frame.k * (3 - 2 * frame.k), G = {}, P = {}; frame.y = from ? frame.y0 + (frame.y1 - frame.y0) * k : frame.y1;
  for (const b of Object.keys(J.at)) { G[b] = from ? from[b].clone().slerp(to[b], k) : to[b].clone(); const on = J.on[b]; P[b] = on ? V(J.at[b]).sub(V(J.at[on])).applyQuaternion(G[on]).add(P[on]) : V([0, frame.y, 0]); limbs[b]?.position.copy(P[b]); limbs[b]?.quaternion.copy(G[b]); }
  frame.G = G; dirty = true;
}

// ---- The pilot ----
const deck = window.cockpit($('pilot')), kitOf = () => (S.away ? D.clubs[S.club].away : D.clubs[S.club].home), stood = new T.Group(); scene.add(stood);
let mine, look = '', slot = 'waiting', until = 0, trait = ['SPEED', 88, .35], play = null;
const faceFor = (id) => S.own[id] || mine.sets[S.mood][id];
/** What the game does: it calls a slot. A lower one can't push out a higher one that is still showing. */
function call(id, hold) {
  const s = mine.slots.find((x) => x.id === id), was = mine.slots.find((x) => x.id === slot), t = performance.now() / 1000;
  if (t < until && s.rank < was.rank) return;
  slot = id; until = hold === 0 || !s.hold ? 0 : t + (hold || s.hold); deck.show(faceFor(id), id); mark();
}
function mark() { document.querySelectorAll('#slotsets .slot').forEach((b) => b.classList.toggle('on', b.dataset.v === slot)); }
function dress() { // the pilot in the window, and the one standing in the light
  const key = JSON.stringify([S.pilot, S.club, S.away]), pose = S.tab === 'pilot' ? S.mood : '';
  if (key !== look) deck.set(S.pilot, kitOf(), S.club, sheetTex);
  if (key + pose !== look + (stood.userData.pose ?? '')) {
    stood.children.forEach((c) => c.userData.free()); stood.clear();
    if (pose) { const p = window.crew(S.pilot, kitOf(), S.club, sheetTex, pose, sun.position.clone().sub(sun.target.position).normalize()); stood.add(p); }
  }
  look = key; stood.userData.pose = pose; stood.children.forEach((c) => c.userData.draw(window.PilotFace.face(faceFor('waiting')))); bot.visible = !pose; deck.show(faceFor(slot), slot);
}
// A made-up play: when, the robot's pose, the slot that is called, and the trait on the tag (its name, how much, how shaky).
const PLAY = [[0, 'proud', 'waiting', ['AWARENESS', 71, .2]], [1.6, 'set', 'locked', ['AWARENESS', 74, .25]], [3.4, 'sprint', 'straining', ['SPEED', 88, .5]], [5.2, 'sprint', 'danger', ['STRENGTH', 63, .8]], [6.4, 'reach', 'good', ['HANDS', 92, .6]], [8.9, 'set', 'hit', ['STRENGTH', 48, 1]], [11, 'proud', 'riled', ['STRENGTH', 66, .7]], [13.2, 'proud', 'waiting', ['AWARENESS', 71, .2]]];
const TRAIT = { proud: PLAY[0][3], set: PLAY[1][3], sprint: PLAY[2][3], reach: PLAY[4][3], throw: ['ARM', 81, .4] };
function tag() { $('t-name').textContent = trait[0]; $('t-val').textContent = trait[1]; $('t-bar').style.width = trait[1] + '%'; }
function hud(t) { // the tag teeters by how shaky the trait is; a line ties it to the robot
  const a = still ? 0 : trait[2] * (5 * Math.sin(t * 2.3) + 3 * Math.sin(t * 3.7 + 1)); $('tag').style.transform = `rotate(${a.toFixed(2)}deg)`;
  $('cam').style.transform = still ? '' : `translateY(${(3 * Math.sin(t * 1.1)).toFixed(1)}px)`;
  const w = cv.clientWidth, h = cv.clientHeight, v = V([0, S.tab === 'pilot' ? .92 : (frame.J?.y || 1.3) - .12, 0]).project(cam), r = $('tag'), q = $('hud');
  $('tie').setAttribute('viewBox', `0 0 ${w} ${h}`);
  const at = [q.offsetLeft + r.offsetLeft + 8, q.offsetTop + r.offsetTop + r.offsetHeight - 4]; $('line').setAttribute('d', `M${at[0]} ${at[1]}L${(v.x * .5 + .5) * w} ${(.5 - v.y * .5) * h}`);
}

// ---- Controls ----
const press = (box, on) => box.querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', b.dataset.v === String(on)));
let range;
function show() {
  for (const k in SLOTS) press($('s-' + k), S.spec[k]);
  press($('poses'), S.pose); press($('tabs'), S.tab); press($('moods'), S.mood);
  for (const k in TABS) $('p-' + k).hidden = k !== S.tab;
  document.body.classList.toggle('alone', S.tab === 'pilot');
  for (const k in LOOKS) press($('l-' + k), S.pilot[k]); for (const k in DYES) press($('l-' + k), S.pilot[k]);
  for (const s of mine.slots) { $('e-' + s.id).value = faceFor(s.id); $('e-' + s.id).classList.toggle('own', !!S.own[s.id]); }
  $('reset').disabled = !Object.keys(S.own).length; $('reset').textContent = `Back to the ${MOODS[S.mood]} set`; $('poses').hidden = S.tab === 'pilot'; press($('clubs'), S.club); $('away').setAttribute('aria-pressed', S.away); $('hits').setAttribute('aria-pressed', S.hits); $('undo').disabled = !past.length;
  if (document.activeElement !== $('num')) $('num').value = S.num;
  const c = D.clubs[S.club]; $('bay').style.setProperty('--a', c.home.a);
  const m = measure(S.spec);
  for (const [k, f] of [['kg', (v) => Math.round(v) + ' kg'], ['tall', (v) => v.toFixed(2) + ' m'], ['wide', (v) => v.toFixed(2) + ' m'], ['reach', (v) => v.toFixed(2) + ' m']]) { const [lo, hi] = range[k]; $('b-' + k).style.width = 8 + 92 * (m[k] - lo) / (hi - lo) + '%'; $('v-' + k).textContent = f(m[k]); }
  build(); dress();
  try { localStorage.setItem('garage', JSON.stringify(S)); } catch { /* not kept */ }
}
function set(change) { past.push(JSON.stringify(S)); if (past.length > 60) past.shift(); change(S); show(); }
function start() {
  const cap = (t) => t[0].toUpperCase() + t.slice(1);
  const opts = (k, names) => Object.entries(names).map(([v, t]) => `<button data-v="${v}">${t}</button>`).join('');
  $('slots').innerHTML = Object.entries(SLOTS).map(([k, t]) => `<div class="row"><b>${t}</b><div class="opts" id="s-${k}">${opts(k, k === 'head' ? HEADS : LINES)}</div></div>`).join('');
  $('stats').innerHTML = [['kg', 'Weight'], ['tall', 'Height'], ['wide', 'Shoulders'], ['reach', 'Arm reach']].map(([k, t]) => `<div class="stat"><b>${t}</b><div><i id="b-${k}"></i></div><span id="v-${k}"></span></div>`).join('');
  $('poses').innerHTML = opts('', POSE);
  $('clubs').innerHTML = D.clubs.map((c, i) => `<button class="club" data-v="${i}"><i><s style="background:${c.home.a}"></s><s style="background:${c.home.b}"></s><s style="background:${c.home.c}"></s></i>${c.name.split(' ').pop()}</button>`).join('');
  $('tabs').innerHTML = opts('', TABS); $('moods').innerHTML = opts('', MOODS);
  $('looks').innerHTML = Object.entries(LOOKS).map(([k, [t, o]]) => `<div class="row"><b>${t}</b><div class="opts" id="l-${k}">${opts(k, o)}</div></div>`).join('') + Object.entries(DYES).map(([k, [t, o]]) => `<div class="row"><b>${t}</b><div class="dyes" id="l-${k}">${o.map((c, i) => `<button data-v="${i}" aria-label="${t} ${i + 1}" style="background:${c}"></button>`).join('')}</div></div>`).join('');
  const all16 = Object.keys(window.PilotFace.FACES).map((n) => `<option value="${n}">${cap(n)}</option>`).join('');
  $('slotsets').innerHTML = mine.slots.map((s) => `<div class="line"><button class="slot" data-v="${s.id}"><b>${s.name}</b><span>${s.when}</span></button><select id="e-${s.id}" aria-label="Expression for ${s.name}">${all16}</select></div>`).join('');
  const pick = (id, f) => { $(id).onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v !== undefined) f(v); }; };
  pick('tabs', (v) => { S.tab = v; if (v === 'pilot') halt(); show(); }); pick('moods', (v) => { set((s) => { s.mood = v; }); });
  for (const k in LOOKS) pick('l-' + k, (v) => set((s) => { s.pilot[k] = v; })); for (const k in DYES) pick('l-' + k, (v) => set((s) => { s.pilot[k] = +v; }));
  pick('slotsets', (v) => { halt(); until = 0; call(v, 3); });
  for (const s of mine.slots) $('e-' + s.id).onchange = (e) => { const v = e.target.value; set((o) => { if (v === mine.sets[o.mood][s.id]) delete o.own[s.id]; else o.own[s.id] = v; }); halt(); until = 0; call(s.id, 3); };
  $('reset').onclick = () => set((s) => { s.own = {}; });
  $('play').onclick = () => { if (play) { halt(); return; } if (S.tab === 'pilot') { S.tab = 'minds'; show(); } play = { t: performance.now() / 1000, i: 0 }; until = 0; $('play').textContent = 'Stop'; };
  for (const k in SLOTS) $('s-' + k).onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) set((s) => { s.spec[k] = v; }); };
  $('poses').onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) { halt(); set((s) => { s.pose = v; }); trait = TRAIT[v]; tag(); } };
  $('clubs').onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) set((s) => { s.club = +v; }); };
  $('away').onclick = () => set((s) => { s.away = !s.away; }); $('hits').onclick = () => set((s) => { s.hits = !s.hits; });
  $('num').oninput = (e) => { if (e.target.value !== '') set((s) => { s.num = Math.max(0, Math.min(99, +e.target.value | 0)); }); };
  $('undo').onclick = () => { if (past.length) { S = JSON.parse(past.pop()); show(); } };
  const any = (o) => { const k = Object.keys(o); return k[Math.floor(Math.random() * k.length)]; };
  $('mix').onclick = () => set((s) => { for (const k in SLOTS) s.spec[k] = any(k === 'head' ? HEADS : LINES); s.club = +any(D.clubs); s.num = Math.floor(Math.random() * 100);
    for (const k in LOOKS) s.pilot[k] = F[k.toUpperCase()] && Math.random() < .6 ? 'none' : any(LOOKS[k][1]); for (const k in DYES) s.pilot[k] = +any(DYES[k][1]); s.mood = any(MOODS); s.own = {}; });
  // What the bars run between: the least and the most any build can have.
  const all = []; for (const h in HEADS) for (const l in LINES) all.push(measure({ head: h, core: l, shoulders: l, arms: l, hips: l, legs: l, feet: l }));
  range = {}; for (const k of ['kg', 'tall', 'wide', 'reach']) range[k] = [Math.min(...all.map((m) => m[k])), Math.max(...all.map((m) => m[k]))];
  for (const c of Object.keys(LINES)) for (const s of Object.keys(LINES)) { const w = measure({ ...S.spec, core: c, shoulders: s }).wide; range.wide = [Math.min(range.wide[0], w), Math.max(range.wide[1], w)]; }
  try { const o = { ...S, ...JSON.parse(localStorage.getItem('garage')) }; o.pilot = { ...S.pilot, ...o.pilot }; if (o.spec.head === 'lens') o.spec.head = 'drum'; if (Object.keys(LOOKS).every((k) => LOOKS[k][1][o.pilot[k]]) && MOODS[o.mood] && TABS[o.tab] && Object.keys(SLOTS).every((k) => D.parts[k][o.spec[k]]) && D.clubs[o.club] && POSE[o.pose]) S = o; } catch { /* a fresh start */ }
  $('wait').remove(); $('hud').hidden = false; trait = TRAIT[S.pose]; tag(); show(); fit();
}
function halt() { if (!play) return; play = null; until = 0; $('play').textContent = 'Play a play'; place(S.pose, true); trait = TRAIT[S.pose]; tag(); }
let held = null;
const cv = $('view');
cv.onpointerdown = (e) => { held = [e.clientX, e.clientY]; spin = false; cv.setPointerCapture(e.pointerId); };
cv.onpointermove = (e) => { if (held) { yaw += (e.clientX - held[0]) * .01; tilt = Math.max(0, Math.min(.9, tilt + (e.clientY - held[1]) * .005)); held = [e.clientX, e.clientY]; dirty = true; } };
cv.onpointerup = cv.onpointercancel = () => { held = null; };
const fit = () => { const c = $('pilot'); if (c.clientWidth) deck.size(c.clientWidth, c.clientHeight); };
const size = new ResizeObserver(() => { fit(); const w = cv.parentElement.clientWidth, h = cv.parentElement.clientHeight; renderer.setPixelRatio(Math.min(2, devicePixelRatio)); renderer.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); dirty = true; });
size.observe(cv.parentElement);
const still = matchMedia('(prefers-reduced-motion:reduce)').matches; if (still) spin = false;
const t0 = performance.now(); let then = t0;
function tick(now) {
  if (spin && D) { yaw += Math.cos((now - t0) / 2600) * (now - then) * .00022; dirty = true; }
  const t = now / 1000, dt = Math.min(.1, (now - then) / 1000); then = now;
  if (play) while (play.i < PLAY.length && t - play.t >= PLAY[play.i][0]) { const [, pose, id, tr] = PLAY[play.i++]; place(pose, true); until = 0; call(id, 9); trait = tr; tag(); if (play.i === PLAY.length) { halt(); break; } }
  if (!play && until && t > until) { until = 0; call('waiting'); }
  if (frame.k < 1) { frame.k = still ? 1 : Math.min(1, frame.k + dt / .28); stand(); }
  if (dirty) { const p = S.tab === 'pilot', far = (p ? 5.3 : 6.6) * Math.max(1, .72 / cam.aspect), mid = p ? .82 : 1.03; cam.position.set(far * Math.cos(tilt), mid + .16 + far * Math.sin(tilt), 0); cam.lookAt(0, mid, 0); bot.rotation.y = stood.rotation.y = yaw; renderer.render(scene, cam); dirty = false; }
  if (D) { deck.tick(t, dt, still); hud(t); }
  requestAnimationFrame(tick);
}
const sheetTex = new T.TextureLoader().load('sheet.png', () => { dirty = true; });
sheetTex.flipY = false; sheetTex.anisotropy = 8;
Promise.all(['parts.json', 'minds.json'].map((f) => fetch(f).then((r) => r.json()))).then(([d, m]) => { D = d; mine = m; start(); requestAnimationFrame(tick); }).catch((e) => { $('wait').textContent = 'The parts did not load. Reload the page to try again.'; console.error(e); });
}
