// Everything that has happened so far, as the world wrote it down (see crates/watch/src/lib.rs).
import { hash, personName, rand, thingName } from './names.js';

export const P = { N: 21, ID: 0, PLACE: 1, AGE: 2, ENERGY: 3, BODY: 4, STRENGTH: 5, WELL: 6, HOLDS: 7, LEFT: 8, DEED: 9, TO: 10, WHICH: 11, KIND: 12, CARRIED: 13, FEELS: 14, LIVED: 18, SEEN: 19, TOLD: 20 };
export const T = { N: 5, HANDLE: 0, KIND: 1, PLACE: 2, LEFT: 3, MAKER: 4 };
export const E = { N: 8, WHO: 0, PLACE: 1, DEED: 2, WHOM: 3, KIND: 4, BECAME: 5, AMOUNT: 6, MAKER: 7 };
export const TH = { N: 8, ID: 0, DEED: 1, TO: 2, WHICH: 3, KIND: 4, WORTH: 5, KNOWN: 6, CHOSEN: 7 };
const HEAD = 12, KIND_N = 16, NEW_N = 15;
/** Thoughts are kept only for this many moments: they take as much room as all the rest. */
const THOUGHTS_KEPT = 400;

export class History {
  constructor(seed, grows, most) {
    this.most = most;
    this.seed = seed;
    this.grows = grows;
    this.moments = [];
    this.kinds = [];
    this.folk = new Map();
    this.names = new Set();
    this.thingNames = new Set();
    this.lifespan = 800;
    this.hands = 3;
    this.full = false;
  }

  get last() { return this.moments.length - 1; }

  add(all) {
    const n = (k) => all[3 + k];
    let at = HEAD;
    const part = (count, size) => all.subarray(at, (at += count * size));
    const tick = all[0];
    const people = part(n(0), P.N), things = part(n(1), T.N), events = part(n(2), E.N);
    const kinds = part(n(3), KIND_N), fresh = part(n(4), NEW_N), thoughts = part(n(5), TH.N);
    this.lifespan = all[1];
    this.hands = all[2];
    for (let i = 0; i < kinds.length; i += KIND_N) {
      const k = kinds.subarray(i, i + KIND_N);
      this.kinds.push({
        k: this.kinds.length, look: [...k.subarray(0, 7)], feeds: k[7], help: k[8], firm: k[9] > 0, hands: k[10], inside: k[11], many: k[12],
        steps: k[13], held: k[14], with: k[15], first: tick, made: 0, users: new Set(), maker: 0, name: '', lastUsed: -1, now: 0,
      });
    }
    for (const kind of this.kinds.slice(this.kinds.length - n(3))) {
      kind.name = kind.k >= 8 && kind.inside >= 0 ? `unfinished ${this.kinds[kind.inside].name}` : thingName(kind.k, this.kinds, this.seed);
      for (let i = 0; this.thingNames.has(kind.name); i++) kind.name += ['a', 'o', 'ni', 'sa', 'ru', 'e'][(kind.k + i) % 6];
      this.thingNames.add(kind.name);
      // Put together by somebody, or what came out of something that somebody put together.
      kind.isMade = kind.with >= 0 || (kind.held >= 0 && this.kinds[kind.held]?.with >= 0);
      kind.big = kind.hands > 1;
    }
    // What came out may have been written before the thing it came out of.
    for (const kind of this.kinds.slice(this.kinds.length - n(3))) kind.isMade ||= kind.held >= 0 && this.kinds[kind.held]?.with >= 0;
    for (let i = 0; i < fresh.length; i += NEW_N) {
      const f = fresh.subarray(i, i + NEW_N), id = f[0], mother = this.folk.get(f[3]), father = this.folk.get(f[4]);
      const tone = mother ? ((mother.tone + (father?.tone ?? mother.tone)) / 2 + (rand(id, 5) - 0.5) * 0.12) : rand(id, 5);
      const person = {
        id, born: f[1], came: tick, generation: f[2], mother: f[3], father: f[4], nature: [...f.subarray(5)], children: [], died: -1, how: '',
        name: personName(id, this.seed, this.names), line: mother ? mother.line : id, hair: mother && rand(id, 8) < 0.7 ? mother.hair : rand(id, 9),
        tone: Math.min(1, Math.max(0, tone)), made: 0, gave: 0, took: 0, showed: 0,
      };
      this.folk.set(id, person);
      mother?.children.push(id);
      if (father && father !== mother) father.children.push(id);
    }
    // A copy of only what is kept, so that the thoughts can be let go of later.
    const moment = { tick, people: people.slice(), things: things.slice(), events: events.slice(), thoughts: thoughts.slice() };
    this.moments.push(moment);
    const old = this.moments[this.moments.length - 1 - THOUGHTS_KEPT];
    if (old) old.thoughts = null;
    if (this.moments.length >= this.most) this.full = true;
    return moment;
  }

  /** Where person `id` stands in the list of moment `m`, or -1. */
  find(m, id) {
    const all = m.people;
    for (let i = 0; i < all.length; i += P.N) if (all[i] === id) return i;
    return -1;
  }

  /** A line's own colour: every family goes back to one of the first people, by the mother's side. */
  hue(line) { return ((line * 0.61803399 + rand(hash(this.seed), 3)) % 1 + 1) % 1; }

  /** What a kind is made of, down to what nature gives. */
  leaves(k, most = 6, out = []) {
    const kind = this.kinds[k];
    if (!kind || out.length >= most) return out;
    if (k < 6 || kind.held < 0) out.push(k);
    else if (kind.with < 0) { if (k < 8) out.push(k); else this.leaves(kind.held, most, out); }
    else { this.leaves(kind.with, most, out); this.leaves(kind.held, most, out); }
    return out;
  }
}
