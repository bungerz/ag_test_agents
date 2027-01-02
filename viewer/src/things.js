// All things lying around or held, drawn together by kind.
import * as THREE from 'three';
import { T } from './history.js';
import { placeAt } from './land.js';
import { hash, rand } from './names.js';
import { shapeOf, thingMaterial } from './shapes.js';

const MOST = 160;
const m = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0), v = new THREE.Vector3(), s3 = new THREE.Vector3();

/** Spots in a place: what stays stands in the middle, what was made around it, what grows outside. */
function spots(p) {
  const all = { firm: [], made: [], wild: [], big: [] }, [cx, cz] = placeAt(p), turn = rand(p, 90) * 6;
  const put = (to, n, r0, r1, off) => { for (let i = 0; i < n; i++) { const t = turn + off + i * 2.399963, r = Math.sqrt(r0 * r0 + ((i + 0.5) / n) * (r1 * r1 - r0 * r0)); to.push({ x: cx + r * Math.cos(t), z: cz + r * Math.sin(t), by: 0 }); } };
  put(all.firm, 34, 1.3, 10.6, 0);
  put(all.made, 60, 2, 10.6, 1.1);
  put(all.wild, 90, 4.5, 11.8, 2.3);
  put(all.big, 14, 8.2, 11.2, 0.6);
  return all;
}

export class Things {
  constructor(history, land, scene) {
    this.h = history; this.land = land; this.scene = scene;
    this.group = new THREE.Group();
    scene.add(this.group);
    this.meshes = new Map();
    this.views = new Map();
    this.spots = Array.from({ length: 6 }, (_, p) => spots(p));
  }

  mesh(k) {
    let one = this.meshes.get(k);
    if (!one) {
      const shape = shapeOf(k, this.h), mesh = new THREE.InstancedMesh(shape.geo, thingMaterial, MOST);
      mesh.castShadow = mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      mesh.count = 0;
      mesh.userData.at = [];
      this.group.add(mesh);
      this.meshes.set(k, (one = { mesh, size: shape.size, hand: shape.hand, idle: 0 }));
    }
    return one;
  }

  spotFor(handle, kind, place) {
    const k = this.h.kinds[kind], here = this.spots[place], list = kind === 2 ? here.big : k.firm ? here.firm : k.isMade ? here.made : here.wild;
    // Things of a sort grow near each other.
    const start = kind < 8 && kind !== 2 ? hash(kind, place) % list.length : hash(handle, 3) % list.length;
    for (let i = 0; i < list.length; i++) {
      const s = list[(start + (kind < 8 ? i * 3 : i)) % list.length];
      if (!s.by) { s.by = handle; return s; }
    }
    return { ...list[hash(handle) % list.length], by: handle };
  }

  /** Makes the land hold exactly what moment `now` holds. */
  sync(now, quick) {
    const seen = new Set(), t = now.things;
    for (let i = 0; i < t.length; i += T.N) {
      const handle = t[i];
      seen.add(handle);
      let view = this.views.get(handle);
      if (!view) {
        const spot = this.spotFor(handle, t[i + T.KIND], t[i + T.PLACE]);
        const r = (n) => (rand(handle, n) - 0.5) * 0.5, x = spot.x + r(1), z = spot.z + r(2);
        view = { handle, kind: t[i + T.KIND], place: t[i + T.PLACE], spot, x, z, y: this.land.height(x, z) - 0.05, turn: rand(handle, 5) * 6.28, scale: quick ? 1 : 0, gone: false, jolt: 0 };
        this.views.set(handle, view);
      }
      view.left = t[i + T.LEFT];
      view.maker = t[i + T.MAKER];
    }
    for (const view of this.views.values()) {
      if (seen.has(view.handle) || view.gone) continue;
      view.gone = true;
      if (view.spot.by === view.handle) view.spot.by = 0;
      if (quick) this.views.delete(view.handle);
    }
  }

  get(handle, kind, place) {
    const view = this.views.get(handle);
    if (view) return view;
    for (const one of this.views.values()) if (one.kind === kind && one.place === place && !one.gone) return one;
    return null;
  }

  begin() { for (const one of this.meshes.values()) { one.mesh.count = 0; one.mesh.userData.at.length = 0; } }

  put(kind, matrix, what) {
    const { mesh } = this.mesh(kind);
    if (mesh.count >= MOST) return;
    mesh.setMatrixAt(mesh.count++, matrix);
    mesh.userData.at.push(what);
  }

  update(dt) {
    this.standing = [[], [], [], [], [], []];
    for (const view of this.views.values()) {
      view.scale += ((view.gone ? 0 : 1) - view.scale) * Math.min(1, dt * (view.gone ? 11 : 7));
      if (view.gone && view.scale < 0.03) { this.views.delete(view.handle); continue; }
      view.jolt *= Math.max(0, 1 - dt * 6);
      const one = this.mesh(view.kind), pop = view.gone ? view.scale : view.scale * (1 + 0.35 * Math.sin(view.scale * Math.PI)), s = one.size * pop * (0.72 + 0.28 * Math.min(1, view.left));
      q.setFromAxisAngle(up, view.turn + view.jolt * Math.sin(performance.now() * 0.06) * 0.12);
      m.compose(v.set(view.x, view.y, view.z), q, s3.set(s * (1 + view.jolt * 0.06), s * (1 - view.jolt * 0.05), s));
      this.put(view.kind, m, view);
      // What one has to walk around.
      if ((this.h.kinds[view.kind].firm || view.kind === 2) && !view.gone) this.standing[view.place].push(view.x, view.z, s * (view.kind === 2 ? 0.72 : 1) + 0.3);
    }
  }

  end() {
    for (const [k, one] of this.meshes) {
      one.mesh.visible = one.mesh.count > 0;
      one.mesh.instanceMatrix.needsUpdate = true;
      one.mesh.boundingSphere = null;
      // Forms of things that are long gone are let go of.
      if (one.mesh.count) one.idle = 0;
      else if (++one.idle > 1200 && k >= 8) { one.mesh.geometry.dispose(); one.mesh.dispose(); this.group.remove(one.mesh); this.meshes.delete(k); }
    }
  }

  clear() {
    this.views.clear();
    for (const here of this.spots) for (const list of Object.values(here)) for (const s of list) s.by = 0;
  }

  dispose() { for (const one of this.meshes.values()) { one.mesh.geometry.dispose(); one.mesh.dispose(); } this.group.removeFromParent(); }
}
