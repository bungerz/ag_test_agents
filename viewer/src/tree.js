// All that people have made, from what nature gives on the left to what lies furthest from it on the right.
import { iconOf } from './icons.js';
import { esc, nice } from './names.js';
import { $ } from './ui.js';

const W = 158, H = 106, TOP = 34;

export class Tree {
  constructor(game) { this.g = game; this.all = false; this.on = -1; }

  get isOpen() { return $('#tree').classList.contains('on'); }

  open(k = -1) { this.on = k ?? -1; $('#tree').classList.add('on'); this.draw(); }

  close() { $('#tree').classList.remove('on'); }

  toggleAll(b) { this.all = !this.all; b.setAttribute('aria-pressed', this.all); this.draw(); }

  /** What a kind was made of. What has only been begun is left out. */
  from(k) {
    const { kinds } = this.g.h, kind = kinds[k], out = (x) => (x >= 0 && kinds[x].inside >= 0 && kinds[x].isMade ? kinds[x].inside : x);
    if (kind.held < 0) return [];
    if (kind.with < 0) return kind.k < 8 ? [kind.held] : this.from(kind.held);
    return [...new Set([out(kind.held), out(kind.with)])].filter((x) => x !== k);
  }

  draw() {
    const { h } = this.g, net = $('#net'), m = h.moments[h.last], there = new Set();
    for (let i = 1; i < m.things.length; i += 5) there.add(m.things[i]);
    const real = h.kinds.filter((k) => k.made > 0 && !(k.inside >= 0)), used = real.filter((k) => k.users.size >= 3);
    const show = new Set([0, 1, 2, 3, 4, 5, 6, 7]), add = (k) => { if (show.has(k)) return; show.add(k); this.from(k).forEach(add); };
    (this.all ? real : used).forEach((k) => add(k.k));
    if (this.on >= 0) { const k = h.kinds[this.on]; if (k.inside >= 0 && k.isMade) this.on = k.inside; add(this.on); }
    const columns = [], y = new Map();
    for (const k of [...show].sort((a, b) => a - b)) (columns[h.kinds[k].steps] ??= []).push(k);
    const cols = columns.filter(Boolean);
    cols.forEach((list, c) => {
      const want = new Map(list.map((k) => { const f = this.from(k).filter((q) => y.has(q)); return [k, f.length ? f.reduce((a, q) => a + y.get(q), 0) / f.length : 1e3 + k]; }));
      if (c) list.sort((a, b) => want.get(a) - want.get(b));
      let next = 0;
      list.forEach((k) => { const at = c ? Math.max(next, Math.min(want.get(k), 1e3) >= 1e3 ? next : want.get(k)) : next; y.set(k, at); next = at + H; });
      // Columns are pulled up together so that they do not drift down.
      const last = next - H, limit = Math.max(cols[0].length, ...cols.map((l) => l.length)) * H - H;
      if (last > limit) { let floor = limit; for (let i = list.length - 1; i >= 0; i--) { y.set(list[i], Math.min(y.get(list[i]), floor)); floor = y.get(list[i]) - H; } }
    });
    const x = new Map();
    cols.forEach((list, c) => list.forEach((k) => x.set(k, c * W + 24)));
    const family = new Set();
    if (this.on >= 0) {
      const up = (k) => { if (!family.has(k)) { family.add(k); this.from(k).forEach(up); } };
      up(this.on);
      for (const k of show) if (this.from(k).includes(this.on)) family.add(k);
    }
    const tall = Math.max(...[...show].map((k) => y.get(k))) + H + TOP + 20, wide = cols.length * W + 40;
    const lines = [...show].flatMap((k) => this.from(k).filter((q) => show.has(q)).map((q) => {
      const a = x.get(q) + 92, b = TOP + y.get(q) + 36, c = x.get(k) + 20, d = TOP + y.get(k) + 36, lit = this.on >= 0 && family.has(k) && family.has(q);
      return `<path d="M${a} ${b}C${a + 46} ${b} ${c - 46} ${d} ${c} ${d}" fill="none" stroke="${lit ? '#ff7f5e' : '#8fe0cb'}" stroke-width="${lit ? 2.4 : 1.4}" opacity="${lit ? 1 : this.on >= 0 ? 0.08 : 0.28}"/>`;
    }));
    net.innerHTML = `<svg width="${wide}" height="${tall}">${lines.join('')}</svg>${cols.map((l, c) => `<h4 style="left:${c * W + 24}px">${h.kinds[l[0]].steps === 0 ? 'nature' : `${h.kinds[l[0]].steps} ${h.kinds[l[0]].steps > 1 ? 'steps' : 'step'}`}</h4>`).join('')}${[...show].map((k) => {
      const kind = h.kinds[k], gone = kind.isMade && !there.has(k);
      return `<button class="k ${k === this.on ? 'on' : ''} ${gone ? 'gone' : ''} ${this.on >= 0 && !family.has(k) ? 'far' : ''}" data-kind="${k}" style="left:${x.get(k)}px;top:${TOP + y.get(k)}px"><img alt="" src="${iconOf(k, h)}">${esc(kind.name)}<small>${kind.isMade && kind.users.size ? `${nice(kind.users.size)} used it` : kind.isMade ? 'nobody used it' : ''}</small></button>`;
    }).join('')}`;
    const lost = used.filter((k) => !there.has(k.k)).length;
    $('#tree header p').textContent = used.length ? `${nice(real.length)} kinds made up to moment ${nice(h.last)}. ${nice(used.length)} were used by three or more people, and ${lost} of those can no longer be found anywhere (grey).` : 'Nobody has made anything yet that three people used.';
    const card = $('#tree-card');
    card.hidden = this.on < 0;
    if (this.on >= 0) card.innerHTML = this.g.ui.kind(this.on);
    if (this.on >= 0 && !this.scrolled) { net.scrollLeft = x.get(this.on) - net.clientWidth / 2; net.scrollTop = y.get(this.on) - net.clientHeight / 2; }
  }

  pick(k, near) { this.scrolled = near; this.on = this.on === k ? -1 : k; this.draw(); this.scrolled = false; this.g.select({ type: 'kind', k }); }
}
