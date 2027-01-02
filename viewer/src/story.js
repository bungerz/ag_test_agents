// Reads what happened and tells it. Only what the world wrote down, nothing is made up.
import { E, P } from './history.js';
import { a_, esc, nice } from './names.js';

const SEVERAL = 3, LATELY = 300;

export class Story {
  constructor(history) {
    this.h = history;
    this.told = [];
    this.stats = [];
    this.once = new Set();
    this.before = new Map();
    this.deepest = 0;
    this.most = 0;
    this.generation = 0;
    this.together = 0;
    this.gifts = 0;
    this.taken = 0;
    this.shown = 0;
    this.uses = [];
    this.inUse = new Map();
    this.lost = new Set();
  }

  say(tick, kind, text, who = 0, thing = -1, place = -1, weight = 1) { this.told.push({ tick, kind, text, who, thing, place, weight }); }

  first(key) { return !this.once.has(key) && !!this.once.add(key); }

  who(id) { const p = this.h.folk.get(id); return p ? `<b data-who="${id}">${esc(p.name)}</b>` : 'somebody'; }

  what(k) { return `<b data-kind="${k}">${esc(this.h.kinds[k].name)}</b>`; }

  aWhat(k) { const w = this.h.kinds[k].name, full = a_(w); return full === w ? this.what(k) : full.slice(0, full.length - w.length) + this.what(k); }

  read(m) {
    const { h } = this, { tick } = m, now = new Map(), places = [0, 0, 0, 0, 0, 0];
    let well = 0;
    for (let i = 0; i < m.people.length; i += P.N) {
      const p = m.people;
      now.set(p[i], { age: p[i + P.AGE], energy: p[i + P.ENERGY], body: p[i + P.BODY], place: p[i + P.PLACE] });
      places[p[i + P.PLACE]] += 1;
      well += p[i + P.WELL];
    }
    this.events(m);
    for (const [id, was] of this.before) if (!now.has(id)) this.dies(tick, id, was, now);
    for (const id of now.keys()) if (!this.before.has(id) && tick > 0) this.isBorn(tick, id, now.get(id));
    this.before = now;
    const count = now.size;
    if (tick === 0) this.say(0, 'come', `${count} people stand on an unknown shore. They know nothing at all.`, 0, -1, -1, 3);
    const ten = Math.floor(count / 10) * 10;
    if (ten > Math.max(this.most, 40)) { this.most = ten; this.say(tick, 'many', `There are ${ten} people now, more than ever before.`, 0, -1, -1, 2); }
    if (count <= 10 && tick > 0 && count > 0 && this.first('few')) this.say(tick, 'die', `Only ${count} people are left.`, 0, -1, -1, 3);
    if (count === 0 && this.first('nobody')) this.say(tick, 'die', 'Nobody is left.', 0, -1, -1, 3);
    while (this.uses.length && this.uses[0].tick < tick - LATELY) this.uses.shift();
    let of_dead = 0, deep = 0;
    const users = new Map();
    for (const u of this.uses) {
      of_dead += u.dead;
      let s = users.get(u.kind);
      if (!s) users.set(u.kind, (s = new Set()));
      s.add(u.who);
    }
    for (const [k, s] of users) if (s.size >= SEVERAL) deep = Math.max(deep, h.kinds[k].steps);
    const there = new Map();
    for (let i = 0; i < m.things.length; i += 5) there.set(m.things[i + 1], (there.get(m.things[i + 1]) ?? 0) + 1);
    if (tick % 20 === 0) for (const kind of h.kinds) {
      if (!kind.isMade || kind.inside >= 0 || kind.users.size < 8 || this.lost.has(kind.k) || there.has(kind.k) || tick - kind.lastUsed < LATELY) continue;
      this.lost.add(kind.k);
      this.say(tick, 'lost', `The last ${this.what(kind.k)} is gone. ${kind.users.size} people once used it; nobody has for ${LATELY} moments.`, 0, kind.k, -1, kind.users.size >= 20 ? 1 : 0);
    }
    this.stats.push({
      count, places, well: count ? well / count : 0, deep, made: h.kinds.reduce((n, k) => n + (k.isMade && k.made > 0 ? 1 : 0), 0),
      dead: this.uses.length ? of_dead / this.uses.length : 0, together: this.together, gifts: this.gifts, taken: this.taken, shown: this.shown,
    });
  }

  isBorn(tick, id, is) {
    const p = this.h.folk.get(id);
    if (p.generation > this.generation) {
      this.generation = p.generation;
      const words = ['', 'The first child is born here', 'The first grandchild is born'];
      this.say(tick, 'born', `${words[p.generation] ?? `Generation ${p.generation} begins`}: ${this.who(id)}, carried by ${this.who(p.mother)}.`, id, -1, is.place, 3);
    } else this.say(tick, 'born', `${this.who(id)} is born to ${this.who(p.mother)}.`, id, -1, is.place, 0);
  }

  dies(tick, id, was, now) {
    const p = this.h.folk.get(id);
    p.died = tick;
    p.how = was.age > 0.88 ? 'of old age' : was.energy < 0.03 ? 'of hunger' : was.body < 0.12 ? 'worn out and hurt' : was.age > 0.85 ? 'old' : 'by misfortune';
    const left = p.children.filter((c) => now.has(c)).length;
    this.say(tick, 'die', `${this.who(id)} dies ${p.how}${left ? `, leaving ${left} ${left > 1 ? 'children' : 'child'}` : ''}.`, id, -1, was.place, left >= 6 ? 1 : 0);
    if (p.generation === 0 && ![...now.keys()].some((k) => this.h.folk.get(k).generation === 0) && this.first('founders')) {
      this.say(tick, 'die', `${this.who(id)} was the last of those who came first. Everyone alive now was born here.`, id, -1, was.place, 3);
    }
  }

  events(m) {
    const { h } = this, { tick } = m, opened = new Map();
    for (let i = 0; i < m.events.length; i += E.N) {
      const e = m.events.subarray(i, i + E.N), deed = e[E.DEED], kind = e[E.KIND], became = e[E.BECAME], who = e[E.WHO], p = h.folk.get(who), place = e[E.PLACE];
      const uses = (deed === 3 && e[E.AMOUNT] > 0) || deed === 4 || (deed === 5 && became >= 0);
      const thing = h.kinds[kind];
      if (uses && thing) {
        thing.users.add(who);
        thing.lastUsed = tick;
        if (thing.isMade) {
          const maker = h.folk.get(e[E.MAKER]), dead = !!maker && maker.died >= 0;
          this.uses.push({ tick, kind, who, dead: dead ? 1 : 0 });
          this.lost.delete(kind);
          if (dead && tick - maker.died > 20 && this.first('heir' + kind) && thing.users.size >= SEVERAL) {
            this.say(tick, 'heir', `${this.who(who)} uses ${this.aWhat(kind)} that ${this.who(maker.id)} made. ${esc(maker.name)} has been dead for ${nice(tick - maker.died)} moments.`, who, kind, place, (this.heirs = (this.heirs ?? 0) + 1) <= 3 || thing.users.size >= 15 ? 2 : 0);
          }
        }
      }
      if (deed === 4 && became >= 0) {
        const made = h.kinds[became];
        made.made += 1;
        p.made += 1;
        if (!made.maker) {
          made.maker = who;
          const record = made.steps > this.deepest;
          const how = `puts ${h.kinds[made.held].name} to ${h.kinds[made.with].name}`;
          if (record) this.deepest = made.steps;
          const more = made.big ? ` It will take ${Math.ceil(made.hands)} people to finish.` : '';
          if (made.steps === 1 && this.first('made')) this.say(tick, 'make', `${this.who(who)} ${how}, and they hold. Something that was never there before: ${this.what(became)}.`, who, became, place, 3);
          else this.say(tick, 'make', `${this.who(who)} ${how}: ${this.what(became)}, ${made.steps} ${made.steps > 1 ? 'steps' : 'step'} from nature${record ? ', further than anyone before' : ''}.${more}`, who, became, place, record ? 2 : 0);
        }
      }
      if (deed === 5 && became >= 0) {
        const key = `${place}:${e[E.WHOM]}:${kind}`;
        if (!opened.has(key)) opened.set(key, { kind, became, place, who: [] });
        opened.get(key).who.push(who);
      }
      if (deed === 2 && e[E.WHOM]) {
        this.gifts += 1;
        p.gave += 1;
        if (this.first('gift')) this.say(tick, 'give', `${this.who(who)} puts ${h.kinds[kind].name} into ${this.who(e[E.WHOM])}'s empty hands. The first gift.`, who, kind, place, 3);
      }
      if (deed === 1 && e[E.WHOM]) {
        this.taken += e[E.AMOUNT] > 0 ? 1 : 0;
        p.took += e[E.AMOUNT] > 0 ? 1 : 0;
        if (this.first('take')) this.say(tick, 'take', `${this.who(who)} ${e[E.AMOUNT] > 0 ? 'takes' : 'tries to take'} ${h.kinds[kind].name} out of ${this.who(e[E.WHOM])}'s hands. The first time anybody does.`, who, kind, place, 3);
      }
      if (deed === 7) {
        this.shown += 1;
        p.showed += 1;
        if (this.first('show')) this.say(tick, 'show', `${this.who(who)} shows ${this.who(e[E.WHOM])} something they remember. The first time anybody does.`, who, -1, place, 2);
      }
    }
    for (const o of opened.values()) {
      const kind = h.kinds[o.kind], what = h.kinds[o.became];
      if (o.kind === 1 && this.first('nut')) this.say(tick, 'work', `${this.who(o.who[0])} gets a hard nut open. There is food inside.`, o.who[0], o.became, o.place, 3);
      if (o.kind === 2 || kind.big) {
        this.together += 1;
        if (kind.isMade) {
          what.made += 1;
          what.maker ||= o.who[0];
          if (this.first('done' + o.became)) this.say(tick, 'together', `${o.who.length} people finish ${this.aWhat(o.became)} together: ${o.who.slice(0, 4).map((w) => this.who(w)).join(', ')}.`, o.who[0], o.became, o.place, (this.finished = (this.finished ?? 0) + 1) <= 3 || o.who.length >= 5 ? 2 : 0);
        } else if (this.first('gourd')) this.say(tick, 'together', `${o.who.map((w) => this.who(w)).join(', ')} work on the same great gourd in the same moment, and it opens. Nobody could have done it alone.`, o.who[0], o.kind, o.place, 3);
        else if (this.together % 100 === 0) this.say(tick, 'together', `For the ${nice(this.together)}th time people open something together that nobody could alone.`, o.who[0], o.kind, o.place, 1);
      }
    }
  }
}
