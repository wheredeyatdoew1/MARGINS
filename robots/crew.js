// Draws a pilot (pilot.js) with a live face (face.js): standing in the light, or in the dark of the cockpit.
(function () {
const T = THREE, P = window.Pilot, F = window.PilotFace, SIZE = 512, HALF = .235; // the face's picture covers this far to each side of its middle
const smooth = (net, steps) => { for (let i = 0; i < steps; i++) net = P.subdivide(net); return net; };
function geometry(net) {
  const pos = [], idx = []; for (const p of net.pts) pos.push(...p); for (const f of net.faces) for (let i = 1; i < f.length - 1; i++) idx.push(f[0], f[i], f[i + 1]);
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals(); return g;
}
const VERT = `varying vec3 vp, vn, wn, wq;
#include <common>
#include <shadowmap_pars_vertex>
void main(){ vp = position; vn = normal;
#include <beginnormal_vertex>
#include <defaultnormal_vertex>
#include <begin_vertex>
#include <project_vertex>
#include <worldpos_vertex>
#include <shadowmap_vertex>
wn = normalize(mat3(modelMatrix) * normal); wq = (modelMatrix * vec4(position, 1.)).xyz; }`;
const FRAG = `
#include <common>
#include <packing>
#include <lights_pars_begin>
#include <shadowmap_pars_fragment>
#include <shadowmask_pars_fragment>
varying vec3 vp, vn, wn, wq; uniform vec3 sunDir, base, B, C, rim, glow; uniform sampler2D face, logos; uniform float role, cell, night, soft, wide;
vec3 badge(vec3 c, vec2 u, float on){ if (min(u.x, u.y) < 0. || max(u.x, u.y) > 1.) return c; vec4 l = textureGrad(logos, (vec2(mod(cell, 8.), floor(cell / 8.)) + clamp(u, .01, .99)) / 8., dFdx(u) / 8., dFdy(u) / 8.); return mix(c, l.rgb, l.a * on); }
void main(){ vec3 n = normalize(wn), c = base, m = normalize(vn);
  float fr = step(0., vp.x) * step(abs(vp.z), wide); // prints stay on the front of the body, off the arms
  if (role > 4.5) { vec2 u = vec2(.5 + vp.z / .15, .5 - (vp.y - .80) / .15); c = badge(c, u, fr); } // big on the chest
  else if (role > 3.5) { float line = vp.z * .42 + vp.y - .845; float b = step(line, 0.) * step(abs(vp.z), wide); c = mix(c, B, b); c = mix(c, C, step(abs(line), .008) * step(abs(vp.z), wide)); c = badge(c, vec2(.5 + (vp.z + .070) / .062, .5 - (vp.y - .915) / .062), fr); }
  else if (role > 2.5) { c = mix(c, B, step(abs(vp.y - .815), .022)); c = mix(c, C, step(abs(vp.y - .772), .011)); }
  else if (role > 1.5) c = badge(c, vec2(.5 + (vp.z + .118) / .050, .5 - (vp.y - .862) / .050), fr);
  else if (role > .5) { vec2 u = vec2(.5 + vp.z / ${(2 * HALF).toFixed(3)}, .5 + (vp.y - ${(P.CY - .045).toFixed(4)}) / ${(2 * HALF).toFixed(3)}); vec4 f = texture2D(face, u); c = mix(c, f.rgb / max(f.a, .001), f.a * step(.12, m.x)); }
  if (night < .5) { float s = smoothstep(.0, .06 + soft, dot(n, sunDir)) * smoothstep(.35, .65, getShadowMask()), up = step(.62, n.y);
    c = mix(mix(c * vec3(.80, .69, .78), vec3(.29, .227, .431), .12), mix(c, vec3(1.), .18 * up), s); }
  else { vec3 e = normalize(cameraPosition - wq); float key = smoothstep(.30, .36, dot(n, normalize(vec3(.62, -.06, -.78)))), edge = smoothstep(.40, .47, 1. - max(0., dot(n, e))) * smoothstep(.05, .15, dot(n, normalize(vec3(-.55, .55, .75))));
    c = mix(c * vec3(.44, .39, .60) + vec3(.02, .015, .05), c * glow, key); c = mix(c, rim, edge * .85); }
  gl_FragColor = vec4(c, 1.); }`;
const inkOf = (w) => new T.ShaderMaterial({ side: T.BackSide, vertexShader: `void main(){ vec4 a = projectionMatrix * modelViewMatrix * vec4(position, 1.); vec3 n = normalize(normalMatrix * normal); a.xy += normalize(n.xy + 1e-5) * vec2(projectionMatrix[0][0], projectionMatrix[1][1]) * ${w} * min(1., length(n.xy) * 2.); a.z += .0006 * a.w; gl_Position = a; }`, fragmentShader: 'void main(){ gl_FragColor = vec4(.09, .06, .14, 1.); }' });

/** A pilot as a group: `userData.head` turns on the neck, `userData.draw(face)` redraws the face. */
window.crew = function (spec, kit, cell, logos, pose, sunDir) {
  const night = pose === 'sit', all = new T.Group(), head = new T.Group(), canvas = document.createElement('canvas'), tex = new T.CanvasTexture(canvas), ink = inkOf(night ? '.0030' : '.0052');
  canvas.width = canvas.height = SIZE; tex.anisotropy = 4; tex.premultiplyAlpha = true; head.position.set(...P.NECK); all.add(head);
  const col = (h) => new T.Color(h), tint = P.TINT[spec.tint], PRINT = { face: 1, badge: 2, stripe: 3, block: 4, chest: 5 };
  // One mesh for each colour and print, on the head and on the body.
  const by = {}; for (const p of P.build(spec, pose)) { const q = (by[[p.on, p.role, p.paint?.style]] ||= { p, list: [] }); q.list.push(geometry(smooth(p.net, p.steps))); }
  for (const { p: { on, role, paint }, list } of Object.values(by)) {
    const g = join(list), style = paint?.style;
    const mat = new T.ShaderMaterial({ lights: true, vertexShader: VERT, fragmentShader: FRAG, uniforms: T.UniformsUtils.merge([T.UniformsLib.lights, { sunDir: { value: sunDir || new T.Vector3(1, 0, 0) }, base: { value: col(P.colour(role, kit, spec)) }, B: { value: col(kit.b) }, C: { value: col(kit.c) }, rim: { value: col(kit.a).lerp(col('#ffffff'), .35) }, glow: { value: col('#e6fff6') }, role: { value: PRINT[style] || 0 }, wide: { value: paint?.wide || 0 }, cell: { value: 10 + cell }, night: { value: night ? 1 : 0 }, soft: { value: style === 'face' ? .02 : 0 } }]) });
    mat.uniforms.face = { value: tex }; mat.uniforms.logos = { value: logos };
    const m = new T.Mesh(g, mat); m.castShadow = role !== 'gear'; m.receiveShadow = true; const o = on === 'head' ? head : all;
    const at = new T.Group(); if (on === 'head') at.position.set(...P.NECK.map((v) => -v)); at.add(m); if (style !== 'nose') at.add(new T.Mesh(g, ink)); o.add(at);
  }
  const [iris, irisLow] = P.EYE[spec.eye], w = spec.body === 'woman', brow = '#' + col(tint).lerp(col('#1c1428'), .38).getHexString(), c = canvas.getContext('2d');
  all.userData = { head, draw(p) {
    c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, SIZE, SIZE); const k = SIZE / 2 / HALF * P.UNIT; c.setTransform(k, 0, 0, -k, SIZE / 2, SIZE / 2 - (P.EYES - P.CY + .045) * SIZE / 2 / HALF);
    c.lineCap = c.lineJoin = 'round'; F.eyes(c, p, { iris, irisLow, brow, lash: w, eyeH: w ? .325 : .295, browW: w ? .056 : .084 }); F.nose(c); c.translate(0, -P.MOUTH); F.mouth(c, p); tex.needsUpdate = true;
  }, free() { all.traverse((m) => { m.geometry?.dispose(); m.material?.dispose?.(); }); tex.dispose(); } };
  return all;
};
// The cockpit: a dark room, the pilot close up, looking up into a camera above the screens.
const box = (x, y, z, w, h, d, c) => { const m = new T.Mesh(new T.BoxGeometry(w, h, d), new T.MeshBasicMaterial({ color: c })); m.position.set(x, y, z); return m; };
window.cockpit = function (canvas) {
  const r = new T.WebGLRenderer({ canvas, antialias: true }), scene = new T.Scene(), cam = new T.PerspectiveCamera(35, 1, .1, 9), room = new T.Group(); r.outputColorSpace = T.LinearSRGBColorSpace;
  scene.background = new T.Color('#0b0912'); scene.add(room);
  let who = null, now = { ...F.REST }, want = F.face('calm'), name = 'calm', jolt = 0, alarm = 0, blink = 2, kit, lamps = [], shut = 0, texs;
  function furnish() {
    room.traverse((m) => { m.geometry?.dispose(); m.material?.dispose?.(); }); room.clear(); lamps = [];
    room.add(box(-.42, 1.26, 0, .10, .50, .46, '#1b1728'), box(-.40, 1.26, .20, .10, .40, .05, '#262038'), box(-.40, 1.26, -.20, .10, .40, .05, '#262038'), box(-.42, .82, 0, .12, .52, .62, '#15121f'));
    for (const s of [1, -1]) {
      room.add(box(-.9, 1.2, s * .62, .05, 2.4, .05, '#181425'), box(-.30, .80, s * .52, 1.5, .07, .16, '#1d192b'), box(-.9, 1.60, s * .30, .05, .04, .7, '#181425'));
      for (let i = 0; i < 5; i++) { const l = box(-.46 + i * .16, .84, s * (.50 + .05 * (i % 2)), .05, .014, .035, i % 3 ? '#4d4668' : kit.a); room.add(l); lamps.push(l); }
      for (let i = 0; i < 4; i++) { const l = box(-.86, 1.05 + i * .13, s * .62, .02, .05, .022, i === 2 ? kit.c : '#3b3553'); room.add(l); lamps.push(l); }
      const st = box(.205, .69, s * .165, .04, .13, .04, '#2a2540'); st.rotation.z = -.2; room.add(st);
    }
  }
  return {
    get name() { return name; },
    set(spec, k, cell, logos) { kit = k; if (who) { scene.remove(who); who.userData.free(); } who = crew(spec, k, cell, logos, 'sit'); scene.add(who); furnish(); now = { ...want }; },
    show(n, slot) { if (n !== name || slot === 'hit') jolt = slot === 'hit' ? 1 : .25; name = n; want = F.face(n); alarm = slot === 'hit' ? 1 : slot === 'danger' ? .6 : 0; },
    tick(t, dt, still) { // seconds
      if (!who) return; const k = still ? 1 : 1 - Math.exp(-dt * 16); now = F.mix(now, want, k); jolt *= still ? 0 : Math.exp(-dt * 4.5);
      if (t > blink) blink = t + 2.4 + 2.6 * Math.random(); shut = !still && blink - t < 0 ? 0 : (!still && t % 3.7 < .11 ? 1 : 0);
      who.userData.draw(shut && now.top > .3 && now.squeeze < .5 && now.spiral < .5 ? { ...now, top: .1, arc: 0 } : now);
      const q = still ? 0 : 1, tr = now.shake * q * .8, h = who.userData.head, d = Math.PI / 180;
      h.rotation.set(d * (now.roll + 1.2 * q * Math.sin(t * .9) + tr * Math.sin(t * 47) + jolt * 9 * Math.sin(t * 26)), d * (12 - now.turn + 1.5 * q * Math.sin(t * .6)), d * (17 - now.nod + 1.0 * q * Math.sin(t * 1.5) + tr * Math.sin(t * 39)), 'YZX');
      who.position.y = .004 * q * Math.sin(t * 1.9) - .02 * jolt; who.rotation.x = d * (now.roll * .25 + jolt * 3 * Math.sin(t * 21));
      const a = alarm * (still ? 1 : .6 + .4 * Math.sin(t * 9));
      who.traverse((m) => { const u = m.material?.uniforms; if (u?.glow) u.glow.value.setRGB(.95 + .05 * a, 1. - .20 * a, .96 - .20 * a); });
      lamps.forEach((l, i) => { l.visible = still || Math.sin(t * (1 + i % 4) + i * 2.1) > -.75; });
      cam.position.set(1.02 + jolt * .02 * Math.sin(t * 31), 1.60 + jolt * .03 * Math.sin(t * 37), -.27); cam.lookAt(0, 1.20, -.01); r.render(scene, cam);
    },
    size(w, h) { r.setPixelRatio(Math.min(2, devicePixelRatio)); r.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); },
  };
};
function join(list) { // several meshes as one
  const pos = [], nor = [], idx = []; for (const g of list) { const o = pos.length / 3; for (const v of g.attributes.position.array) pos.push(v); for (const v of g.attributes.normal.array) nor.push(v); for (const i of g.index.array) idx.push(i + o); }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.Float32BufferAttribute(pos, 3)); g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3)); g.setIndex(idx); return g;
}
})();
