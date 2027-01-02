// The look of the land: ground, sea, sky, trees. All scenery. In the world itself there are only six
// places in a ring; that there is a shore, grass and a sky is ours, and nobody living there sees it.
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { hash, rand } from './names.js';

export const RING = 37, CLEARING = 12, SIZE = 168;
export const placeAngle = (p) => (p * Math.PI) / 3;
export const placeAt = (p) => [RING * Math.cos(placeAngle(p)), RING * Math.sin(placeAngle(p))];
const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const mix = (a, b, t) => a + (b - a) * t;

/** Ground, sun-lit grass and leaves for six different places. Which goes where is drawn per world. */
const TINTS = [
  { ground: '#7fa650', deep: '#55803f', leaf: '#4f8a3c', leaf2: '#79a63f', tree: 'round', flower: '#fff3c4' },
  { ground: '#b9a04c', deep: '#94793a', leaf: '#d98a2b', leaf2: '#c2542b', tree: 'round', flower: '#f5d547' },
  { ground: '#6b9a6e', deep: '#3f6f5a', leaf: '#2f6a50', leaf2: '#3c7a58', tree: 'pine', flower: '#d8e8ff' },
  { ground: '#9a8fa8', deep: '#6d6284', leaf: '#5d6f4a', leaf2: '#7c8a52', tree: 'pine', flower: '#c87bd6' },
  { ground: '#cdb27c', deep: '#a98a58', leaf: '#8fa04e', leaf2: '#a7ac5a', tree: 'palm', flower: '#ff8f6b' },
  { ground: '#93b86a', deep: '#5f8f58', leaf: '#e79bb0', leaf2: '#f2bccb', tree: 'round', flower: '#ffd3df' },
];

function noiseOf(seed) {
  const at = (x, y) => rand(hash(x & 1023, y & 1023), seed);
  const one = (x, y) => {
    const i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j, s = u * u * (3 - 2 * u), t = v * v * (3 - 2 * v);
    return mix(mix(at(i, j), at(i + 1, j), s), mix(at(i, j + 1), at(i + 1, j + 1), s), t) * 2 - 1;
  };
  return (x, y) => 0.55 * one(x + 200, y + 200) + 0.3 * one(x * 2.1 + 440, y * 2.1 + 90) + 0.15 * one(x * 4.3 + 77, y * 4.3 + 310);
}

export const sunUniforms = {
  uSun: { value: new THREE.Vector3(0, 1, 0) }, uSunColor: { value: new THREE.Color() }, uTop: { value: new THREE.Color() },
  uLow: { value: new THREE.Color() }, uTime: { value: 0 }, uNight: { value: 0 },
};

export class Land {
  constructor(seed, quality) {
    this.seed = seed;
    this.group = new THREE.Group();
    const order = [0, 1, 2, 3, 4, 5].sort((a, b) => hash(a + 11, seed) - hash(b + 11, seed));
    this.tints = order.map((k) => TINTS[k]);
    this.levels = order.map((_, p) => 1.1 + 2.1 * rand(p + 40, seed));
    this.noise = noiseOf(seed);
    this.wearData = new Uint8Array(512 * 512);
    this.wear = new THREE.DataTexture(this.wearData, 512, 512, THREE.RedFormat, THREE.UnsignedByteType);
    this.wear.minFilter = this.wear.magFilter = THREE.LinearFilter;
    this.wear.needsUpdate = true;
    this.ground();
    this.sea();
    this.sky();
    this.plants(quality);
  }

  /** How much each place counts at an angle: smooth from one to the next. */
  near(angle) {
    const at = (((angle / (Math.PI / 3)) % 6) + 6) % 6, p = Math.floor(at), t = smooth(0.25, 0.75, at - p);
    return [p, (p + 1) % 6, t];
  }

  height(x, z) {
    const r = Math.hypot(x, z), angle = Math.atan2(z, x), n = this.noise(x * 0.045, z * 0.045), n2 = this.noise(x * 0.018 + 9, z * 0.018 + 5);
    const [a, b, t] = this.near(angle), level = mix(this.levels[a], this.levels[b], t);
    const outer = 59 + 7 * n2 + 2.5 * n, inner = 19 + 3.5 * n2;
    const land = smooth(outer + 9, outer - 4, r) * smooth(inner - 7, inner + 4, r);
    let flat = smooth(6.5, 2.2, Math.abs(r - RING));
    for (let p = 0; p < 6; p++) { const [px, pz] = placeAt(p); flat = Math.max(flat, smooth(CLEARING + 5.5, CLEARING - 0.5, Math.hypot(x - px, z - pz))); }
    const hills = Math.max(0, n * 5 + 2.1 + 3.4 * n2) * smooth(44, 53, r) + 1.2 * n;
    const rim = mix(level + hills, level + 0.12 * n, flat);
    let h = mix(-5.5 + n, rim, land);
    const islet = Math.hypot(x - 2, z + 1);
    h = Math.max(h, 2.6 - islet * 0.62 + 0.6 * n);
    return h;
  }

  ground() {
    const N = 190, geo = new THREE.PlaneGeometry(SIZE, SIZE, N, N).rotateX(-Math.PI / 2), pos = geo.attributes.position;
    const colors = new Float32Array(pos.count * 3), c = new THREE.Color(), d = new THREE.Color(), heights = new Float32Array(pos.count);
    for (let i = 0; i < pos.count; i++) {
      let x = pos.getX(i), z = pos.getZ(i);
      x += (rand(i, 1) - 0.5) * 0.5; z += (rand(i, 2) - 0.5) * 0.5;
      pos.setX(i, x); pos.setZ(i, z);
      heights[i] = this.height(x, z);
      pos.setY(i, heights[i]);
    }
    const sand = new THREE.Color('#e6d3a0'), rock = new THREE.Color('#8d877f'), bed = new THREE.Color('#3f7f7a');
    for (let i = 0; i < pos.count; i++) {
      const x = pos.getX(i), z = pos.getZ(i), h = heights[i], [a, b, t] = this.near(Math.atan2(z, x));
      const slope = Math.hypot(this.height(x + 0.8, z) - h, this.height(x, z + 0.8) - h) / 0.8, n = this.noise(x * 0.11 + 30, z * 0.11);
      c.set(this.tints[a].ground).lerp(d.set(this.tints[b].ground), t);
      d.set(this.tints[a].deep).lerp(new THREE.Color(this.tints[b].deep), t);
      c.lerp(d, smooth(-0.5, 0.6, n) * 0.55 + smooth(3, 8, h) * 0.45);
      c.lerp(rock, smooth(0.75, 1.3, slope));
      c.lerp(sand, smooth(0.75, 0.25, h + 0.3 * n));
      c.lerp(bed, smooth(-0.2, -2.5, h));
      c.offsetHSL(0, 0, (rand(i, 3) - 0.5) * 0.035);
      c.toArray(colors, i * 3);
    }
    geo.setAttribute('color', new THREE.BufferAttribute(colors, 3));
    const mat = new THREE.MeshStandardMaterial({ vertexColors: true, flatShading: true, roughness: 0.95 });
    mat.onBeforeCompile = (s) => {
      s.uniforms.uWear = { value: this.wear };
      s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec2 vAt;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvAt = position.xz / ' + SIZE.toFixed(1) + ' + .5;');
      s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec2 vAt; uniform sampler2D uWear;')
        .replace('#include <color_fragment>', '#include <color_fragment>\nfloat worn = smoothstep(.03, .6, texture2D(uWear, vAt).r);\ndiffuseColor.rgb = mix(diffuseColor.rgb, vec3(.47,.35,.22), worn * .8);');
    };
    const mesh = new THREE.Mesh(geo, mat);
    mesh.receiveShadow = true;
    mesh.castShadow = true;
    this.surface = mesh;
    this.group.add(mesh);
  }

  sea() {
    const N = 256, data = new Uint16Array(N * N);
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      data[j * N + i] = THREE.DataUtils.toHalfFloat(this.height(((i + 0.5) / N - 0.5) * SIZE, ((j + 0.5) / N - 0.5) * SIZE));
    }
    const map = new THREE.DataTexture(data, N, N, THREE.RedFormat, THREE.HalfFloatType);
    map.minFilter = map.magFilter = THREE.LinearFilter;
    map.needsUpdate = true;
    const mat = new THREE.ShaderMaterial({
      transparent: true, depthWrite: false,
      uniforms: { ...sunUniforms, uHeight: { value: map } },
      vertexShader: `varying vec3 vPos; void main(){ vec4 w = modelMatrix * vec4(position,1.); vPos = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
      fragmentShader: `
        varying vec3 vPos; uniform sampler2D uHeight; uniform vec3 uSun, uSunColor, uTop, uLow; uniform float uTime, uNight;
        float h2(vec2 p){ return fract(sin(dot(p, vec2(127.1,311.7))) * 43758.5453); }
        float n2(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h2(i),h2(i+vec2(1,0)),f.x), mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x), f.y); }
        float waves(vec2 p){ return n2(p*.55+vec2(uTime*.22,uTime*.13)) + .5*n2(p*1.3-vec2(uTime*.3,-uTime*.2)) + .25*n2(p*2.9+uTime*.4); }
        void main(){
          vec2 uv = vPos.xz / ${SIZE.toFixed(1)} + .5;
          float inside = step(0.,uv.x)*step(uv.x,1.)*step(0.,uv.y)*step(uv.y,1.);
          float depth = mix(6., -texture2D(uHeight, clamp(uv,0.,1.)).r, inside);
          float e = .12, w = waves(vPos.xz);
          vec3 n = normalize(vec3(w - waves(vPos.xz+vec2(e,0)), e*5.5, w - waves(vPos.xz+vec2(0,e))));
          vec3 v = normalize(cameraPosition - vPos);
          float day = 1. - uNight*.78;
          vec3 col = mix(vec3(.20,.70,.66), vec3(.05,.37,.46), smoothstep(0.,3.6,depth));
          col = mix(col, vec3(.03,.22,.32), smoothstep(4.,7.,depth)) * day;
          float fres = pow(1. - max(dot(n,v),0.), 4.);
          col = mix(col, mix(uLow,uTop,.35), fres*.75);
          float glint = pow(max(dot(reflect(-v,n), uSun),0.), 160.);
          col += uSunColor * glint * 1.6;
          float shore = depth + .22*n2(vPos.xz*1.6 + uTime*.25);
          float line = smoothstep(.075,.0,abs(fract(shore*1.5 + uTime*.11)-.5)) * smoothstep(1.25,.2,shore) * step(0.,shore);
          float band = smoothstep(.17,.05,shore)*.8 + .5*line;
          col = mix(col, vec3(.95,.99,.97)*day, clamp(band,0.,1.)*.8);
          float far = smoothstep(90., 420., length(vPos.xz - cameraPosition.xz));
          col = mix(col, uLow, far);
          gl_FragColor = vec4(col, max(smoothstep(-.02,.9,depth)*.45 + smoothstep(.3,2.4,depth)*.47 + band*.3, far));
        }`,
    });
    const mesh = new THREE.Mesh(new THREE.CircleGeometry(900, 64).rotateX(-Math.PI / 2), mat);
    mesh.renderOrder = 2;
    this.group.add(mesh);
    const floor = new THREE.Mesh(new THREE.CircleGeometry(900, 48).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: '#0d3a42' }));
    floor.position.y = -7.5;
    this.group.add(floor);
  }

  sky() {
    const mat = new THREE.ShaderMaterial({
      side: THREE.BackSide, depthWrite: false, uniforms: sunUniforms,
      vertexShader: `varying vec3 vDir; void main(){ vDir = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position,1.); }`,
      fragmentShader: `
        varying vec3 vDir; uniform vec3 uSun, uSunColor, uTop, uLow; uniform float uTime, uNight;
        float h3(vec3 p){ return fract(sin(dot(p, vec3(127.1,311.7,74.7))) * 43758.5453); }
        float h2(vec2 p){ return fract(sin(dot(p, vec2(127.1,311.7))) * 43758.5453); }
        float n2(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.-2.*f); return mix(mix(h2(i),h2(i+vec2(1,0)),f.x), mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x), f.y); }
        float fbm(vec2 p){ return .5*n2(p)+.25*n2(p*2.1+7.)+.125*n2(p*4.3+3.)+.06*n2(p*8.7); }
        void main(){
          vec3 d = normalize(vDir); float up = max(d.y, 0.);
          vec3 col = mix(uLow, uTop, pow(smoothstep(0.,.75,up), .6));
          float s = max(dot(d,uSun),0.);
          col += uSunColor * (pow(s, 700.)*3. + pow(s, 24.)*.22 + pow(s,4.)*.08);
          if (up > .015) { vec2 p = d.xz/(up+.12)*1.15 + uTime*.006; float c = smoothstep(.44,.72,fbm(p)) * smoothstep(.015,.2,up); col = mix(col, mix(uLow*1.06, vec3(1.), .45*(1.-uNight)) + uSunColor*.12*pow(s,3.), c*.7); }
          vec3 g = floor(d*190.); float star = step(.9975, h3(g)) * uNight * smoothstep(.05,.3,up);
          col += star * (.5+.5*sin(uTime*2.+h3(g+1.)*40.));
          gl_FragColor = vec4(col, 1.);
        }`,
    });
    const dome = new THREE.Mesh(new THREE.SphereGeometry(800, 32, 20), mat);
    dome.renderOrder = -1;
    this.group.add(dome);
  }

  /** Is this a good spot for something that grows wild? */
  wild(x, z, room) {
    const r = Math.hypot(x, z);
    if (Math.abs(r - RING) < 4.2 + room) return false;
    for (let p = 0; p < 6; p++) { const [px, pz] = placeAt(p); if (Math.hypot(x - px, z - pz) < CLEARING + room) return false; }
    return true;
  }

  plants(quality) {
    const paint = (g, color, jitter = 0.05) => {
      g = g.index ? g.toNonIndexed() : g;
      const c = new THREE.Color(color), n = g.attributes.position.count, all = new Float32Array(n * 3), d = new THREE.Color();
      for (let i = 0; i < n; i += 3) { d.copy(c).offsetHSL(0, 0, (rand(i, n) - 0.5) * jitter * 2); for (let k = 0; k < 3; k++) d.toArray(all, (i + k) * 3); }
      g.setAttribute('color', new THREE.BufferAttribute(all, 3));
      g.deleteAttribute('uv');
      return g;
    };
    const ball = (r, x, y, z, c) => paint(new THREE.IcosahedronGeometry(r, 1).scale(1, 0.86, 1).translate(x, y, z), c, 0.06);
    const trunk = (h, r) => paint(new THREE.CylinderGeometry(r * 0.6, r, h, 6).translate(0, h / 2, 0), '#8a6a52');
    const round = mergeGeometries([trunk(2, 0.26), ball(1.35, 0, 2.9, 0, '#fff'), ball(0.95, 0.85, 2.3, 0.3, '#eee'), ball(0.9, -0.75, 2.4, -0.35, '#e6e6e6'), ball(0.8, 0.1, 3.8, 0.1, '#fff')]);
    const pine = mergeGeometries([trunk(1.2, 0.22), ...[0, 1, 2, 3].map((k) => paint(new THREE.ConeGeometry(1.35 - k * 0.29, 1.55, 8).rotateY(k).translate(0, 1.5 + k * 0.92, 0), k % 2 ? '#fff' : '#e4e4e4'))]);
    const fronds = Array.from({ length: 8 }, (_, k) => paint(new THREE.ConeGeometry(0.32, 2, 4).scale(1, 1, 0.3).translate(0, 1, 0).rotateZ(-1.75 - 0.12 * (k % 2)).rotateY((k * Math.PI) / 4).translate(0, 3.5, 0), k % 2 ? '#fff' : '#ddd'));
    const palm = mergeGeometries([trunk(3.5, 0.2), ...fronds]);
    const mat = new THREE.MeshStandardMaterial({ vertexColors: true, flatShading: true, roughness: 0.9 });
    mat.onBeforeCompile = (s) => {
      s.uniforms.uTime = sunUniforms.uTime;
      s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nuniform float uTime;')
        .replace('#include <begin_vertex>', '#include <begin_vertex>\nfloat sway = max(position.y - 1., 0.) * .035; transformed.x += sin(uTime*1.3 + instanceMatrix[3][0]*.6) * sway; transformed.z += cos(uTime*1.1 + instanceMatrix[3][2]*.5) * sway;');
    };
    const spots = { round: [], pine: [], palm: [] }, m = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0), c = new THREE.Color();
    const at = (x, y, z, s, turn) => m.compose(new THREE.Vector3(x, y, z), q.setFromAxisAngle(up, turn), new THREE.Vector3(s, s, s)).clone();
    const taken = [];
    for (let i = 0; i < 2600 && taken.length < (quality > 1 ? 560 : 260); i++) {
      const r = 14 + 52 * Math.sqrt(rand(i, 60 + this.seed)), t = rand(i, 61 + this.seed) * Math.PI * 2, x = r * Math.cos(t), z = r * Math.sin(t), y = this.height(x, z);
      if (y < 0.9 || !this.wild(x, z, 2) || this.noise(x * 0.07 + 50, z * 0.07) < -0.18 || taken.some(([a, b]) => Math.hypot(a - x, b - z) < 1.9)) continue;
      taken.push([x, z]);
      const [a, b, mixed] = this.near(t), tint = this.tints[rand(i, 62) < mixed ? b : a];
      spots[tint.tree].push([at(x, y - 0.12, z, 0.75 + 0.75 * rand(i, 63), i), c.set(rand(i, 64) < 0.5 ? tint.leaf : tint.leaf2).offsetHSL((rand(i, 65) - 0.5) * 0.03, 0, (rand(i, 66) - 0.5) * 0.08).clone()]);
    }
    spots.round.push([at(2, this.height(2, -1) - 0.3, -1, 2.6, 1), new THREE.Color(this.tints[0].leaf)]);
    const put = (geo, material, list, shadow = true) => {
      if (!list.length) return null;
      const mesh = new THREE.InstancedMesh(geo, material, list.length);
      list.forEach(([mm, cc], k) => { mesh.setMatrixAt(k, mm); mesh.setColorAt(k, cc); });
      mesh.castShadow = shadow;
      mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      this.group.add(mesh);
      return mesh;
    };
    put(round, mat, spots.round); put(pine, mat, spots.pine); put(palm, mat, spots.palm);
    const rocks = [];
    for (let i = 0; i < 900 && rocks.length < 130; i++) {
      const r = 12 + 54 * Math.sqrt(rand(i, 70 + this.seed)), t = rand(i, 71 + this.seed) * Math.PI * 2, x = r * Math.cos(t), z = r * Math.sin(t), y = this.height(x, z);
      if (y < -1.6 || !this.wild(x, z, 0.8)) continue;
      const s = 0.25 + 1.1 * rand(i, 72) ** 3;
      rocks.push([m.compose(new THREE.Vector3(x, y, z), q.setFromEuler(new THREE.Euler(i, i * 2, i * 3)), new THREE.Vector3(s, s * 0.7, s * 1.15)).clone(), c.set('#9b958c').offsetHSL(0, 0, (rand(i, 73) - 0.5) * 0.12).clone()]);
    }
    put(paint(new THREE.IcosahedronGeometry(1, 0), '#fff'), new THREE.MeshStandardMaterial({ vertexColors: true, flatShading: true, roughness: 1 }), rocks);
    // Grass and flowers. Grass lies down where many feet go.
    const blade = (turn, lean) => paint(new THREE.BufferGeometry().setAttribute('position', new THREE.BufferAttribute(new Float32Array([-0.05, 0, 0, 0.05, 0, 0, lean, 0.62, 0]), 3)).setAttribute('normal', new THREE.BufferAttribute(new Float32Array([0, 1, 0, 0, 1, 0, 0, 1, 0]), 3)).setAttribute('uv', new THREE.BufferAttribute(new Float32Array(6), 2)).rotateY(turn), '#fff', 0.1);
    const tuft = mergeGeometries([blade(0, 0.16), blade(1.9, 0.2), blade(4.1, 0.14), blade(5.2, 0.22)]);
    const grassMat = new THREE.MeshStandardMaterial({ vertexColors: true, side: THREE.DoubleSide, roughness: 1 });
    grassMat.onBeforeCompile = (s) => {
      s.uniforms.uTime = sunUniforms.uTime;
      s.uniforms.uWear = { value: this.wear };
      s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nuniform float uTime; uniform sampler2D uWear;')
        .replace('#include <begin_vertex>', `#include <begin_vertex>\nvec2 gp = instanceMatrix[3].xz; float flatten = 1. - .95*smoothstep(.05,.5,texture2D(uWear, gp/${SIZE.toFixed(1)}+.5).r);
          transformed.y *= flatten; transformed.x += (sin(uTime*2. + gp.x*.4 + gp.y*.3)*.12 + .05) * position.y;`);
      // Lit as the ground it stands on, from whichever side it is seen.
      s.fragmentShader = s.fragmentShader.replace('#include <normal_fragment_begin>', '#include <normal_fragment_begin>\nnormal = normalize(vNormal);');
    };
    const grass = [], flowers = [], many = quality > 1 ? 11000 : 4000;
    for (let i = 0; i < many * 2 && grass.length < many; i++) {
      const r = 15 + 50 * Math.sqrt(rand(i, 80)), t = rand(i, 81) * Math.PI * 2, x = r * Math.cos(t), z = r * Math.sin(t), y = this.height(x, z);
      if (y < 0.7) continue;
      const [a, b, mixed] = this.near(t), tint = this.tints[rand(i, 82) < mixed ? b : a];
      grass.push([at(x, y - 0.03, z, 0.7 + 0.8 * rand(i, 83), i), c.set(tint.ground).lerp(new THREE.Color(tint.deep), rand(i, 84) * 0.9).offsetHSL(0, 0.04, 0.03).clone()]);
      if (i % 16 === 0 && this.noise(x * 0.1, z * 0.1 + 20) > 0) flowers.push([at(x + 0.3, y + 0.28, z, 0.7 + rand(i, 85) * 0.6, i), new THREE.Color(tint.flower)]);
    }
    put(tuft, grassMat, grass, false);
    put(paint(new THREE.OctahedronGeometry(0.12, 0).scale(1, 0.6, 1), '#fff'), mat, flowers, false);
  }

  /** Feet wear the ground. Paths show where people really walked. */
  tread(x, z, much) {
    const i = Math.round((x / SIZE + 0.5) * 512), j = Math.round((z / SIZE + 0.5) * 512);
    for (let b = -2; b <= 2; b++) for (let a = -2; a <= 2; a++) {
      const k = (j + b) * 512 + i + a, add = much * Math.max(0, 1 - Math.hypot(a, b) / 2.6);
      if (k >= 0 && k < this.wearData.length) this.wearData[k] = Math.min(210, this.wearData[k] + add + (Math.random() < add % 1 ? 1 : 0));
    }
    this.worn = true;
  }

  /** And it grows over again. */
  heal(by) {
    const d = this.wearData;
    for (let k = 0; k < d.length; k++) if (d[k] > 0) d[k] = Math.max(0, d[k] - by);
    this.worn = true;
  }

  forgetPaths() { this.wearData.fill(0); this.worn = true; }

  /** The paths as they would be from all who walked and stood about in the last moments before `t`. */
  retrace(history, t) {
    this.wearData.fill(0);
    const many = 400;
    for (let k = Math.max(1, t - many); k <= t; k++) {
      const p = history.moments[k].people, late = (k - (t - many)) / many;
      for (let i = 0; i < p.length; i += 21) {
        const place = p[i + 1], r1 = Math.random(), r2 = Math.random();
        if (p[i + 9] === 6 && p[i + 10] === 3) {
          const from = [1, 5].map((d) => (place + d) % 6)[hash(p[i], k) & 1], turn = from === (place + 1) % 6 ? -1 : 1, wide = RING + 2.2 * (rand(p[i], k) * 2 - 1) ** 3;
          for (let f = 0; f < 1; f += 0.02) { const a = placeAngle(place) - turn * (1 - f) * (Math.PI / 3); this.tread(wide * Math.cos(a), wide * Math.sin(a), 7 * late); }
        } else {
          const [x, z] = placeAt(place), r = 1.5 + 8.5 * Math.sqrt(r1), a = r2 * 6.283;
          for (let f = 0; f < 4; f++) this.tread(x + r * Math.cos(a + f * 0.07), z + r * Math.sin(a + f * 0.07), 4 * late);
        }
      }
    }
  }

  flush() { if (this.worn) { this.wear.needsUpdate = true; this.worn = false; } }

  dispose() {
    this.group.traverse((o) => { o.geometry?.dispose(); o.material?.dispose?.(); });
    this.wear.dispose();
    this.group.removeFromParent();
  }
}

const KEYS = [ // at, top, low, sun colour, sun strength, sky light, night
  [0.0, '#0b1a3a', '#1c3557', '#9fb8ff', 0.75, 0.75, 1],
  [0.13, '#1e3a68', '#6a6b86', '#b7bcec', 0.8, 0.8, 0.75],
  [0.2, '#5a8fc0', '#ffc79a', '#ffb070', 2.2, 1.0, 0.15],
  [0.3, '#5fa9dc', '#f6e3c4', '#ffe0b0', 3.0, 1.15, 0],
  [0.5, '#4d9fe0', '#d5ecf2', '#fff4e0', 3.3, 1.25, 0],
  [0.72, '#5b97cd', '#ffdcae', '#ffd294', 3.0, 1.1, 0],
  [0.8, '#4a5f9e', '#ff9d72', '#ff8f5a', 2.1, 0.95, 0.2],
  [0.87, '#1e2f5e', '#7d5f80', '#b9a9e0', 0.8, 0.8, 0.8],
  [1.0, '#0b1a3a', '#1c3557', '#9fb8ff', 0.75, 0.75, 1],
];

export class Light {
  constructor(scene, shadowSize) {
    this.sun = new THREE.DirectionalLight('#fff', 3);
    this.sun.castShadow = shadowSize > 0;
    this.sun.shadow.mapSize.set(shadowSize || 512, shadowSize || 512);
    const cam = this.sun.shadow.camera;
    cam.left = cam.bottom = -72; cam.right = cam.top = 72; cam.near = 10; cam.far = 330;
    this.sun.shadow.bias = -0.0006;
    this.sun.shadow.normalBias = 0.06;
    this.sky = new THREE.HemisphereLight('#bcd9f2', '#6e6a4c', 1);
    scene.add(this.sun, this.sun.target, this.sky);
    this.fog = scene.fog = new THREE.Fog('#fff', 130, 420);
    this.a = new THREE.Color(); this.b = new THREE.Color();
  }

  /** `t` from 0 (midnight) over 0.5 (noon) to 1. */
  set(t, view) {
    let k = 0;
    while (k < KEYS.length - 2 && KEYS[k + 1][0] < t) k++;
    const [x, y] = [KEYS[k], KEYS[k + 1]], f = smooth(0, 1, (t - x[0]) / (y[0] - x[0])), c = (i, to) => to.set(x[i]).lerp(this.b.set(y[i]), f);
    const u = sunUniforms, night = mix(x[6], y[6], f);
    c(1, u.uTop.value); c(2, u.uLow.value); c(3, u.uSunColor.value);
    u.uNight.value = night;
    const up = t > 0.16 && t < 0.84, angle = up ? ((t - 0.16) / 0.68) * Math.PI : (((t + 0.16) % 1) / 0.32) * Math.PI;
    u.uSun.value.set(Math.cos(angle) * 0.85, 0.28 + 0.75 * Math.sin(angle), 0.45).normalize();
    this.sun.color.copy(u.uSunColor.value);
    this.sun.intensity = mix(x[4], y[4], f);
    // Shadows are sharpest around what one looks at.
    const reach = Math.min(74, Math.max(26, view.far * 0.75)), cam = this.sun.shadow.camera;
    if (Math.abs(cam.right - reach) > 4) { cam.left = cam.bottom = -reach; cam.right = cam.top = reach; cam.updateProjectionMatrix(); }
    const grid = reach / 64, tx = Math.round((view.x * (1 - reach / 74 * 0.6)) / grid) * grid, tz = Math.round((view.z * (1 - reach / 74 * 0.6)) / grid) * grid;
    this.sun.target.position.set(tx, 0, tz);
    this.sun.position.copy(u.uSun.value).multiplyScalar(150).add(this.sun.target.position);
    this.sky.color.copy(u.uTop.value).lerp(this.b.set('#ffffff'), 0.35);
    this.sky.groundColor.copy(u.uLow.value).lerp(this.b.set('#5f5a3c'), 0.55);
    this.sky.intensity = mix(x[5], y[5], f) * 1.25;
    this.fog.color.copy(u.uLow.value);
  }
}
