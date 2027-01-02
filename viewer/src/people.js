// People: bodies that walk, sit, carry, work and show. Where exactly somebody stands within a place is
// ours; in the world there is only "at this place".
import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { P } from './history.js';
import { CLEARING, placeAngle, placeAt, RING } from './land.js';
import { rand } from './names.js';

const MOST = 140, TALL = 1.3;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x)), mix = (a, b, t) => a + (b - a) * t;
const near = (a, b) => { let d = (b - a) % (2 * Math.PI); if (d > Math.PI) d -= 2 * Math.PI; if (d < -Math.PI) d += 2 * Math.PI; return d; };

/** How limbs are held: both arms, both legs, bending forward, how far the hips go down. */
const POSES = {
  stand: [0.05, 0.05, 0, 0, 0, 0], sit: [0.55, 0.55, 1.5, 1.42, 0.12, 0.56], reach: [1.25, 1.35, 0.3, -0.25, 0.75, 0.16],
  eat: [2.15, 2.25, 0, 0, -0.05, 0], make: [1.15, 1.15, 0.2, -0.1, 0.38, 0.08], work: [1.9, 1.9, 0.35, -0.35, 0.35, 0.1],
  show: [2.5, 0.25, 0, 0, -0.04, 0], give: [1.5, 1.5, 0, 0, 0.1, 0], grab: [1.6, 1.5, 0.3, -0.3, 0.3, 0.05], lie: [0.3, 0.2, 0.05, -0.05, 0, 0],
};

const box = { m: new THREE.Matrix4(), base: new THREE.Matrix4(), q: new THREE.Quaternion(), e: new THREE.Euler(), v: new THREE.Vector3(), s: new THREE.Vector3(), held: new THREE.Matrix4(), c: new THREE.Color(), d: new THREE.Color() };

export class People {
  constructor(history, land, things, scene) {
    this.h = history; this.land = land; this.things = things;
    this.actors = new Map();
    this.leaving = [];
    this.group = new THREE.Group();
    scene.add(this.group);
    this.colorBy = 'line';
    const cloth = new THREE.MeshStandardMaterial({ roughness: 0.85, flatShading: true }), skin = new THREE.MeshStandardMaterial({ roughness: 0.7 });
    const torso = new THREE.LatheGeometry([[0, 0], [0.36, 0], [0.33, 0.12], [0.25, 0.42], [0.3, 0.7], [0.2, 0.82], [0, 0.85]].map(([x, y]) => new THREE.Vector2(x, y)), 9).scale(1, 1, 0.78);
    const arm = new THREE.CapsuleGeometry(0.075, 0.5, 2, 6).translate(0, -0.3, 0), leg = new THREE.CapsuleGeometry(0.1, 0.5, 2, 6).translate(0, -0.34, 0);
    const hair = new THREE.SphereGeometry(0.265, 10, 7, 0, Math.PI * 2, 0, Math.PI * 0.56).rotateX(-0.42);
    const eye = (x) => new THREE.SphereGeometry(0.034, 6, 5).scale(1, 1.35, 0.6).translate(x, 0.0, 0.226), eyes = mergeGeometries([eye(-0.085), eye(0.085)]);
    const part = (geo, mat) => {
      const mesh = new THREE.InstancedMesh(geo, mat, MOST);
      mesh.instanceColor = new THREE.InstancedBufferAttribute(new Float32Array(MOST * 3).fill(1), 3);
      mesh.castShadow = mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      this.group.add(mesh);
      return mesh;
    };
    this.parts = { torso: part(torso, cloth), head: part(new THREE.IcosahedronGeometry(0.245, 2), skin), hair: part(hair, cloth), eyes: part(eyes, skin), armL: part(arm, skin), armR: part(arm, skin), legL: part(leg, skin), legR: part(leg, skin) };
    // Something easy to hit with a finger.
    this.touch = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.75, 0.75, 2.5, 6).translate(0, 1.1, 0), new THREE.MeshBasicMaterial(), MOST);
    this.touch.visible = false;
    this.touch.frustumCulled = false;
    this.group.add(this.touch);
    this.at = [];
  }

  spot(id, place, n = 0) {
    const [cx, cz] = placeAt(place), t = rand(id, 20 + n) * 6.283, r = 2 + (CLEARING - 3.4) * Math.sqrt(rand(id, 21 + n));
    return [cx + r * Math.cos(t), cz + r * Math.sin(t)];
  }

  actor(id, place, from) {
    const p = this.h.folk.get(id), [x, z] = from ? [from.x + 0.3, from.z + 0.3] : this.spot(id, place);
    const a = { id, p, place, x, z, y: this.land.height(x, z), yaw: rand(id, 30) * 6.28, goal: null, way: [], speed: 0, phase: rand(id, 31) * 6, pose: 'stand', limbs: [0, 0, 0, 0, 0, 0], deed: 0, holds: -1, left: 1, age: 0.3, well: 1, carried: 0, lift: 0, fade: 1, beat: 0, do: null };
    this.actors.set(id, a);
    return a;
  }

  /** Takes over how everybody is in moment `m`. */
  state(m, quick) {
    const alive = new Set();
    for (let i = 0; i < m.people.length; i += P.N) {
      const r = m.people, id = r[i];
      alive.add(id);
      const a = this.actors.get(id) ?? this.actor(id, r[i + P.PLACE], this.actors.get(r[i + P.CARRIED]));
      a.age = r[i + P.AGE]; a.well = r[i + P.WELL]; a.energy = r[i + P.ENERGY]; a.carried = r[i + P.CARRIED];
      a.holds = r[i + P.HOLDS]; a.left = r[i + P.LEFT]; a.knows = r[i + P.LIVED] + r[i + P.SEEN] + r[i + P.TOLD];
      if (a.place !== r[i + P.PLACE]) this.leave(a, r[i + P.PLACE], quick);
      if (quick) { [a.x, a.z] = this.spot(id, a.place); a.way = []; a.goal = null; a.y = this.land.height(a.x, a.z); a.deed = r[i + P.DEED]; a.pose = a.deed === 0 ? 'sit' : 'stand'; }
    }
    const gone = [];
    for (const [id, a] of this.actors) if (!alive.has(id)) {
      this.actors.delete(id);
      gone.push(a);
      if (!quick) { a.pose = 'lie'; a.carried = 0; a.holds = -1; a.way = []; a.goal = null; this.leaving.push(a); }
    }
    return gone;
  }

  leave(a, place, quick) {
    const from = placeAngle(a.place), turn = near(from, placeAngle(place)), wide = 2.2 * (Math.random() * 2 - 1) ** 3;
    a.way = quick ? [] : [0.32, 0.5, 0.68].map((f) => [(RING + wide) * Math.cos(from + turn * f), (RING + wide) * Math.sin(from + turn * f)]);
    a.place = place;
    a.goal = this.spot(a.id, place, Math.floor(Math.random() * 50));
  }

  /** What everybody sets out to do in moment `m`, which will take `long` seconds. */
  begin(m, long) {
    this.long = long;
    const hurry = long < 0.2;
    for (let i = 0; i < m.people.length; i += P.N) {
      const r = m.people, a = this.actors.get(r[i]);
      if (!a) continue;
      a.deed = r[i + P.DEED];
      a.beat = 0;
      const to = r[i + P.TO], which = r[i + P.WHICH];
      a.target = null;
      if (to === 1) a.target = this.things.get(which, r[i + P.KIND], a.place);
      else if (to === 2) a.target = this.actors.get(which);
      if (a.deed === 6 && to === 3) {
        if (which !== a.place) this.leave(a, which, hurry);
      } else if (a.target && !hurry) {
        const t = a.target, dx = a.x - t.x, dz = a.z - t.z, d = Math.hypot(dx, dz) || 1, turn = Math.atan2(dz, dx) + (rand(a.id, t.handle ?? t.id) - 0.5) * 2.2;
        const room = t.handle ? (this.h.kinds[t.kind].firm || t.kind === 2 ? 2 : 1.05) : 1.15;
        if (d > room * 1.25 || d < room * 0.6) a.goal = [t.x + room * Math.cos(turn), t.z + room * Math.sin(turn)];
      }
      a.pose = ['sit', 'reach', to === 2 ? 'give' : 'reach', 'eat', 'make', 'work', 'stand', 'show'][a.deed] ?? 'stand';
      if (a.deed === 1 && to === 2) a.pose = 'grab';
    }
  }

  color(a, c) {
    const { h } = this;
    if (this.colorBy === 'well') return c.setHSL(mix(0.99, 0.42, clamp((a.well - 0.2) / 0.7, 0, 1)), 0.6, 0.52);
    if (this.colorBy === 'deed') return c.set(DEED_COLORS[a.deed] ?? '#999');
    if (this.colorBy === 'generation') { const g = a.p.generation; return c.setHSL(0.62 - 0.055 * Math.min(g, 10), 0.55, 0.35 + 0.035 * Math.min(g, 10)); }
    if (this.colorBy === 'knows') return c.setHSL(0.52, 0.25 + 0.5 * clamp(a.knows / 250, 0, 1), 0.2 + 0.55 * clamp(a.knows / 250, 0, 1));
    return c.setHSL(h.hue(a.p.line), 0.58, 0.5 + 0.12 * (rand(a.id, 50) - 0.5));
  }

  update(dt, time, sparks) {
    const { parts, land } = this, all = [...this.actors.values()];
    // Nobody stands in anybody else.
    for (let i = 0; i < all.length; i++) for (let j = i + 1; j < all.length; j++) {
      const a = all[i], b = all[j];
      if (a.place !== b.place || a.carried || b.carried) continue;
      const dx = b.x - a.x, dz = b.z - a.z, d = Math.hypot(dx, dz);
      if (d < 0.85 && d > 0.001) { const push = ((0.85 - d) / d) * Math.min(0.5, dt * 5); a.x -= dx * push; a.z -= dz * push; b.x += dx * push; b.z += dz * push; }
    }
    for (const a of all) {
      const around = this.things.standing?.[a.place];
      if (!around || a.carried || a.way.length || a.speed > 9) continue;
      for (let i = 0; i < around.length; i += 3) {
        const dx = a.x - around[i], dz = a.z - around[i + 1], d = Math.hypot(dx, dz), room = around[i + 2];
        if (d < room && d > 0.01) { const push = ((room - d) / d) * Math.min(0.6, dt * 6); a.x += dx * push; a.z += dz * push; if (a.goal && d < room * 0.8 && Math.hypot(a.goal[0] - around[i], a.goal[1] - around[i + 1]) < room) a.goal = null; }
      }
    }
    let n = 0;
    this.at.length = 0;
    for (const a of [...all, ...this.leaving]) {
      if (n >= MOST) break;
      const lying = a.pose === 'lie', mother = a.carried ? this.actors.get(a.carried) : null;
      a.beat += dt;
      if (mother) {
        a.x = mother.x - 0.34 * Math.sin(mother.yaw); a.z = mother.z - 0.34 * Math.cos(mother.yaw); a.yaw = mother.yaw; a.lift = mix(a.lift, 0.98, Math.min(1, dt * 8));
        a.speed = 0;
      } else if (!lying) {
        a.lift *= Math.max(0, 1 - dt * 8);
        const goal = a.way[0] ?? a.goal;
        let fast = 0;
        if (goal) {
          const dx = goal[0] - a.x, dz = goal[1] - a.z, d = Math.hypot(dx, dz);
          if (d < (a.way.length ? 1.6 : 0.12)) { if (a.way.length) a.way.shift(); else a.goal = null; }
          else {
            let rest = d;
            for (let i = 0; i < a.way.length; i++) { const b = a.way[i + 1] ?? a.goal ?? a.way[i]; rest += Math.hypot(b[0] - a.way[i][0], b[1] - a.way[i][1]); }
            fast = clamp(rest / Math.max(0.12, (this.long ?? 1) * (a.way.length ? 0.9 : 0.42)), 2.4, a.way.length ? 60 : 24);
            const step = Math.min(d, fast * dt);
            a.x += (dx / d) * step; a.z += (dz / d) * step;
            a.yaw += near(a.yaw, Math.atan2(dx, dz)) * Math.min(1, dt * 12);
            if (step > 0 && Math.random() < dt * 9) land.tread(a.x, a.z, 5);
          }
        }
        if (!fast && a.target) a.yaw += near(a.yaw, Math.atan2(a.target.x - a.x, a.target.z - a.z)) * Math.min(1, dt * 10);
        a.speed = mix(a.speed, fast, Math.min(1, dt * 12));
      } else {
        a.fade -= dt / 3.2;
        if (sparks && Math.random() < dt * 14) sparks.rise(a.x + (Math.random() - 0.5), a.y + 0.2, a.z + (Math.random() - 0.5));
      }
      a.y = mix(a.y, land.height(a.x, a.z), Math.min(1, dt * 14));
      // Limbs move towards how the pose holds them, and swing while walking.
      const walking = a.speed > 0.5, pose = POSES[walking ? 'stand' : mother ? 'sit' : a.pose], L = a.limbs, quick = Math.min(1, dt * 11);
      for (let k = 0; k < 6; k++) L[k] = mix(L[k], pose[k], quick);
      let [al, ar, ll, lr, lean, drop] = L;
      const breathe = Math.sin(time * 2 + a.id) * 0.03;
      let bob = 0;
      if (walking) {
        a.phase += dt * clamp(4 + a.speed * 1.1, 5, 19);
        const s = Math.sin(a.phase), w = clamp(0.35 + a.speed * 0.05, 0, 1.05);
        ll += s * w; lr -= s * w; al -= s * w * 0.8; ar += s * w * 0.8; lean += Math.min(0.32, a.speed * 0.022); bob = Math.abs(Math.cos(a.phase)) * 0.07;
      } else if (!lying && !mother) {
        const k = Math.sin(time * 9 + a.id);
        if (a.pose === 'work') { al += 0.75 * k; ar += 0.75 * k; lean += 0.18 * k; }
        else if (a.pose === 'make') { al += 0.3 * k; ar -= 0.3 * k; }
        else if (a.pose === 'eat') { al += 0.16 * k; ar += 0.16 * k; }
        else if (a.pose === 'show') al += 0.25 * Math.sin(time * 5 + a.id);
      }
      if (a.holds >= 0 && !['eat', 'work', 'show', 'give'].includes(a.pose)) { al = Math.max(al, 1.15); ar = Math.max(ar, 1.15); }
      const grown = clamp(a.age / 0.2, 0, 1), old = clamp((a.age - 0.72) / 0.25, 0, 1), size = TALL * mix(0.36, 1, grown ** 0.8) * (0.94 + 0.12 * rand(a.id, 51)) * (lying ? Math.max(0.01, Math.min(1, a.fade * 2.5)) : 1);
      lean += old * 0.22;
      const { base, q, e, v, s, m: mm, c, d } = box;
      base.compose(v.set(a.x, a.y + a.lift + (bob - drop + (lying ? 0.18 : 0)) * size, a.z), q.setFromEuler(e.set(lying ? -Math.PI / 2 : 0, a.yaw, 0, 'YXZ')), s.set(size, size, size));
      const set = (mesh, x, y, z, rx, rz = 0, sx = 1, sy = 1, sz = 1) => { mm.compose(v.set(x, y, z), q.setFromEuler(e.set(rx, 0, rz, 'XYZ')), s.set(sx, sy, sz)).premultiply(base); mesh.setMatrixAt(n, mm); };
      const sl = Math.sin(lean), cl = Math.cos(lean), head = mix(1.32, 1, grown), plump = mix(0.9, 1.08, clamp(a.energy ?? 0.7, 0, 1));
      set(parts.legL, -0.14, 0.76, 0, -ll); set(parts.legR, 0.14, 0.76, 0, -lr);
      set(parts.torso, 0, 0.68, 0, lean, 0, plump, 1 + breathe * 0.3, plump);
      const onBody = (x, y, z) => [x, 0.68 + y * cl - z * sl, y * sl + z * cl];
      set(parts.armL, ...onBody(-0.33, 0.68 + breathe * 0.4, 0), -al + lean * 0.4, -0.1); set(parts.armR, ...onBody(0.33, 0.68 + breathe * 0.4, 0), -ar + lean * 0.4, 0.1);
      const [hx, hy, hz] = onBody(0, 1.04 + breathe * 0.3, 0.02);
      set(parts.head, hx, hy, hz, lean * 0.3, 0, head, head, head); set(parts.eyes, hx, hy, hz, lean * 0.3, 0, head, lying ? 0.1 : (time * 0.37 + a.id * 0.13) % 1 < 0.025 ? 0.1 : head, head); set(parts.hair, hx, hy + 0.015, hz - 0.01, lean * 0.3, 0, head * 1.03, head * 1.03, head * 1.03);
      c.setHSL(0.065 + 0.015 * a.p.tone, 0.5 - 0.1 * a.p.tone, mix(0.26, 0.72, a.p.tone));
      for (const k of ['head', 'armL', 'armR', 'legL', 'legR']) parts[k].setColorAt(n, c);
      parts.eyes.setColorAt(n, c.set('#1d1512'));
      c.setHSL(0.05 + 0.04 * a.p.hair, 0.5, 0.045 + 0.3 * a.p.hair ** 3).lerp(d.set('#e8e4dc'), old * 0.9);
      parts.hair.setColorAt(n, c);
      parts.torso.setColorAt(n, this.color(a, c));
      mm.compose(v.set(a.x, a.y + a.lift, a.z), q.identity(), s.set(Math.max(0.6, size), Math.max(0.5, size), Math.max(0.6, size)));
      this.touch.setMatrixAt(n, mm);
      a.height = a.y + a.lift + 2.15 * size;
      if (a.holds >= 0 && !lying) {
        const one = this.things.mesh(a.holds), big = one.hand * (0.65 + 0.35 * Math.min(1, a.left)), high = a.pose === 'eat' && !walking ? 1.18 : a.pose === 'make' ? 0.72 : 0.84;
        box.held.compose(v.set(0, high - 0.1, a.pose === 'eat' ? 0.34 : 0.56), q.identity(), s.set(big, big, big)).premultiply(base);
        this.things.put(a.holds, box.held, a);
      }
      this.at[n++] = a;
    }
    this.leaving = this.leaving.filter((a) => a.fade > 0);
    for (const mesh of [...Object.values(parts), this.touch]) { mesh.count = n; mesh.instanceMatrix.needsUpdate = true; mesh.boundingSphere = null; if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true; }
  }

  clear() { this.actors.clear(); this.leaving = []; }

  dispose() { for (const mesh of [...Object.values(this.parts), this.touch]) { mesh.geometry.dispose(); mesh.dispose(); } this.group.removeFromParent(); }
}

export const DEED_COLORS = ['#7f8f99', '#e0a93b', '#b58b5a', '#58b368', '#e2587f', '#e9743f', '#4f9fe0', '#a58af0'];
