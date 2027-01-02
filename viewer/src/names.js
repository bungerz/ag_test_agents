// Names and words for things. All of this is ours: nobody in the world has a name or a word for anything.
export const hash = (a, b = 0) => {
  let h = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35);
  h ^= h >>> 15; h = Math.imul(h, 0x2c1b3c6d); h ^= h >>> 12; h = Math.imul(h, 0x297a2d39);
  return (h ^ (h >>> 15)) >>> 0;
};
export const rand = (a, b = 0) => hash(a, b) / 4294967296;

const A = ['A', 'Be', 'Da', 'E', 'Fi', 'Ha', 'I', 'Jo', 'Ka', 'Le', 'Lu', 'Ma', 'Mi', 'Na', 'No', 'O', 'Pa', 'Ra', 'Ri', 'Sa', 'Se', 'Ta', 'Te', 'Tu', 'U', 'Ve', 'Wa', 'Ya', 'Zo'];
const B = ['bo', 'da', 'di', 'ka', 'la', 'le', 'li', 'lo', 'ma', 'mi', 'na', 'ne', 'ni', 'no', 'ra', 'ri', 'ro', 'ru', 'sa', 'shi', 'ta', 'ti', 'to', 'va', 'vi', 'ya', 'zu'];
const C = ['', '', '', 'n', 'r', 's', 'l', 'ma', 'na', 'ra', 'ko'];
export function personName(id, world, used) {
  for (let k = 0; ; k++) {
    const h = hash(id * 131 + k, world), name = A[h % A.length] + B[(h >>> 6) % B.length] + C[(h >>> 13) % C.length];
    if (!used.has(name) || k > 40) { used.add(name); return name; }
  }
}
const D = ['bol', 'kar', 'dru', 'tem', 'gor', 'mur', 'pel', 'sten', 'tro', 'vol', 'ker', 'bru', 'hol', 'rin', 'sku', 'tal', 'wem', 'zar', 'fen', 'lum'];
const E_ = ['ma', 'ket', 'din', 'ro', 'sel', 'tik', 'nar', 'gon', 'by', 'dle', 'mek', 'rig', 'tle', 'vin', 'lok', 'pen', 'rum', 'sha'];
export const RAW_NAMES = ['berries', 'hard nut', 'great gourd', 'caps', 'sticks', 'stone', 'nut kernel', 'gourd flesh'];
export function thingName(k, kinds, world) {
  if (k < RAW_NAMES.length) return RAW_NAMES[k];
  const kind = kinds[k];
  if (kind.inside >= 0) return 'unfinished ' + thingName(kind.inside, kinds, world);
  const h = hash(k * 977, world);
  return D[h % D.length] + E_[(h >>> 8) % E_.length];
}

export const DEEDS = ['rest', 'pick up', 'put down', 'use on self', 'put together', 'work on', 'go', 'show'];
export const DOING = ['resting', 'picking up', 'putting down', 'eating', 'putting together', 'working on', 'walking', 'showing'];
export const TRAITS = ['company', 'care', 'resentment', 'curiosity', 'whim', 'patience', 'learning', 'likeness', 'watching', 'following'];
export const TRAIT_WORDS = ['likes company', 'cares for children', 'resents being robbed', 'curiosity', 'whim', 'patience', 'quick to learn', 'takes alike for same', 'keeps an eye on others', 'does as others do'];
export const WHO = [
  ['Full minds', 'They remember, imagine, copy, tell, and know each other.'],
  ['Each on their own', 'Nobody makes anything of what others do or show.'],
  ['No copying', 'What others do is not remembered as if one had done it.'],
  ['No telling', 'Nothing comes of being shown something.'],
  ['No imagining', 'Old memories are never gone over again.'],
  ['All faces alike', 'Nobody can tell people or places apart.'],
  ['No following', 'Nobody is drawn to do what others do.'],
  ['Nothing lasts', 'What is made falls apart when nobody holds it.'],
  ['No mind at all', 'Every choice is pure chance.'],
];
export const PLACE_NAMES = ['East shore', 'Southeast bank', 'Southwest bank', 'West shore', 'Northwest rise', 'Northeast rise'];

export const nice = (n) => Math.round(n).toLocaleString('en');
export const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
export const a_ = (w) => (/s$|flesh$|berries$/.test(w) ? w : (/^[aeiou]/.test(w) ? 'an ' : 'a ') + w);
