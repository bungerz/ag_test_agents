// What things look like. Nature's things have a form by what they are good for; what people make looks
// like what it was made of, so a thing with a long history shows it.
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { hash, rand } from './names.js';
import { sunUniforms } from './land.js';

export const thingMaterial = new THREE.MeshStandardMaterial({ vertexColors: true, flatShading: true, roughness: 0.75 });
thingMaterial.onBeforeCompile = (s) => {
  s.uniforms.uNight = sunUniforms.uNight;
  s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nattribute float glow; varying float vGlow;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvGlow = glow;');
  s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying float vGlow; uniform float uNight;')
    .replace('#include <emissivemap_fragment>', '#include <emissivemap_fragment>\ntotalEmissiveRadiance += vColor.rgb * vGlow * (.22 + .62 * uNight);');
};

function paint(g, color, glow = 0, jitter = 0.05) {
  g = g.index ? g.toNonIndexed() : g;
  const c = new THREE.Color(color), n = g.attributes.position.count, all = new Float32Array(n * 3), d = new THREE.Color();
  for (let i = 0; i < n; i += 3) { d.copy(c).offsetHSL(0, 0, (rand(i, n + 7) - 0.5) * jitter * 2); for (let k = 0; k < 3; k++) d.toArray(all, (i + k) * 3); }
  g.setAttribute('color', new THREE.BufferAttribute(all, 3));
  g.setAttribute('glow', new THREE.BufferAttribute(new Float32Array(n).fill(glow), 1));
  g.deleteAttribute('uv');
  return g;
}
const ball = (r, d = 1) => new THREE.IcosahedronGeometry(r, d);
const rod = (a, b, h, n = 7) => new THREE.CylinderGeometry(a, b, h, n);

export function colorOf(kind) {
  const l = kind.look;
  return new THREE.Color().setHSL((l[0] * 0.37 + l[3] * 0.61 + l[5] * 0.23 + l[6] * 0.41) % 1, 0.45 + 0.35 * l[1], 0.4 + 0.15 * l[2]);
}

/** One of nature's things, about one unit in size, standing on the ground. */
function natural(k, kind) {
  const c = colorOf(kind), out = [], R = (i) => rand(k * 50 + i, Math.round(kind.look[0] * 9999));
  const add = (g, color, glow, j) => out.push(paint(g, color, glow, j));
  if (k === 0) {
    for (let i = 0; i < 4; i++) add(ball(0.34 - 0.03 * i).translate(0.24 * Math.cos(i * 1.7), 0.3 + 0.1 * (i % 2), 0.24 * Math.sin(i * 1.7)), '#3f7a3c', 0, 0.06);
    for (let i = 0; i < 11; i++) { const t = i * 2.4, y = 0.2 + 0.5 * R(i); add(ball(0.095, 0).translate(0.47 * Math.cos(t), y, 0.47 * Math.sin(t)), c, 0.25); }
  } else if (k === 1) {
    add(ball(0.42, 1).scale(1, 0.82, 1).translate(0, 0.34, 0), c.clone().lerp(new THREE.Color('#7a5232'), 0.6));
    add(new THREE.TorusGeometry(0.42, 0.06, 5, 12).rotateX(Math.PI / 2).translate(0, 0.36, 0), '#4d3320');
    add(rod(0.03, 0.1, 0.22, 5).translate(0, 0.76, 0), '#4d3320');
  } else if (k === 2) {
    for (let i = 0; i < 8; i++) { const t = (i * Math.PI) / 4; add(ball(0.5, 1).scale(0.62, 1, 0.62).translate(0.33 * Math.cos(t), 0.5, 0.33 * Math.sin(t)), i % 2 ? c : c.clone().offsetHSL(0.02, 0, 0.07)); }
    add(rod(0.06, 0.12, 0.42, 6).rotateZ(0.3).translate(-0.05, 1.12, 0), '#5f7a3a');
    add(new THREE.ConeGeometry(0.2, 0.5, 4).scale(1, 1, 0.25).rotateZ(1.9).translate(0.28, 1.1, 0), '#6c9a45');
  } else if (k === 3) {
    for (const [x, z, s] of [[0, 0, 1], [0.3, 0.14, 0.62], [-0.22, 0.24, 0.7]]) {
      add(rod(0.07 * s, 0.1 * s, 0.5 * s, 6).translate(x, 0.25 * s, z), '#efe6d2');
      add(new THREE.SphereGeometry(0.3 * s, 8, 4, 0, Math.PI * 2, 0, Math.PI / 2).translate(x, 0.46 * s, z), c, 0.3);
    }
  } else if (k === 4) {
    for (let i = 0; i < 5; i++) add(rod(0.05, 0.065, 1.15, 5).rotateZ(Math.PI / 2 + (R(i) - 0.5) * 0.35).rotateY((R(i + 9) - 0.5) * 0.7).translate(0, 0.08 + 0.085 * i * (i > 2 ? 0.7 : 0.5), (i % 3) * 0.13 - 0.13), c.clone().lerp(new THREE.Color('#8c6a48'), 0.65));
  } else if (k === 5) {
    add(ball(0.4, 0).scale(1, 0.72, 0.85).rotateY(1).translate(0, 0.26, 0), c.clone().lerp(new THREE.Color('#8f9398'), 0.65));
    add(ball(0.2, 0).translate(0.38, 0.13, 0.12), c.clone().lerp(new THREE.Color('#8f9398'), 0.75));
  } else if (k === 6) {
    add(ball(0.26, 1).scale(1.25, 0.8, 0.9).translate(0, 0.22, 0), c.clone().lerp(new THREE.Color('#f5deb0'), 0.6), 0.15);
  } else {
    add(new THREE.CylinderGeometry(0.5, 0.5, 0.34, 7, 1, false, 0, 2).translate(-0.18, 0.18, -0.18), c.clone().lerp(new THREE.Color('#ffb25c'), 0.5), 0.25);
    add(new THREE.CylinderGeometry(0.56, 0.56, 0.3, 7, 1, false, 0, 2).translate(-0.2, 0.16, -0.2), c.clone().offsetHSL(0, 0, -0.1));
  }
  return mergeGeometries(out);
}

const naturals = new Map();
function natureOf(k, kinds) {
  if (!naturals.has(k)) naturals.set(k, natural(k, kinds[k]));
  return naturals.get(k).clone();
}
export const forgetShapes = () => { naturals.forEach((g) => g.dispose()); naturals.clear(); };

/** The whole form of a kind, and how large it stands in the land. */
export function shapeOf(k, history) {
  const { kinds } = history, kind = kinds[k];
  if (k < 8) return { geo: natureOf(k, kinds), size: k === 2 ? 2.2 : 1, hand: k === 2 ? 1 : 0.62 };
  if (kind.inside >= 0) {
    // Begun, but it takes several to finish: the thing to be, grey, in a frame of poles.
    const core = shapeOf(kind.inside, history), h = kind.firm && kinds[kind.inside].firm ? 2.2 : 1.1;
    core.geo.computeBoundingBox();
    const tall = Math.max(0.6, core.geo.boundingBox.max.y), c = core.geo.attributes.color, grey = new THREE.Color('#a39a8d'), v = new THREE.Color();
    for (let i = 0; i < c.count; i++) { v.fromBufferAttribute(c, i).lerp(grey, 0.75); c.setXYZ(i, v.r, v.g, v.b); }
    core.geo.attributes.glow.array.fill(0);
    core.geo.scale(h / tall, h / tall, h / tall);
    const poles = [];
    for (let i = 0; i < 4; i++) { const t = Math.PI / 4 + (i * Math.PI) / 2, x = 0.95 * Math.cos(t), z = 0.95 * Math.sin(t); poles.push(paint(rod(0.05, 0.06, h + 0.7, 5).translate(x, (h + 0.7) / 2, z), '#b38a5a')); }
    for (const y of [0.55, h + 0.25]) for (let i = 0; i < 4; i++) poles.push(paint(rod(0.035, 0.035, 1.4, 4).rotateZ(Math.PI / 2).rotateY((i * Math.PI) / 2).translate(0.67 * Math.cos((i * Math.PI) / 2 + Math.PI / 2), y, 0.67 * Math.sin((i * Math.PI) / 2 + Math.PI / 2)), '#c79b66'));
    return { geo: mergeGeometries([core.geo, ...poles]), size: 1.25, hand: 0.6 };
  }
  const parts = history.leaves(k, 6), own = colorOf(kind), out = [], R = (i) => rand(k * 31 + i, hash(history.seed, 4)), put = (g, c, glow, j) => out.push(paint(g, c, glow, j));
  const piece = (leaf, s, x, y, z, turn) => { const g = natureOf(leaf, kinds); g.scale(s, s, s).rotateY(turn).translate(x, y, z); out.push(g); };
  const better = Math.min(1, Math.max(0, kind.help / 2.2)), glow = 0.25 + 1.1 * better + Math.min(0.9, kind.steps * 0.07), rich = Math.min(1, kind.steps / 14);
  if (!kind.firm) {
    // Held together by a band in its own colour.
    parts.slice(0, 5).forEach((leaf, i, all) => {
      const t = (i / Math.max(1, all.length - 1)) * Math.PI * 2, r = i === 0 ? 0 : 0.27;
      piece(leaf, i === 0 ? 0.72 : 0.5, r * Math.cos(t), i === 0 ? 0.02 : 0.2 + 0.08 * (i % 3), r * Math.sin(t), t + R(i));
    });
    put(new THREE.TorusGeometry(0.33, 0.055, 5, 14).rotateX(Math.PI / 2 + (R(7) - 0.5) * 0.6).translate(0, 0.34, 0), own, glow);
    if (kind.steps > 2) put(new THREE.TorusGeometry(0.28, 0.04, 5, 14).rotateX(Math.PI / 2 + (R(8) - 0.5) * 1.2).translate(0, 0.46, 0), own.clone().offsetHSL(0.08, 0, 0.1), glow);
    if (better > 0.25) put(new THREE.OctahedronGeometry(0.11 + 0.1 * better, 0).translate(0, 0.84, 0), own.clone().offsetHSL(0, 0.1, 0.15), glow * 1.5);
    return { geo: mergeGeometries(out), size: 0.95 + 0.25 * rich, hand: 0.72 };
  }
  // It stays where it is: a built thing on a footing of stones, taller the longer its history.
  const stone = new THREE.Color('#a39d92').lerp(own, 0.16), wood = new THREE.Color('#9a7350').lerp(own, 0.18), tall = 1.1 + 1.5 * rich, form = Math.floor(R(1) * 5);
  for (let i = 0; i < 9; i++) { const t = (i * Math.PI * 2) / 9; put(ball(0.2 + 0.08 * R(i + 20), 0).scale(1, 0.7, 1).translate(0.95 * Math.cos(t), 0.08, 0.95 * Math.sin(t)), stone, 0, 0.08); }
  put(rod(0.92, 1, 0.16, 9).translate(0, 0.06, 0), stone.clone().offsetHSL(0, 0, -0.06));
  let top = tall;
  if (form === 0) { // a heap of flat stones
    const n = 3 + Math.round(3 * rich);
    for (let i = 0; i < n; i++) put(rod(0.62 - 0.4 * (i / n), 0.68 - 0.4 * (i / n), (tall / n) * 0.94, 7).rotateY(i).translate((R(i) - 0.5) * 0.12, 0.14 + (i + 0.5) * (tall / n), (R(i + 3) - 0.5) * 0.12), i % 2 ? stone : stone.clone().lerp(own, 0.3));
    top += 0.14;
  } else if (form === 1) { // a table on legs
    for (let i = 0; i < 4; i++) { const t = Math.PI / 4 + (i * Math.PI) / 2; put(rod(0.07, 0.1, tall * 0.7, 5).translate(0.6 * Math.cos(t), tall * 0.35 + 0.1, 0.6 * Math.sin(t)), wood); }
    top = tall * 0.7 + 0.24;
    put(new THREE.BoxGeometry(1.45, 0.14, 1.1).translate(0, top - 0.06, 0), wood.clone().offsetHSL(0, 0, 0.06));
  } else if (form === 2) { // two posts and a beam
    for (const x of [-0.62, 0.62]) put(rod(0.11, 0.15, tall, 6).translate(x, tall / 2 + 0.1, 0), stone);
    put(new THREE.BoxGeometry(1.75, 0.2, 0.38).translate(0, tall + 0.16, 0), wood);
    put(rod(0.34, 0.42, 0.42, 7).translate(0, 0.3, 0), stone.clone().lerp(own, 0.35));
    top = 0.52;
    put(new THREE.OctahedronGeometry(0.17 + 0.1 * better, 0).translate(0, tall - 0.28, 0), own.clone().offsetHSL(0, 0.1, 0.16), glow * 1.6);
  } else if (form === 3) { // a roof on posts
    for (let i = 0; i < 5; i++) { const t = (i * Math.PI * 2) / 5; put(rod(0.06, 0.08, tall * 0.8, 5).translate(0.75 * Math.cos(t), tall * 0.4 + 0.1, 0.75 * Math.sin(t)), wood); }
    put(new THREE.ConeGeometry(1.15, tall * 0.55, 7).translate(0, tall * 0.8 + 0.1 + tall * 0.27, 0), own.clone().lerp(new THREE.Color('#b08d57'), 0.35), 0, 0.07);
    top = 0.14;
  } else { // a bowl-shaped hearth
    put(new THREE.CylinderGeometry(0.72, 0.46, tall * 0.5, 9, 1, true).translate(0, tall * 0.25 + 0.14, 0), stone.clone().lerp(own, 0.2));
    put(new THREE.TorusGeometry(0.72, 0.1, 5, 12).rotateX(Math.PI / 2).translate(0, tall * 0.5 + 0.14, 0), stone);
    put(rod(0.6, 0.6, 0.06, 9).translate(0, tall * 0.5 + 0.02, 0), own.clone().offsetHSL(0, 0.15, 0.12), glow * 1.6);
    top = tall * 0.5 + 0.06;
  }
  parts.slice(0, 4).forEach((leaf, i) => { const t = i * 2.1 + R(i + 30), r = form === 0 ? 0.08 : 0.3; piece(leaf, 0.5, r * Math.cos(t), top, r * Math.sin(t), t); });
  put(new THREE.TorusGeometry(0.98, 0.045, 5, 20).rotateX(Math.PI / 2).translate(0, 0.17, 0), own, glow * 0.45);
  return { geo: mergeGeometries(out), size: 1.1 + 0.42 * rich, hand: 0.5 };
}
