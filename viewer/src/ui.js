// Everything that is written on top of the picture.
import { E, P, T, TH } from './history.js';
import { a_, DEEDS, DOING, esc, nice, PLACE_NAMES, TRAIT_WORDS, WHO } from './names.js';
import { DEED_COLORS } from './people.js';
import { iconOf } from './icons.js';

export const $ = (q, of = document) => of.querySelector(q);
const I = {
  play: '<path d="M7 4.5v15l12-7.5z"/>', pause: '<path d="M6 4h4.5v16H6zM13.5 4H18v16h-4.5z"/>', film: '<rect x="3" y="6.500" width="12" height="11" rx="2.500"/><path d="m15 10.500 6-3v9l-6-3"/>',
  tree: '<circle cx="5" cy="6" r="2.200"/><circle cx="5" cy="18" r="2.200"/><circle cx="12.500" cy="12" r="2.200"/><circle cx="20" cy="12" r="2"/><path d="M7 7.200 10.700 10.700M7 16.800l3.700-3.500M14.700 12H18"/>',
  eye: '<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="2.800"/>', sound: '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4 4 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11"/>',
  world: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>', x: '<path d="M6 6l12 12M18 6 6 18"/>', skip: '<path d="M5 5v14l8-7zM13 5v14l8-7z"/>', hide: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>',
};
export const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${I[n]}</svg>`;
export const SPEEDS = [['1×', 0.6], ['3×', 1.8], ['10×', 6], ['30×', 18], ['100×', 60]];
export const COLORS = [['line', 'Family, by the mother’s side'], ['deed', 'What they are doing'], ['well', 'How well they are'], ['generation', 'Generation'], ['knows', 'How much they remember']];
const LIGHTS = [['pass', 'Day and night pass'], ['day', 'Always day'], ['dusk', 'Always evening'], ['night', 'Always night']];
const FEED = { come: '#b4cbc2', born: '#f2a9c4', die: '#9fb0c9', make: '#ffb26b', work: '#ffb26b', together: '#ff7f5e', give: '#f5d76e', take: '#e5484d', show: '#a7b8ff', heir: '#8fe0cb', lost: '#7f8f99', many: '#7fd18a' };

const meter = (name, v, c, middle) => `<div class="meter"><span>${name}</span><i>${middle ? '<s></s>' : ''}<u style="width:${(100 * Math.min(1, Math.max(0, v))).toFixed(0)}%;--c:${c}"></u></i></div>`;

export class Ui {
  constructor(game) {
    this.g = game;
    this.everything = false;
    this.fed = -1;
    this.down = false;
    $('#tools').innerHTML = `<button data-do="film" title="Let the camera go where something happens (C)">${icon('film')}<span class="t">Camera</span></button><button data-do="tree" title="What they have made (T)">${icon('tree')}<span class="t">What they made</span></button><button data-do="menu" title="Colours and light">${icon('eye')}<span class="t">View</span></button><button data-do="sound" title="Sound (M)" aria-label="Sound" aria-pressed="false">${icon('sound')}</button><button data-do="bare" title="Hide everything but the land (H)" aria-label="Hide everything but the land">${icon('hide')}</button><button data-do="title" title="Another world" aria-label="Another world">${icon('world')}</button>`;
    $('#speeds').innerHTML = SPEEDS.map(([n], k) => `<button data-speed="${k}" title="Speed (${k + 1})">${n}</button>`).join('');
    $('#skip').innerHTML = `${icon('skip')}<span class="t">300 on</span>`;
    $('#skip').title = 'Jump 300 moments ahead';
    $('#who').innerHTML = WHO.map(([n], k) => `<option value="${k}">${n}</option>`).join('');
    for (const x of document.querySelectorAll('.sheet .x')) x.innerHTML = icon('x');
    const why = () => { $('#why').textContent = `${WHO[$('#who').value][1]} ${$('#ideal').checked ? 'Things hold together more often, and what stays in its place helps more.' : 'Nature is as varied and as hard as it comes.'} The same number is always the same land. What becomes of it is a run of its own: a browser rounds a little differently from the experiments.`; };
    $('#who').oninput = $('#ideal').oninput = why;
    why();
    document.addEventListener('pointerdown', () => { this.down = true; });
    document.addEventListener('pointerup', () => setTimeout(() => { this.down = false; }, 30));
    document.addEventListener('pointercancel', () => { this.down = false; });
    document.addEventListener('click', (e) => this.click(e));
    this.chart = $('#time canvas');
    const time = $('#time');
    const at = (e) => { const b = time.getBoundingClientRect(); return Math.round(((e.clientX - b.left) / b.width) * this.span()); };
    let drag = false;
    time.addEventListener('pointerdown', (e) => { drag = true; time.setPointerCapture(e.pointerId); this.g.goTo(at(e)); });
    time.addEventListener('pointermove', (e) => { if (drag) this.g.goTo(at(e)); this.hint(at(e), e); });
    for (const n of ['pointerup', 'pointercancel']) time.addEventListener(n, () => { drag = false; });
    time.addEventListener('pointerleave', () => { $('#tip').style.display = 'none'; });
    this.menu();
  }

  span() { return Math.max(600, Math.ceil((this.g.h?.last ?? 0) / 300 + 0.15) * 300); }

  click(e) {
    const t = e.target.closest('[data-who],[data-kind],[data-do],[data-speed],[data-color],[data-light],[data-go],.x,#all,#play,#skip,#tree-all');
    if (!t) { if (!e.target.closest('#menu')) $('#menu').classList.remove('on'); return; }
    const d = t.dataset, { g } = this;
    if (t.id === 'play') g.toggle();
    else if (t.id === 'skip') g.goTo(Math.floor(g.t) + 300);
    else if (t.id === 'all') { this.everything = !this.everything; t.setAttribute('aria-pressed', this.everything); t.textContent = this.everything ? 'Only what stands out' : 'Show everything'; this.fed = -1; }
    else if (t.id === 'tree-all') g.tree.toggleAll(t);
    else if (t.closest('.sheet') && t.classList.contains('x')) g.tree.close();
    else if (t.classList.contains('x')) g.select(null);
    else if (d.who) { g.tree.close(); g.select({ type: 'person', id: +d.who }, true); }
    else if (d.kind) { if (t.closest('#tree')) g.tree.pick(+d.kind, !!t.closest('#net')); else g.select({ type: 'kind', k: +d.kind }); }
    else if (d.speed) g.setSpeed(+d.speed);
    else if (d.color) { g.people.colorBy = g.colorBy = d.color; this.menu(); }
    else if (d.light) { g.light = d.light; this.menu(); }
    else if (d.go) { if (d.go === 'follow') g.follow = !g.follow; if (d.go === 'tree') g.tree.open(g.chosen?.k); this.card(true); }
    else if (d.do === 'tree') { if (g.tree.isOpen) g.tree.close(); else g.tree.open(); }
    else if (d.do === 'sound') g.sound$();
    else if (d.do === 'menu') { $('#menu').classList.toggle('on'); }
    else if (d.do) g[d.do]?.();
  }

  menu() {
    const { g } = this, by = g.colorBy ?? 'line', light = g.light ?? 'pass';
    $('#menu').innerHTML = `<h3>Clothes show</h3>${COLORS.map(([k, n]) => `<button data-color="${k}" aria-pressed="${k === by}">${n}</button>`).join('')}<h3>Light</h3>${LIGHTS.map(([k, n]) => `<button data-light="${k}" aria-pressed="${k === light}">${n}</button>`).join('')}`;
    const grad = (a, b, c) => `<span>${a}</span><span class="grad" style="background:linear-gradient(90deg,${c})"></span><span>${b}</span>`;
    const key = { deed: DOING.map((n, k) => `<span><i class="dot" style="background:${DEED_COLORS[k]}"></i>${n}</span>`).join(''), well: grad('badly', 'well', 'hsl(356 60% 52%),hsl(60 60% 52%),hsl(151 60% 52%)'), generation: grad('the first', 'later', 'hsl(223 55% 35%),hsl(124 55% 52%),hsl(25 55% 70%)'), knows: grad('little', 'much', 'hsl(187 25% 20%),hsl(187 75% 75%)') }[by];
    $('#key').innerHTML = key ?? '';
    $('#key').classList.toggle('on', !!key);
  }

  hint(t, e) {
    const tip = $('#tip'), s = this.g.story?.stats[t];
    tip.style.display = 'block';
    tip.style.left = `${Math.min(innerWidth - 90, Math.max(90, e.clientX))}px`;
    tip.style.top = `${$('#time').getBoundingClientRect().top}px`;
    tip.innerHTML = s ? `Moment ${nice(t)}<small>${s.count} people, deepest thing in use: ${s.deep} ${s.deep === 1 ? 'step' : 'steps'}</small>` : `Moment ${nice(Math.max(0, t))}<small>not lived yet, click to go there</small>`;
  }

  /** Called a few times a second. */
  refresh() {
    const { g } = this, { h, story } = g, now = g.applied, m = h.moments[now], s = story.stats[now];
    if (!m) return;
    const set = (q, v) => { const e = $(q); if (e.textContent !== v) e.textContent = v; };
    set('#world', g.recording ? `World ${h.seed}, recorded` : `World ${h.seed}`);
    set('#moment', h.full && now >= h.last - 1 ? `Moment ${nice(m.tick)}, as far as this device can keep` : g.skipTo ? `Living on to moment ${nice(g.skipTo)}: ${nice(h.last)}` : `Moment ${nice(m.tick)}, ${(m.tick / h.lifespan).toFixed(1)} lifetimes`);
    set('#f-people', String(s.count));
    let gen = 0;
    for (let i = 0; i < m.people.length; i += P.N) gen = Math.max(gen, h.folk.get(m.people[i]).generation);
    set('#f-gen', String(gen)); set('#f-deep', String(s.deep)); set('#f-dead', `${Math.round(100 * s.dead)}%`);
    const play = $('#play'), on = g.playing ? 'pause' : 'play';
    if (play.dataset.is !== on) { play.dataset.is = on; play.innerHTML = icon(on); play.setAttribute('aria-label', on === 'play' ? 'Play' : 'Pause'); play.title = 'Play or pause (space)'; }
    for (const b of document.querySelectorAll('[data-speed]')) b.setAttribute('aria-pressed', +b.dataset.speed === g.speed);
    $('[data-do=film]').setAttribute('aria-pressed', g.filming);
    $('[data-do=sound]').setAttribute('aria-pressed', g.sounding);
    this.feed(now);
    this.card();
    this.draw();
  }

  feed(now) {
    const all = this.g.story.told;
    let n = all.length;
    while (n > 0 && all[n - 1].tick > now) n--;
    if (n === this.fed || this.down) return;
    this.fed = n;
    const list = [];
    for (let i = n - 1; i >= 0 && list.length < (this.everything ? 60 : 14); i--) if (this.everything || all[i].weight > 0) list.push(all[i]);
    $('#feed ol').innerHTML = list.map((e) => `<li class="w${e.weight}" style="--c:${FEED[e.kind]}">${e.text}<time>${nice(e.tick)}</time></li>`).join('');
  }

  banner(e) {
    const b = $('#banner');
    clearTimeout(this.hiding);
    b.innerHTML = e.text;
    b.classList.add('on');
    this.hiding = setTimeout(() => b.classList.remove('on'), 5200);
  }

  deedWords(deed, to, which, kind) {
    const { h } = this.g, verb = DEEDS[deed] ?? 'nothing';
    if (to === 1) return `${verb} ${esc(h.kinds[kind]?.name ?? 'something')}`;
    if (to === 2) { const p = h.folk.get(which), n = esc(p?.name ?? 'somebody'); return deed === 1 ? `take from ${n}` : deed === 2 ? `give to ${n}` : deed === 7 ? `show ${n} something` : `${verb} ${n}`; }
    if (to === 3) return `go to ${PLACE_NAMES[which].toLowerCase()}`;
    return deed === 3 ? 'eat what is in hand' : deed === 2 ? 'put down what is in hand' : verb;
  }

  card(force) {
    const c = $('#card'), { g } = this, { h, chosen } = g;
    document.body.classList.toggle('picked', !!chosen);
    if (!chosen) { c.hidden = true; return; }
    if (this.down && !force) return;
    const was = c.hidden ? 0 : c.scrollTop;
    c.hidden = false;
    c.innerHTML = `<button class="x" aria-label="Close">${icon('x')}</button>` + (chosen.type === 'person' ? this.person(chosen.id) : chosen.type === 'kind' ? this.kind(chosen.k) : this.place(chosen.p));
    c.scrollTop = was;
  }

  person(id) {
    const { g } = this, { h } = g, p = h.folk.get(id), m = h.moments[g.applied], i = h.find(m, id), name = (k) => { const q = h.folk.get(k); return q ? `<b data-who="${k}">${esc(q.name)}</b>` : 'unknown'; };
    const hue = `hsl(${(h.hue(p.line) * 360).toFixed(0)} 58% 55%)`;
    let out = `<h2><span class="dot" style="background:${hue}"></span>${esc(p.name)}</h2>`;
    const came = p.generation === 0 ? 'One of those who came first' : `Child of ${name(p.mother)} and ${name(p.father)}`;
    if (i < 0) {
      out += `<p>${came}.</p><p>${p.died >= 0 && p.died <= g.applied ? `Died ${p.how} in moment ${nice(p.died)}, after ${nice(p.died - Math.max(0, p.born))} moments${p.born < 0 ? ' here' : ''}.` : 'Not born yet.'}</p>`;
    } else {
      const r = m.people.subarray(i, i + P.N), age = r[P.AGE], stage = r[P.CARRIED] ? 'carried by ' + name(r[P.CARRIED]) : age < 0.2 ? 'a child' : age > 0.72 ? 'old' : 'grown';
      out += `<p>${came}. Generation ${p.generation}, ${stage}, ${nice(m.tick - p.born)} moments old.</p>
        <div class="row"><button class="pill" data-go="follow" aria-pressed="${!!g.follow}">${g.follow ? 'Following' : 'Follow'}</button></div>
        <h3>Body</h3>${meter('Fed', r[P.ENERGY], '#f0b64f')}${meter('Strength', r[P.STRENGTH], '#8fe0cb')}${meter('Unhurt', r[P.BODY], '#ff8a73')}`;
      const k = r[P.HOLDS];
      if (k >= 0) out += `<div class="sum">Holds <button data-kind="${k}"><img alt="" src="${iconOf(k, h)}">${esc(h.kinds[k].name)}</button></div>`;
      out += `<h3>Weighing what to do</h3>${this.thoughts(id)}`;
      const f = (n) => r[P.FEELS + n], feels = [[f(0) > 0.01, 'better than a moment ago'], [f(0) < -0.025, 'worse than a moment ago'], [f(1) > 0.004, 'glad of the company'], [f(2) > 0.002, 'glad for a child'], [f(2) < -0.002, 'worried about a child'], [f(3) > 0, 'wronged']].filter((x) => x[0]).map((x) => x[1]);
      if (feels.length) out += `<p>Feels ${feels.join(', ')}.</p>`;
      const all = r[P.LIVED] + r[P.SEEN] + r[P.TOLD];
      if (all) out += `<h3>${nice(all)} memories</h3>${meter(`${r[P.LIVED]} lived`, r[P.LIVED] / all, '#8fe0cb')}${meter(`${r[P.SEEN]} seen`, r[P.SEEN] / all, '#ffb26b')}${meter(`${r[P.TOLD]} told`, r[P.TOLD] / all, '#a7b8ff')}`;
      out += `<h3>Lately</h3><ul class="log">${this.lately(id)}</ul>`;
    }
    out += `<h3>Born with</h3>${p.nature.map((v, k) => meter(TRAIT_WORDS[k], 0.5 + Math.log2(v) / 5, v > 1 ? '#e6a3d8' : '#9fb0c9', true)).join('')}<p>The line is what is usual.</p>`;
    const kids = p.children.filter((k) => h.folk.get(k).came <= g.applied);
    if (kids.length) out += `<h3>${kids.length} ${kids.length > 1 ? 'children' : 'child'}</h3><p>${kids.map((k) => name(k) + (h.folk.get(k).died >= 0 && h.folk.get(k).died <= g.applied ? ' †' : '')).join(', ')}</p>`;
    return out;
  }

  thoughts(id) {
    const { g } = this, { h } = g, m = h.moments[Math.min(h.last, g.applied === Math.floor(g.t) ? g.applied + 1 : g.applied)], t = m?.thoughts;
    if (!t) return '<p>Too long ago: thoughts are kept for 400 moments.</p>';
    const rows = [];
    for (let i = 0; i < t.length; i += TH.N) if (t[i] === id) rows.push(t.subarray(i, i + TH.N));
    if (!rows.length) return '<p>Nothing to choose between.</p>';
    const w = rows.map((r) => r[TH.WORTH]), lo = Math.min(...w), hi = Math.max(...w);
    return rows.map((r) => {
      const pic = r[TH.TO] === 1 ? `<img alt="" src="${iconOf(r[TH.KIND], h)}">` : r[TH.TO] === 2 && h.folk.get(r[TH.WHICH]) ? `<span class="dot" style="background:hsl(${(h.hue(h.folk.get(r[TH.WHICH]).line) * 360).toFixed(0)} 58% 55%)"></span>` : '<span class="no"></span>';
      const good = hi - lo < 1e-5 ? 0.5 : (r[TH.WORTH] - lo) / (hi - lo), known = r[TH.KNOWN];
      return `<div class="think ${r[TH.CHOSEN] ? 'on' : ''}" title="${known > 0.6 ? 'Knows this well' : known > 0.25 ? 'Knows this a little' : 'Hardly knows what would come of it'}">${pic}<span>${this.deedWords(r[TH.DEED], r[TH.TO], r[TH.WHICH], r[TH.KIND])}</span><i><u style="width:${(12 + 88 * good).toFixed(0)}%;opacity:${(0.3 + 0.7 * known).toFixed(2)}"></u></i></div>`;
    }).join('') + '<p>Top row: what was chosen. Longer: seems better. Brighter: better known.</p>';
  }

  lately(id) {
    const { h } = this.g, out = [];
    for (let k = this.g.applied; k > Math.max(0, this.g.applied - 60) && out.length < 7; k--) {
      const m = h.moments[k], i = h.find(m, id);
      if (i < 0) break;
      const r = m.people, words = this.deedWords(r[i + P.DEED], r[i + P.TO], r[i + P.WHICH], r[i + P.KIND]);
      if (r[i + P.DEED] > 7) break;
      if (out.length && out[out.length - 1].words === words) out[out.length - 1].n++;
      else out.push({ words, n: 1 });
    }
    return out.map((o) => `<li>${o.words}${o.n > 1 ? `, ${o.n} times` : ''}</li>`).join('');
  }

  kind(k) {
    const { g } = this, { h } = g, kind = h.kinds[k], m = h.moments[g.applied];
    let many = 0;
    for (let i = 0; i < m.things.length; i += T.N) many += m.things[i + T.KIND] === k ? 1 : 0;
    const good = [];
    if (kind.feeds > 0.05) good.push(`Eaten whole it gives ${kind.feeds < 0.25 ? 'a little food' : kind.feeds < 0.8 ? 'a good meal' : kind.feeds < 2 ? 'food for several meals' : 'food for a long time'}`);
    else good.push(kind.feeds < 0 ? 'It hurts whoever eats it' : 'There is next to nothing to eat in it');
    if (kind.help > 0.25) good.push(kind.firm ? 'what is put to it gets better' : 'it makes working on things easier');
    if (kind.firm) good.push('it stays where it is');
    if (kind.inside >= 0) good.push(kind.big ? `it takes ${Math.ceil(kind.hands)} people at once to ${kind.isMade ? 'finish' : 'open'}` : 'one person can open it');
    const btn = (x) => `<button data-kind="${x}"><img alt="" src="${iconOf(x, h)}">${esc(h.kinds[x].name)}</button>`;
    let out = `<div class="made"><img alt="" src="${iconOf(k, h)}"><h2>${esc(kind.name)}</h2></div><p>${good.join(', ')}. Nobody here is ever told this.</p>`;
    if (kind.with >= 0) out += `<h3>${kind.steps} ${kind.steps > 1 ? 'steps' : 'step'} from nature</h3><div class="sum">${btn(kind.held)} put to ${btn(kind.with)}</div>`;
    else if (kind.isMade) { const u = h.kinds[kind.held]; out += `<h3>${kind.steps} ${kind.steps > 1 ? 'steps' : 'step'} from nature</h3><div class="sum">${btn(u.held)} put to ${btn(u.with)}</div><p>Then ${Math.ceil(u.hands)} people have to finish it together.</p>`; }
    else if (kind.held >= 0) out += `<h3>${kind.steps} ${kind.steps > 1 ? 'steps' : 'step'} from nature</h3><div class="sum">Comes out of ${btn(kind.held)}</div>`;
    else out += '<p>It is there by nature.</p>';
    if (kind.isMade) {
      const maker = h.folk.get(kind.maker);
      out += `<p>${kind.maker ? `First made by <b data-who="${kind.maker}">${esc(maker.name)}</b> in moment ${nice(kind.first)}. ` : ''}Made ${kind.made === 1 ? 'once' : `${nice(kind.made)} times`}, used by ${nice(kind.users.size)} people so far.</p>`;
    }
    out += `<p>${many ? `There are ${many} lying about now.` : 'None is lying about now.'}</p>`;
    const v = g.chosen?.view;
    if (v?.maker && !v.gone) { const q = h.folk.get(v.maker); if (q) out += `<p>This one was made by <b data-who="${q.id}">${esc(q.name)}</b>${q.died >= 0 && q.died <= g.applied ? `, dead for ${nice(g.applied - q.died)} moments` : ''}.</p>`; }
    const then = h.kinds.filter((x) => (x.held === k || x.with === k) && x.users.size > 2).sort((a, b) => b.users.size - a.users.size).slice(0, 6);
    if (then.length) out += `<h3>What came of it</h3><div class="sum">${then.map((x) => btn(x.inside >= 0 && x.isMade ? x.inside : x.k)).join('')}</div>`;
    return out + `<div class="row"><button class="pill" data-go="tree">See it among all they made</button></div><p>The name is ours. They have none.</p>`;
  }

  place(p) {
    const { g } = this, { h } = g, m = h.moments[g.applied], who = [], kinds = new Map();
    for (let i = 0; i < m.people.length; i += P.N) if (m.people[i + P.PLACE] === p) who.push(m.people[i]);
    for (let i = 0; i < m.things.length; i += T.N) if (m.things[i + T.PLACE] === p) kinds.set(m.things[i + T.KIND], (kinds.get(m.things[i + T.KIND]) ?? 0) + 1);
    const grows = [...h.grows.subarray(p * 6, p * 6 + 6)].map((v, k) => [k, v]).filter((x) => x[1] > 0), firm = [...kinds].filter(([k]) => h.kinds[k].firm);
    const btn = (k, n) => `<button data-kind="${k}"><img alt="" src="${iconOf(k, h)}">${esc(h.kinds[k].name)}${n > 1 ? ` ×${n}` : ''}</button>`;
    return `<h2>${PLACE_NAMES[p]}</h2><p>${who.length} people are here now.</p><h3>Comes up by nature</h3><div class="sum">${grows.map(([k]) => btn(k, kinds.get(k) ?? 0)).join('') || 'Nothing'}</div>
      ${firm.length ? `<h3>Stands here</h3><div class="sum">${firm.map(([k, n]) => btn(k, n)).join('')}</div>` : ''}<h3>Who is here</h3><p>${who.map((id) => `<b data-who="${id}">${esc(h.folk.get(id).name)}</b>`).join(', ') || 'Nobody'}</p>`;
  }

  /** People over time, and below it, on a scale of its own, how deep the things in use go. */
  draw() {
    const { g } = this, c = this.chart, w = c.clientWidth, hgt = c.clientHeight, dpr = Math.min(2, devicePixelRatio);
    if (!w) return;
    if (c.width !== Math.round(w * dpr)) { c.width = Math.round(w * dpr); c.height = Math.round(hgt * dpr); }
    const x = c.getContext('2d'), span = this.span(), stats = g.story.stats, at = (t) => (t / span) * w, small = hgt < 80;
    x.setTransform(dpr, 0, 0, dpr, 0, 0);
    x.clearRect(0, 0, w, hgt);
    const mid = hgt * 0.64, top = 15, low = hgt - 3, step = Math.max(1, Math.floor(stats.length / w / 1.5));
    x.fillStyle = '#ffffff0d'; x.fillRect(0, 0, w, hgt);
    x.strokeStyle = '#ffffff14'; x.fillStyle = '#b4cbc2'; x.font = '500 13px Figtree, sans-serif'; x.textBaseline = 'top';
    const tick = span > 6000 ? 1500 : span > 2400 ? 600 : 300;
    for (let t = tick; t < span; t += tick) { x.beginPath(); x.moveTo(at(t), 0); x.lineTo(at(t), hgt); x.stroke(); }
    const most = Math.max(50, stats.reduce((a, s) => Math.max(a, s.count), 0)), deep = Math.max(4, stats.reduce((a, s) => Math.max(a, s.deep), 0));
    const line = (get, max, a, b) => { x.beginPath(); for (let i = 0; i < stats.length; i += step) { const y = b - (get(stats[i]) / max) * (b - a); if (i) x.lineTo(at(i), y); else x.moveTo(at(i), y); } };
    const end = at(stats.length - 1), now = at(g.t);
    line((s) => s.count, most, top, mid);
    x.strokeStyle = '#8fe0cb'; x.lineWidth = 2; x.stroke();
    x.lineTo(end, mid); x.lineTo(0, mid); x.fillStyle = '#8fe0cb30'; x.fill();
    line((s) => s.deep, deep, mid + 8, low);
    x.strokeStyle = '#ffb26b'; x.stroke();
    x.fillStyle = '#dcebe3';
    x.fillText(`People, most ${most}`, 7, 3);
    x.fillText(small ? `Deepest ${deep}` : `Steps deep, most ${deep}`, 7, mid + (small ? 7 : 4));
    x.fillStyle = '#ffffff'; x.fillRect(now - 1, 0, 2, hgt);
    x.beginPath(); x.arc(now, 5, 5, 0, 7); x.fill();
  }
}
