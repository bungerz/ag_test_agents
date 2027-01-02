// Little lights for what is happening. Each stands for something that was really done.
import * as THREE from 'three';

const MOST = 2600;
const C = {};
const color = (c) => (C[c] ??= new THREE.Color(c).multiplyScalar(1.7));

export class Sparks {
  constructor(scene) {
    this.n = 0;
    this.all = Array.from({ length: MOST }, () => ({ life: 0 }));
    this.geo = new THREE.BufferGeometry();
    this.pos = new THREE.BufferAttribute(new Float32Array(MOST * 3), 3);
    this.col = new THREE.BufferAttribute(new Float32Array(MOST * 4), 4);
    this.size = new THREE.BufferAttribute(new Float32Array(MOST), 1);
    this.geo.setAttribute('position', this.pos);
    this.geo.setAttribute('tint', this.col);
    this.geo.setAttribute('size', this.size);
    this.mat = new THREE.ShaderMaterial({
      transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, uniforms: { uScale: { value: 600 } },
      vertexShader: 'attribute vec4 tint; attribute float size; varying vec4 vC; uniform float uScale; void main(){ vC = tint; vec4 p = modelViewMatrix*vec4(position,1.); gl_Position = projectionMatrix*p; gl_PointSize = clamp(size*uScale/-p.z, 0., 90.); }',
      fragmentShader: 'varying vec4 vC; void main(){ float d = length(gl_PointCoord-.5)*2.; if(d>1.) discard; gl_FragColor = vec4(vC.rgb, vC.a*(pow(1.-d,1.6))); }',
    });
    this.points = new THREE.Points(this.geo, this.mat);
    this.points.frustumCulled = false;
    this.points.renderOrder = 5;
    scene.add(this.points);
  }

  one(o) { const p = this.all[this.n++ % MOST]; Object.assign(p, { life: o.for, for: o.for, vx: 0, vy: 0, vz: 0, fall: 0, arc: null, wait: 0, size: 0.3 }, o); }

  burst(x, y, z, c, many = 16, strong = 1) {
    for (let i = 0; i < many; i++) {
      const t = Math.random() * 6.28, v = (0.8 + Math.random() * 1.8) * strong;
      this.one({ x, y, z, vx: Math.cos(t) * v, vz: Math.sin(t) * v, vy: (1.5 + Math.random() * 2.4) * strong, fall: 5.5, c: color(c), for: 0.5 + Math.random() * 0.6, size: 0.22 + 0.14 * Math.random() });
    }
  }

  /** Something passes from one to another. */
  arc(a, b, c, many = 12, high = 1.6) {
    for (let i = 0; i < many; i++) this.one({ arc: [a, b, high], x: a.x, y: a.height, z: a.z, c: color(c), for: 0.75, wait: i * 0.035, size: 0.34 - i * 0.014 });
  }

  ring(x, y, z, c, r = 1.6) {
    for (let i = 0; i < 26; i++) { const t = (i / 26) * 6.283; this.one({ x, y: y + 0.15, z, vx: Math.cos(t) * r, vz: Math.sin(t) * r, vy: 0.25, c: color(c), for: 0.95, size: 0.28 }); }
  }

  rise(x, y, z) { this.one({ x, y, z, vy: 0.9 + Math.random() * 0.8, vx: (Math.random() - 0.5) * 0.3, vz: (Math.random() - 0.5) * 0.3, c: color('#dfe9ff'), for: 2 + Math.random(), size: 0.24 }); }

  update(dt) {
    const P = this.pos.array, K = this.col.array, S = this.size.array;
    for (let i = 0; i < MOST; i++) {
      const p = this.all[i];
      if (p.life <= 0) { S[i] = 0; continue; }
      if (p.wait > 0) { p.wait -= dt; S[i] = 0; continue; }
      p.life -= dt;
      const f = Math.max(0, p.life / p.for);
      if (p.arc) {
        const [a, b, high] = p.arc, t = 1 - f, y = (a.height ?? 2) * (1 - t) + (b.height ?? 2) * t;
        p.x = a.x + (b.x - a.x) * t; p.z = a.z + (b.z - a.z) * t; p.y = y - 0.3 + high * 4 * t * (1 - t) * 0.5;
      } else { p.vy -= p.fall * dt; p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt; }
      P[i * 3] = p.x; P[i * 3 + 1] = p.y; P[i * 3 + 2] = p.z;
      K[i * 4] = p.c.r; K[i * 4 + 1] = p.c.g; K[i * 4 + 2] = p.c.b; K[i * 4 + 3] = Math.min(1, f * 1.8);
      S[i] = p.size * (0.5 + 0.5 * f);
    }
    this.pos.needsUpdate = this.col.needsUpdate = this.size.needsUpdate = true;
  }
}
