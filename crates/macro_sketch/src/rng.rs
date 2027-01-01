//! Chance that is the same every time for the same seed.

#[derive(Clone, Debug)]
pub struct Rng(u64);

pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(mix(seed))
    }

    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }

    /// Anything from 0 up to 1.
    pub fn part(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.part() < p
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.bits() >> 32) as usize * n >> 32
    }

    pub fn pick<'a, T>(&mut self, of: &'a [T]) -> Option<&'a T> {
        if of.is_empty() { None } else { of.get(self.below(of.len())) }
    }

    /// Spread around 0, mostly within 1.
    pub fn bell(&mut self) -> f32 {
        (-2.0 * (1.0 - self.part()).ln()).sqrt() * (std::f32::consts::TAU * self.part()).cos()
    }

    /// Anything between the two, as likely to be twice as large as half as large.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low * (high / low).powf(self.part())
    }
}
