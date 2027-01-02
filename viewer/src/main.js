// Brings it together: the world lives in a worker, here it is shown. The picture runs a little behind
// the world and can go back to any moment that was lived.
//
// For a game later: nothing here ever changes the world. Whatever a player should be able to do would
// go the other way, as one more message to the worker.
import * as THREE from 'three';
import { MapControls } from 'three/addons/controls/MapControls.js';
import { EffectComposer } from 'three/addons/postprocessing/EffectComposer.js';
import { OutputPass } from 'three/addons/postprocessing/OutputPass.js';
import { RenderPass } from 'three/addons/postprocessing/RenderPass.js';
import { ShaderPass } from 'three/addons/postprocessing/ShaderPass.js';
import { UnrealBloomPass } from 'three/addons/postprocessing/UnrealBloomPass.js';
import { E, History, P } from './history.js';
import { CLEARING, Land, Light, placeAt, sunUniforms } from './land.js';
import { forgetIcons } from './icons.js';
import { DOING, PLACE_NAMES, esc } from './names.js';
import { People } from './people.js';
import { colorOf, forgetShapes } from './shapes.js';
import { Sound } from './sound.js';
import { Sparks } from './sparks.js';
import { Story } from './story.js';
import { Things } from './things.js';
import { Tree } from './tree.js';
import { $, SPEEDS, Ui } from './ui.js';
import workerCode from './sim.worker.js';
import wasm from '../world.wasm';

const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const small = matchMedia('(pointer: coarse)').matches || innerWidth < 760;
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
/** So many seconds the light takes to go round once. */
const DAY = 210;

class Game {
  constructor() {
    this.quality = small ? 1 : 2;
    const gl = (this.gl = new THREE.WebGLRenderer({ canvas: $('#view'), antialias: false, powerPreference: 'high-performance' }));
    this.ratio = Math.min(devicePixelRatio, small ? 1.6 : 2);
    gl.shadowMap.enabled = true;
    gl.shadowMap.type = THREE.PCFShadowMap;
    gl.toneMapping = THREE.ACESFilmicToneMapping;
    gl.toneMappingExposure = 0.92;
    this.scene = new THREE.Scene();
    this.camera = new THREE.PerspectiveCamera(36, 1, 0.5, 1400);
    this.camera.position.set(38, 74, 92);
    const c = (this.controls = new MapControls(this.camera, gl.domElement));
    Object.assign(c, { enableDamping: true, dampingFactor: 0.08, minDistance: 7, maxDistance: 170, maxPolarAngle: 1.45, minPolarAngle: 0.15, zoomToCursor: true, screenSpacePanning: false, rotateSpeed: 0.7 });
    c.target.set(0, 0, 0);
    c.addEventListener('start', () => { this.filming = false; this.fly = null; });
    this.lights = new Light(this.scene, small ? 1536 : 4096);
    this.sparks = new Sparks(this.scene);
    const ring = (this.ring = new THREE.Mesh(new THREE.RingGeometry(0.72, 0.9, 40).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: '#ff7f5e', transparent: true, depthWrite: false, depthTest: false, toneMapped: false })));
    ring.renderOrder = 4;
    ring.visible = false;
    this.scene.add(ring);
    const target = new THREE.WebGLRenderTarget(4, 4, { type: THREE.HalfFloatType, samples: small ? 2 : 4 });
    this.composer = new EffectComposer(gl, target);
    this.composer.addPass(new RenderPass(this.scene, this.camera));
    this.bloom = new UnrealBloomPass(new THREE.Vector2(256, 256), 0.3, 0.6, 0.92);
    this.composer.addPass(this.bloom);
    this.composer.addPass(new OutputPass());
    this.composer.addPass(new ShaderPass({
      uniforms: { tDiffuse: { value: null } },
      vertexShader: 'varying vec2 vUv; void main(){ vUv = uv; gl_Position = projectionMatrix*modelViewMatrix*vec4(position,1.); }',
      fragmentShader: 'varying vec2 vUv; uniform sampler2D tDiffuse; void main(){ vec4 c = texture2D(tDiffuse, vUv); float g = dot(c.rgb, vec3(.3,.59,.11)); c.rgb = mix(vec3(g), c.rgb, 1.1); float d = length((vUv-.5)*vec2(1.05,.9)); c.rgb *= 1. - .42*smoothstep(.38,.85,d); gl_FragColor = c; }',
    }));
    this.t = 0; this.applied = 0; this.begun = 0; this.speed = 1; this.playing = true; this.light = 'pass'; this.colorBy = 'line'; this.filming = true; this.titled = true;
    this.dayAt = 0.33;
    this.time = 0;
    this.at3 = new THREE.Vector3();
    this.skipTo = 0;
    this.asked = 0;
    this.run = 0;
    this.sound = new Sound();
    this.sounding = false;
    this.ui = new Ui(this);
    this.tree = new Tree(this);
    this.labels = Array.from({ length: 14 }, () => { const d = document.createElement('div'); d.hidden = true; $('#labels').append(d); return d; });
    this.hands();
    this.fit();
    addEventListener('resize', () => this.fit());
    this.worker = new Worker(URL.createObjectURL(new Blob([workerCode], { type: 'text/javascript' })));
    this.worker.onmessage = ({ data }) => this.hear(data);
    this.worker.onerror = (e) => this.oops(`The world could not be started: ${e.message}`);
    this.worker.postMessage({ wasm });
    let then = performance.now();
    gl.setAnimationLoop((now) => {
      const dt = Math.min(0.1, Math.max(0, (now - then) / 1000));
      then = now;
      try { this.frame(dt); } catch (e) { gl.setAnimationLoop(null); this.oops(`Something went wrong while drawing: ${e.message}`); throw e; }
    });
  }

  oops(text) { const o = $('#oops'); o.textContent = text; o.style.display = 'block'; }

  fit() {
    const w = innerWidth, h = innerHeight;
    this.gl.setPixelRatio(this.ratio);
    this.gl.setSize(w, h, false);
    this.composer.setPixelRatio(this.ratio);
    this.composer.setSize(w, h);
    this.camera.aspect = w / h;
    this.camera.fov = w < h ? 52 : 36;
    this.camera.updateProjectionMatrix();
    this.sparks.mat.uniforms.uScale.value = (h * this.ratio) / (2 * Math.tan((this.camera.fov * Math.PI) / 360));
  }

  /** A new land, with nobody having done anything yet. */
  settle(o) {
    this.how = o;
    this.recording = false;
    this.run += 1;
    this.h = null;
    this.worker.postMessage({ run: this.run, settle: o });
  }

  hear(d) {
    if (d.ready !== undefined) {
      if (d.ready !== (6 | (6 << 8) | (8 << 16) | (10 << 24))) this.oops('This page and the world in it do not fit together. Run viewer/build.sh again.');
      this.boot();
      return;
    }
    if (d.run !== this.run) return;
    if (d.grows) this.found(this.how.seed, d.grows, small ? 4000 : 9000);
    for (const m of d.moments) this.live(m);
    if (this.h.last === 0) this.show(0);
  }

  found(seed, grows, most) {
    for (const x of [this.land, this.things, this.people]) x?.dispose();
    forgetIcons();
    forgetShapes();
    this.h = new History(seed, grows, most);
    this.story = new Story(this.h);
    this.land = new Land(seed, this.quality);
    this.scene.add(this.land.group);
    this.things = new Things(this.h, this.land, this.scene);
    this.people = new People(this.h, this.land, this.things, this.scene);
    this.people.colorBy = this.colorBy;
    this.t = this.applied = this.begun = this.asked = this.skipTo = 0;
    this.chosen = null;
    this.follow = false;
    this.ui.fed = -1;
    this.bannered = 0;
  }

  live(list) { this.story.read(this.h.add(list)); }

  boot() {
    const named = /^#world-(\d+)$/.exec(location.hash), hot = window.claude?.hot;
    const go = (was) => {
      if (was?.seed !== undefined) { this.settle(was); this.enter(); this.goTo(was.tick); return; }
      if (named) $('#seed').value = named[1];
      this.settle(this.form());
    };
    hot?.snapshot?.(() => (this.titled || this.recording ? {} : { ...this.how, tick: this.applied }));
    if (hot?.ready) hot.ready(go); else go(hot?.data);
  }

  form() { const n = (q, most) => clamp(Math.round(+$(q).value || 0), 0, most); return { seed: n('#seed', 999999999), luck: n('#luck', 9999), who: +$('#who').value, ideal: $('#ideal').checked }; }

  /** From the title into the world. */
  enter() {
    this.titled = false;
    $('#title').classList.add('off');
    $('#hud').hidden = false;
    document.body.classList.remove('bare');
    this.filming = false;
    this.playing = true;
    this.setSpeed(1);
    this.fly = { x: 0, z: 2, far: innerWidth < innerHeight ? 138 : 112, tilt: 0.82, until: 3 };
  }

  title() { this.titled = true; this.filming = true; this.select(null); this.tree.close(); $('#title').classList.remove('off'); $('#hud').hidden = true; }

  setSpeed(k) { this.speed = k; this.playing = true; }

  toggle() { this.playing = !this.playing; }

  film() { this.filming = !this.filming; this.shot = 0; this.follow = false; }

  bare() { document.body.classList.toggle('bare'); }

  sound$() { this.sounding = !this.sounding; if (this.sounding) this.sound.start(); else this.sound.stop(); }

  /** To any moment. If it has not been lived yet, it is lived first. */
  goTo(t) {
    t = Math.max(0, Math.round(t));
    const { h } = this;
    if (!h || t > h.last) { this.skipTo = this.recording ? 0 : t; if (this.recording && h) this.show(h.last); return; }
    this.skipTo = 0;
    this.show(t);
  }

  show(t) {
    const m = this.h.moments[t];
    const far = Math.abs(t - this.applied) > 8;
    this.t = t;
    this.applied = this.begun = t;
    this.things.clear();
    this.things.sync(m, true);
    this.people.clear();
    this.people.state(m, true);
    this.bannered = this.story.told.findLastIndex((e) => e.tick <= t) + 1;
    this.ui.fed = -1;
    if (far) this.land.retrace(this.h, t);
  }

  /** Lets what is shown go on, and asks for more of the world in time. */
  advance(dt) {
    const { h } = this, rate = this.titled ? 1.8 : SPEEDS[this.speed][1];
    if (this.skipTo) {
      if (h.last >= this.skipTo) this.goTo(this.skipTo);
      else if (h.full) this.goTo(h.last);
    } else if (this.playing) this.t = Math.min(this.t + dt * rate, Math.max(this.t, h.last - 0.001));
    const last = h.moments[h.last], want = Math.max(this.skipTo, Math.ceil(this.t + rate * 2.5 + 24));
    if (!this.recording && !h.full && want > this.asked && last.people.length) this.worker.postMessage({ until: (this.asked = want) });
    if (this.skipTo && !last.people.length) this.goTo(h.last);
    const now = Math.floor(this.t), part = this.t - now, few = now - this.applied < 4;
    while (this.applied < now) { this.applied += 1; if (few || this.applied === now) this.happen(h.moments[this.applied], rate); }
    if (this.begun <= now && h.moments[now + 1]) { this.begun = now + 1; if (this.applied <= now) this.people.begin(h.moments[now + 1], 1 / rate); }
    if (part > 0.52 && this.applied === now && h.moments[now + 1]) { this.applied = now + 1; this.happen(h.moments[now + 1], rate); }
  }

  /** What people did in this moment comes about. */
  happen(m, rate) {
    const { people, things, sparks, h } = this, before = people.actors, much = rate > 40 ? 0.12 : rate > 10 ? 0.4 : 1;
    const e = m.events, done = new Set();
    for (let i = 0; i < e.length; i += E.N) {
      const deed = e[i + E.DEED], a = before.get(e[i + E.WHO]), b = before.get(e[i + E.WHOM]), became = e[i + E.BECAME], amount = e[i + E.AMOUNT], kind = e[i + E.KIND];
      if (!a || (much < 1 && Math.random() > much)) continue;
      const fx = a.x + 0.7 * Math.sin(a.yaw), fz = a.z + 0.7 * Math.cos(a.yaw), y = a.y + 1.1;
      if (deed === 4) {
        const made = h.kinds[became], c = '#' + colorOf(made).getHexString();
        sparks.burst(fx, y, fz, c, 10 + 2 * Math.min(8, made.steps), 0.8 + 0.06 * Math.min(8, made.steps));
        if (made.firm) sparks.ring(fx, a.y, fz, c);
        this.sound.note(made.steps, 0.09);
      } else if (deed === 5 && became >= 0) {
        sparks.burst(fx, y - 0.3, fz, '#ffd08a', h.kinds[kind].big ? 16 : 8, h.kinds[kind].big ? 1.2 : 0.7);
        const key = `${e[i + E.PLACE]}:${e[i + E.WHOM]}`;
        if (h.kinds[kind].big && !done.has(key)) { done.add(key); sparks.ring(fx, a.y, fz, '#ff9a6b', 3.4); this.sound.note(5, 0.12, 2); this.sound.note(8, 0.1, 2); }
      } else if (deed === 5) {
        if (a.target?.handle) a.target.jolt = 1;
        sparks.burst(fx, y - 0.2, fz, '#cbb893', 3, 0.5);
      } else if (deed === 3) sparks.burst(a.x + 0.3 * Math.sin(a.yaw), a.y + 1.5, a.z + 0.3 * Math.cos(a.yaw), amount > 0 ? '#9be58a' : '#ff4f4f', amount > 0 ? 4 : 9, 0.4);
      else if (deed === 2 && b) { sparks.arc(a, b, '#ffd76a', 14); this.sound.note(3, 0.07); }
      else if (deed === 1 && b) { if (amount > 0) sparks.arc(b, a, '#ff4f4f', 12, 1.1); sparks.burst((a.x + b.x) / 2, y, (a.z + b.z) / 2, '#ff6a5a', 7, 0.6); }
      else if (deed === 7 && b) sparks.arc(a, b, '#8fb0ff', 9, 1.9);
    }
    things.sync(m, false);
    people.state(m, false);
    for (let i = 0; i < m.people.length; i += P.N) {
      const p = h.folk.get(m.people[i]);
      if (p.came === m.tick && m.tick > 0) { const a = people.actors.get(p.id); sparks.ring(a.x, a.y + 0.6, a.z, '#ff9fc6', 1.3); this.sound.note(9, 0.06, 1.8); }
    }
    // The large moments are written across the sky.
    const { told } = this.story;
    let big = null;
    while (this.bannered < told.length && told[this.bannered].tick <= m.tick) { const e2 = told[this.bannered++]; if (e2.weight === 3) big = e2; if (e2.weight >= 2) this.last = { ...e2, at: this.time }; }
    if (big && !this.titled) this.ui.banner(big);
    if (rate > 10 && m.tick % 12 === 0) this.land.heal(1); else if (m.tick % 40 === 0) this.land.heal(1);
  }

  select(what, go) {
    this.chosen = what;
    if (!what || what.type !== 'person') this.follow = false;
    if (go && what?.type === 'person') {
      const a = this.people.actors.get(what.id);
      if (a) { this.filming = false; this.follow = true; this.fly = { who: a, far: Math.min(30, this.far()), until: 1.6 }; }
    }
    if (what?.type === 'place') { const [x, z] = placeAt(what.p); this.filming = false; this.fly = { x, z, far: 44, until: 1.8 }; }
    if (this.h) this.ui.card(true);
  }

  far() { return this.camera.position.distanceTo(this.controls.target); }

  hands() {
    const view = this.gl.domElement, ray = (this.ray = new THREE.Raycaster()), at = new THREE.Vector2();
    const aim = (e) => { at.set((e.clientX / innerWidth) * 2 - 1, 1 - (e.clientY / innerHeight) * 2); ray.setFromCamera(at, this.camera); };
    const who = () => { const hit = ray.intersectObject(this.people.touch)[0]; return hit ? [this.people.at[hit.instanceId], hit.distance] : null; };
    let from = null;
    view.addEventListener('pointerdown', (e) => { from = [e.clientX, e.clientY]; });
    view.addEventListener('pointerup', (e) => {
      if (!from || !this.h || this.titled || Math.hypot(e.clientX - from[0], e.clientY - from[1]) > 7) return;
      aim(e);
      const person = who(), thing = ray.intersectObjects(this.things.group.children.filter((m) => m.count))[0], ground = ray.intersectObject(this.land.surface)[0];
      const close = ground?.distance ?? 1e9;
      if (person && person[1] < close + 1.5 && (!thing || person[1] < thing.distance + 0.8)) return this.select({ type: 'person', id: person[0].id });
      if (thing && thing.distance < close + 0.5) {
        const view_ = thing.object.userData.at[thing.instanceId];
        return this.select({ type: 'kind', k: view_.kind ?? view_.holds, view: view_.handle ? view_ : null });
      }
      if (ground) for (let p = 0; p < 6; p++) { const [x, z] = placeAt(p); if (Math.hypot(ground.point.x - x, ground.point.z - z) < CLEARING) return this.far() < 60 && this.chosen ? this.select(null) : this.select({ type: 'place', p }); }
      return this.select(null);
    });
    view.addEventListener('pointermove', (e) => { this.hover = e.pointerType === 'mouse' && !e.buttons ? [e.clientX, e.clientY] : null; });
    view.addEventListener('pointerleave', () => { this.hover = null; });
    this.over = () => {
      if (!this.hover || !this.people || this.titled) return null;
      aim({ clientX: this.hover[0], clientY: this.hover[1] });
      return who()?.[0] ?? null;
    };
    addEventListener('keydown', (e) => {
      if (/INPUT|SELECT/.test(e.target.tagName) || e.metaKey || e.ctrlKey || this.titled) return;
      const k = e.key.toLowerCase(), does = { c: () => this.film(), h: () => this.bare(), m: () => this.sound$(), t: () => (this.tree.isOpen ? this.tree.close() : this.tree.open()), f: () => { if (this.chosen?.type === 'person') this.follow = !this.follow; }, escape: () => ($('#menu').classList.contains('on') ? $('#menu').classList.remove('on') : this.tree.isOpen ? this.tree.close() : this.select(null)), arrowright: () => { this.playing = false; this.goTo(this.applied + 1); }, arrowleft: () => { this.playing = false; this.goTo(this.applied - 1); } }[k];
      if (k === ' ' && e.target.tagName !== 'BUTTON') { e.preventDefault(); this.toggle(); } else if (k >= '1' && k <= '5') this.setSpeed(+k - 1); else does?.();
    });
    $('#new').addEventListener('submit', (e) => {
      e.preventDefault();
      const o = this.form(), was = this.how;
      if (this.h && !this.recording && was && ['seed', 'luck', 'who', 'ideal'].every((k) => was[k] === o[k])) this.goTo(0); else this.settle(o);
      this.enter();
    });
    $('#file').addEventListener('change', async (e) => { const f = e.target.files[0]; e.target.value = ''; if (f) this.replay(f).catch((x) => this.oops(`This recording could not be read: ${x.message}`)); });
  }

  /** A run written down by `cargo run -p watch --example record`. */
  async replay(file) {
    const body = file.name.endsWith('.gz') ? file.stream().pipeThrough(new DecompressionStream('gzip')) : file.stream(), all = await new Response(body).arrayBuffer(), head = new Uint32Array(all, 0, 2);
    if (head[0] !== 0x31575741) throw new Error('it does not begin as a recording does');
    this.run += 1;
    this.recording = true;
    this.found(head[1], new Float32Array(all.slice(8, 8 + 144)), Infinity);
    for (let at = 152; at + 4 <= all.byteLength;) { const n = new Uint32Array(all, at, 1)[0]; if (at + 4 + 4 * n > all.byteLength) break; this.live(new Float32Array(all, at + 4, n)); at += 4 + 4 * n; }
    $('#oops').style.display = 'none';
    this.show(0);
    this.enter();
  }

  /** Where the camera is going by itself: to what happened last, or to somebody at random. */
  direct(dt) {
    const c = this.controls, cam = this.camera;
    if (this.filming) {
      this.shot = (this.shot ?? 0) - dt;
      if (this.shot <= 0) {
        this.shot = this.titled ? 14 : 9;
        const fresh = this.last && this.time - this.last.at < 9 ? this.last : null, a = fresh?.who && this.people.actors.get(fresh.who), all = [...this.people.actors.values()].filter((x) => !x.carried);
        const who = a ?? all[Math.floor(Math.random() * all.length)];
        if (this.titled || Math.random() < 0.2 || !who) this.fly = { x: 0, z: this.titled ? 16 : 4, far: this.titled ? 104 : 96, tilt: this.titled ? 0.94 : 0.85, until: 1e9, turn: 0.035 };
        else this.fly = { who, far: 15 + Math.random() * 20, tilt: 0.95 + Math.random() * 0.3, until: 1e9, turn: (Math.random() - 0.5) * 0.14 };
        this.last = null;
      }
    }
    const f = this.fly, chosen = this.follow && this.chosen?.type === 'person' ? this.people.actors.get(this.chosen.id) : null, who = f?.who ?? chosen;
    if (!f && !chosen) return;
    const k = 1 - Math.exp(-dt * (chosen && !f ? 6 : 1.9)), to = who ? new THREE.Vector3(who.x, who.y + 1.2, who.z) : new THREE.Vector3(f.x, 1, f.z), off = cam.position.clone().sub(c.target), s = new THREE.Spherical().setFromVector3(off);
    c.target.lerp(to, k);
    if (f) {
      s.radius += (f.far - s.radius) * k;
      if (f.tilt) s.phi += (f.tilt - s.phi) * k;
      s.theta += still ? 0 : (f.turn ?? 0) * dt;
      f.until -= dt;
      if (f.until < 0) this.fly = null;
    }
    cam.position.copy(c.target).add(off.setFromSpherical(s));
  }

  tags(over) {
    const list = [], far = this.far(), chosen = this.chosen?.type === 'person' ? this.people.actors.get(this.chosen.id) : null;
    const add = (a, me, more) => { if (a && !list.some((x) => x.a === a)) list.push({ a, text: esc(a.p.name) + (more ? ` <small>${more}</small>` : ''), me }); };
    if (!this.titled) {
      const doing = (a) => (a && !a.carried && a.pose !== 'lie' ? DOING[a.deed] : '');
      add(chosen, true, doing(chosen));
      add(over, false, doing(over));
      if (far < 30) [...this.people.actors.values()].filter((a) => !a.carried).map((a) => [a, this.camera.position.distanceTo(this.at3.set(a.x, a.y, a.z))]).sort((a, b) => a[1] - b[1]).slice(0, 9).forEach(([a, d]) => { if (d < far * 1.5) add(a); });
      if (far > 62) for (let p = 0; p < 6; p++) { const [x, z] = placeAt(p); list.push({ a: { x: x * 1.3, z: z * 1.3, height: 5 }, text: PLACE_NAMES[p] }); }
    }
    this.labels.forEach((d, k) => {
      const one = list[k];
      if (!one) { d.hidden = true; return; }
      const v = this.at3.set(one.a.x, one.a.height + 0.35, one.a.z).project(this.camera);
      d.hidden = v.z > 1;
      if (d.innerHTML !== one.text) d.innerHTML = one.text;
      d.className = one.me ? 'me' : '';
      d.style.transform = `translate(${(((v.x + 1) / 2) * innerWidth).toFixed(1)}px,${(((1 - v.y) / 2) * innerHeight).toFixed(1)}px) translate(-50%,-100%)`;
    });
  }

  frame(dt) {
    this.time += dt;
    sunUniforms.uTime.value = this.time;
    if (this.h?.moments.length) {
      this.advance(dt);
      this.direct(dt);
      const lively = this.playing ? dt : Math.min(dt, 0.02);
      this.things.begin();
      this.people.update(lively, this.time, this.sparks);
      this.things.update(dt);
      this.things.end();
      this.sparks.update(dt);
      if ((this.tickUi = (this.tickUi ?? 0) + dt) > 0.16) { this.tickUi = 0; this.land.flush(); if (!this.titled) this.ui.refresh(); }
      const c = this.controls;
      c.update();
      // Neither into the ground nor out to sea.
      const t = c.target, r = Math.hypot(t.x, t.z);
      if (r > 70) { t.x *= 70 / r; t.z *= 70 / r; }
      const low = this.land.height(this.camera.position.x, this.camera.position.z) + 1.2;
      if (this.camera.position.y < Math.max(low, 0.8)) this.camera.position.y = Math.max(low, 0.8);
      const a = this.chosen?.type === 'person' ? this.people.actors.get(this.chosen.id) : null, v = this.chosen?.view;
      const mark = a ?? (v && !v.gone ? v : null);
      this.ring.visible = !!mark && !this.titled;
      if (mark) { const s = (a ? 1 : 1.5) * (1 + 0.07 * Math.sin(this.time * 4)) * Math.max(1, this.far() / 42); this.ring.position.set(mark.x, mark.y + 0.12, mark.z); this.ring.scale.set(s, 1, s); }
      this.tags(this.over());
    }
    // On a phone the card covers the lower half: what one looks at moves up.
    const lift = innerWidth <= 760 && this.chosen && !this.titled ? 0.2 * innerHeight : 0;
    if (Math.abs(lift - (this.lift ?? 0)) > 0.5) { this.lift = (this.lift ?? 0) + (lift - (this.lift ?? 0)) * Math.min(1, dt * 7); this.camera.setViewOffset(innerWidth, innerHeight, 0, this.lift, innerWidth, innerHeight); }
    if (this.light === 'pass') this.dayAt = (this.dayAt + dt / DAY) % 1;
    else { const to = { day: 0.42, dusk: 0.785, night: 0.02 }[this.light]; let d = to - this.dayAt; if (d > 0.5) d -= 1; if (d < -0.5) d += 1; this.dayAt = (this.dayAt + d * Math.min(1, dt * 1.6) + 1) % 1; }
    this.lights.set(this.dayAt, { x: this.controls.target.x, z: this.controls.target.z, far: this.far() });
    const night = sunUniforms.uNight.value;
    this.bloom.strength = 0.2 + 0.16 * night;
    this.bloom.threshold = 0.95 - 0.3 * night;
    this.gl.toneMappingExposure = 0.92 + 0.3 * night;
    this.composer.render(dt);
    this.spare(dt);
  }

  /** On slow machines the picture gets simpler, step by step. */
  spare(dt) {
    if (navigator.webdriver || document.hidden) return;
    this.slow = (this.slow ?? 1 / 60) * 0.98 + dt * 0.02;
    if (this.time < (this.calm ?? 5) || this.slow < 1 / 32 || (this.worse ?? 0) > 3) return;
    this.calm = this.time + 4;
    this.slow = 1 / 60;
    this.worse = (this.worse ?? 0) + 1;
    if (this.worse === 1 || this.worse === 3) { this.ratio = Math.max(0.7, this.ratio * 0.7); this.fit(); }
    else if (this.worse === 2) this.bloom.enabled = false;
    else this.lights.sun.castShadow = false;
  }
}

try { window.game = new Game(); } catch (e) { $('#oops').textContent = `This needs WebGL 2, and it could not be started here: ${e.message}`; $('#oops').style.display = 'block'; }
