//! Nature: places that differ, and ways of doing things. A way comes from putting two known ways
//! or materials together. What comes of it is fixed by nature but written down nowhere, and there
//! is no end to what can be put together.

use macro_sketch::rng::{mix, Rng};
use std::collections::HashMap;

pub const SIDE: usize = 3;
pub const PLACES: usize = SIDE * SIDE;
pub const MATERIALS: usize = 6;
/// How two things can be put together.
const DEEDS: u64 = 4;

/// What a way is good for, each as a power of e: getting food, keeping safe, force, and
/// making life easier.
pub const FOOD: usize = 0;
pub const SAFETY: usize = 1;
pub const FORCE: usize = 2;
pub const EASE: usize = 3;
pub const GOOD_FOR: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub parts: (u32, u32),
    pub depth: u16,
    pub good_for: [f32; GOOD_FOR],
    /// How many people it takes.
    pub hands: u8,
    /// Which materials it needs.
    pub needs: u8,
}

/// Everything about nature and bodies that has to be assumed, drawn at random for each world.
#[derive(Clone, Debug)]
pub struct Assumed {
    /// How much worse than its parts a new thing usually is, and how much that varies.
    pub drag: f32,
    pub surprise: f32,
    /// How much harder every further step makes it to do or copy something.
    pub harder: f32,
    /// How many people things tend to take.
    pub heavy: f32,
    /// How much more than its share a big thing holds.
    pub bigger: f32,
    /// How badly it goes with fewer hands than it takes.
    pub needs_all: f32,
    /// Food per person at first, and how crowded a place can be before it runs short.
    pub plenty: f32,
    pub room: f32,
    /// How much more the land gives to those who know more.
    pub answers: f32,
    /// How much better and worse years are than usual.
    pub swing: f32,
    /// How much ease, worry and the way others deal with one count next to food.
    pub ease_counts: f32,
    pub worry_counts: f32,
    pub others_count: f32,
    /// Seasons a thing lasts.
    pub things_last: f32,
    pub danger: f32,
    pub lifespan: f32,
    /// How often copying works, how many ways one head can hold, seasons until one is forgotten.
    pub copying: f32,
    pub memory: f32,
    pub forgetting: f32,
    /// How many things one sees others do in a season, and how hard it is to leave a place.
    pub sees: f32,
    pub leaving: f32,
    /// How fast one learns what a deed brings, and how much chance there is in a choice.
    pub learning: f32,
    pub whim: f32,
    /// How much children differ from their parents by nature.
    pub variation: f32,
}

impl Assumed {
    pub const NAMES: [&'static str; 24] = [
        "drag", "surprise", "harder", "heavy", "bigger", "needs_all", "plenty", "room", "answers", "swing", "ease_counts", "worry_counts", "others_count", "things_last", "danger",
        "lifespan", "copying", "memory", "forgetting", "sees", "leaving", "learning", "whim", "variation",
    ];

    pub fn drawn(r: &mut Rng) -> Self {
        Self {
            drag: r.between(0.05, 0.3),
            surprise: r.between(0.15, 0.45),
            harder: r.between(0.02, 0.12),
            heavy: r.between(0.4, 2.0),
            bigger: r.between(0.1, 0.8),
            needs_all: r.between(0.5, 3.0),
            plenty: r.between(1.6, 3.2),
            room: r.between(5.0, 20.0),
            answers: r.between(0.05, 0.4),
            swing: r.between(0.05, 0.6),
            ease_counts: r.between(0.1, 1.0),
            worry_counts: r.between(0.1, 1.0),
            others_count: r.between(0.1, 1.0),
            things_last: r.between(10.0, 400.0),
            danger: r.between(0.001, 0.005),
            lifespan: r.between(35.0, 70.0),
            copying: r.between(0.2, 0.9),
            memory: r.between(8.0, 48.0),
            forgetting: r.between(20.0, 160.0),
            sees: r.between(1.0, 30.0),
            leaving: r.between(0.02, 0.5),
            learning: r.between(0.05, 0.3),
            whim: r.between(0.03, 0.3),
            variation: r.between(0.03, 0.2),
        }
    }

    pub fn values(&self) -> [f32; 24] {
        [
            self.drag, self.surprise, self.harder, self.heavy, self.bigger, self.needs_all, self.plenty, self.room, self.answers,
            self.swing, self.ease_counts, self.worry_counts, self.others_count,
            self.things_last, self.danger, self.lifespan, self.copying, self.memory,
            self.forgetting, self.sees, self.leaving, self.learning, self.whim, self.variation,
        ]
    }
}

#[derive(Clone)]
pub struct Nature {
    seed: u64,
    pub ways: Vec<Way>,
    known: HashMap<(u32, u32, u8), u32>,
    /// Materials and richness of each place.
    pub materials: [u8; PLACES],
    pub rich: [f32; PLACES],
}

impl Nature {
    pub fn new(seed: u64, r: &mut Rng) -> Self {
        let ways = (0..MATERIALS)
            .map(|m| Way {
                parts: (m as u32, m as u32),
                depth: 0,
                good_for: std::array::from_fn(|_| r.bell() * 0.1),
                hands: 1,
                needs: 1 << m,
            })
            .collect();
        let materials = std::array::from_fn(|_| {
            (0..MATERIALS).fold(0, |all, m| all | (u8::from(r.chance(0.7)) << m))
        });
        let rich = std::array::from_fn(|_| (r.bell() * 0.35).exp());
        Self { seed, ways, known: HashMap::new(), materials, rich }
    }

    /// What comes of putting two things together in some way. Always the same in one world.
    pub fn put_together(&mut self, a: u32, b: u32, how: u8, nature: &Assumed, light: bool) -> u32 {
        let key = (a.min(b), a.max(b), how % DEEDS as u8);
        if let Some(&way) = self.known.get(&key) {
            return way;
        }
        let (x, y) = (self.ways[a as usize], self.ways[b as usize]);
        let mut r = Rng::new(mix(self.seed ^ (key.0 as u64) << 34 ^ (key.1 as u64) << 4 ^ key.2 as u64));
        let hands = if light { 1.0 } else { (r.bell() * nature.heavy).exp().clamp(1.0, 20.0).floor() };
        let good_for = std::array::from_fn(|k| {
            let from_parts = 0.5 * (x.good_for[k] + y.good_for[k]);
            // What takes many hands is big, and a big thing holds more than its share.
            from_parts - nature.drag + r.bell() * nature.surprise + nature.bigger * f32::ln(hands)
        });
        self.ways.push(Way {
            parts: (key.0, key.1),
            depth: 1 + x.depth.max(y.depth),
            good_for,
            hands: hands as u8,
            needs: x.needs | y.needs,
        });
        let way = self.ways.len() as u32 - 1;
        self.known.insert(key, way);
        way
    }

    pub fn possible_at(&self, way: u32, place: usize) -> bool {
        self.ways[way as usize].needs & !self.materials[place] == 0
    }

    pub fn next_to(place: usize, side: usize) -> usize {
        let (x, y) = (place % SIDE, place / SIDE);
        let (x, y) = match side % 4 {
            0 => ((x + 1) % SIDE, y),
            1 => ((x + SIDE - 1) % SIDE, y),
            2 => (x, (y + 1) % SIDE),
            _ => (x, (y + SIDE - 1) % SIDE),
        };
        y * SIDE + x
    }
}
