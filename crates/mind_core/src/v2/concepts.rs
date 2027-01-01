//! Online learned feature salience and self-growing continuous concept prototypes.
//! Discovers relevant dimensions and entity/self abstractions from raw unnamed vectors.

use crate::v2::protocol::{PerceivedEntity, ENTITY_FEAT_DIM, SELF_FEAT_DIM};

pub const MAX_CONCEPTS: usize = 64;
pub const MAX_SELF_PROTOS: usize = 24;
/// Things closer than this to each other look like one kind.
pub const SAME_KIND: f32 = 0.028;
/// Something closer than this to a known kind is taken for one of them.
const MET_BEFORE: f32 = 0.0784;
/// Something closer than this to a kind known at hand is imagined to be one of them there.
const TWIN: f32 = 0.1156;

/// The smaller and the greater of two numbers. Weighing things up does this all the time, and
/// `f32::min` takes several steps to allow for values that are not numbers.
#[inline(always)]
pub(crate) fn lesser(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

#[inline(always)]
pub(crate) fn greater(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// How far apart two things are, squared, each trait counting for its weight. Four traits at a
/// time, because nothing is done as often as comparing things.
#[inline(always)]
fn weighed_dist_sq<const N: usize>(weight: &[f32; N], a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut sums = [0.0f32; 4];
    let whole = N / 4 * 4;
    let mut k = 0;
    while k < whole {
        for (lane, sum) in sums.iter_mut().enumerate() {
            let d = a[k + lane] - b[k + lane];
            *sum += weight[k + lane] * d * d;
        }
        k += 4;
    }
    let mut total = (sums[0] + sums[1]) + (sums[2] + sums[3]);
    for k in whole..N {
        let d = a[k] - b[k];
        total += weight[k] * d * d;
    }
    total
}

/// Distance band bucket (0 = contact/adjacent, 1 = near, 2 = far).
#[inline]
pub fn dist_band(dist_norm: f32) -> u8 {
    if dist_norm <= 0.16 {
        0
    } else if dist_norm <= 0.55 {
        1
    } else {
        2
    }
}

/// Online covariance-driven salience learner over unnamed continuous feature spaces.
#[derive(Clone, Debug)]
pub struct FeatureSalience {
    pub mean_entity: [f32; ENTITY_FEAT_DIM],
    pub mean_self: [f32; SELF_FEAT_DIM],
    /// Online covariance of each entity feature with [d_energy, d_warmth, d_integrity].
    cov_entity: [[f32; ENTITY_FEAT_DIM]; 3],
    /// Online covariance of each self feature with [d_energy, d_warmth, d_integrity].
    cov_self: [[f32; SELF_FEAT_DIM]; 3],
    pub w_entity: [f32; ENTITY_FEAT_DIM],
    pub w_self: [f32; SELF_FEAT_DIM],
    inv_w_entity_sum: f32,
    inv_w_self_sum: f32,
    entity_samples: u32,
    self_samples: u32,
    entity_outcome_updates: u32,
    self_outcome_updates: u32,
}

impl Default for FeatureSalience {
    fn default() -> Self {
        Self::new()
    }
}

impl FeatureSalience {
    pub fn new() -> Self {
        Self {
            mean_entity: [0.5; ENTITY_FEAT_DIM],
            mean_self: [0.5; SELF_FEAT_DIM],
            cov_entity: [[0.0; ENTITY_FEAT_DIM]; 3],
            cov_self: [[0.0; SELF_FEAT_DIM]; 3],
            w_entity: [1.0; ENTITY_FEAT_DIM],
            w_self: [1.0; SELF_FEAT_DIM],
            inv_w_entity_sum: 1.0 / (ENTITY_FEAT_DIM as f32),
            inv_w_self_sum: 1.0 / (SELF_FEAT_DIM as f32),
            entity_samples: 0,
            self_samples: 0,
            entity_outcome_updates: 0,
            self_outcome_updates: 0,
        }
    }

    #[inline]
    pub fn outcome_updates(&self) -> u32 {
        self.entity_outcome_updates
    }

    /// Updates background running mean for entity features.
    pub fn observe_entity_bg(&mut self, feat: &[f32; ENTITY_FEAT_DIM]) {
        self.entity_samples = self.entity_samples.saturating_add(1);
        let alpha = (1.0 / self.entity_samples as f32).max(0.015);
        for k in 0..ENTITY_FEAT_DIM {
            self.mean_entity[k] += (feat[k] - self.mean_entity[k]) * alpha;
        }
    }

    /// Updates background running mean for self context features.
    pub fn observe_self_bg(&mut self, feat: &[f32; SELF_FEAT_DIM]) {
        self.self_samples = self.self_samples.saturating_add(1);
        let alpha = (1.0 / self.self_samples as f32).max(0.015);
        for k in 0..SELF_FEAT_DIM {
            self.mean_self[k] += (feat[k] - self.mean_self[k]) * alpha;
        }
    }

    /// Updates entity feature salience from a realized homeostatic delta `[d_e, d_w, d_i]`.
    pub fn update_entity_from_delta(
        &mut self,
        feat: &[f32; ENTITY_FEAT_DIM],
        delta3: [f32; 3],
        lr: f32,
        enabled: bool,
    ) {
        if !enabled {
            return;
        }
        let mag = delta3[0].abs() + delta3[1].abs() + delta3[2].abs();
        if mag < 0.012 {
            return;
        }
        self.entity_outcome_updates = self.entity_outcome_updates.saturating_add(1);
        let decay = (1.0 - 0.04 * lr).clamp(0.88, 0.99);
        for c in 0..3 {
            let dc = delta3[c];
            for k in 0..ENTITY_FEAT_DIM {
                let centered = feat[k] - self.mean_entity[k];
                self.cov_entity[c][k] = self.cov_entity[c][k] * decay + centered * dc * (0.45 * lr);
            }
        }
        self.recompute_entity_weights();
    }

    /// Updates self context feature salience from a realized homeostatic delta `[d_e, d_w, d_i]`.
    pub fn update_self_from_delta(
        &mut self,
        feat: &[f32; SELF_FEAT_DIM],
        delta3: [f32; 3],
        lr: f32,
        enabled: bool,
    ) {
        if !enabled {
            return;
        }
        let mag = delta3[0].abs() + delta3[1].abs() + delta3[2].abs();
        if mag < 0.012 {
            return;
        }
        self.self_outcome_updates = self.self_outcome_updates.saturating_add(1);
        let decay = (1.0 - 0.04 * lr).clamp(0.88, 0.99);
        for c in 0..3 {
            let dc = delta3[c];
            for k in 0..SELF_FEAT_DIM {
                let centered = feat[k] - self.mean_self[k];
                self.cov_self[c][k] = self.cov_self[c][k] * decay + centered * dc * (0.45 * lr);
            }
        }
        self.recompute_self_weights();
    }

    fn recompute_entity_weights(&mut self) {
        let mut raw = [0.0f32; ENTITY_FEAT_DIM];
        let mut sum_raw = 0.0f32;
        for k in 0..ENTITY_FEAT_DIM {
            raw[k] = self.cov_entity[0][k].abs()
                + self.cov_entity[1][k].abs()
                + self.cov_entity[2][k].abs();
            sum_raw += raw[k];
        }
        let mean_raw = sum_raw / (ENTITY_FEAT_DIM as f32);
        if mean_raw < 1e-5 {
            return;
        }
        let mut target = [0.0f32; ENTITY_FEAT_DIM];
        let mut sum_t = 0.0f32;
        for k in 0..ENTITY_FEAT_DIM {
            let s = (raw[k] / mean_raw).min(4.0);
            target[k] = (0.15 + s.powf(1.5)).clamp(0.15, 4.5);
            sum_t += target[k];
        }
        let norm = (ENTITY_FEAT_DIM as f32) / sum_t.max(1e-5);
        for k in 0..ENTITY_FEAT_DIM {
            target[k] = (target[k] * norm).clamp(0.15, 4.5);
        }
        let mut sum_t2 = 0.0f32;
        for k in 0..ENTITY_FEAT_DIM {
            sum_t2 += target[k];
        }
        let norm2 = (ENTITY_FEAT_DIM as f32) / sum_t2.max(1e-5);
        let blend = (self.entity_outcome_updates as f32 / 8.0).clamp(0.15, 1.0);
        let mut sum_w = 0.0f32;
        for k in 0..ENTITY_FEAT_DIM {
            let w = (1.0 - blend) + (target[k] * norm2) * blend;
            self.w_entity[k] = w;
            sum_w += w;
        }
        self.inv_w_entity_sum = 1.0 / sum_w.max(1e-5);
    }

    fn recompute_self_weights(&mut self) {
        let mut raw = [0.0f32; SELF_FEAT_DIM];
        let mut sum_raw = 0.0f32;
        for k in 0..SELF_FEAT_DIM {
            raw[k] = self.cov_self[0][k].abs()
                + self.cov_self[1][k].abs()
                + self.cov_self[2][k].abs();
            sum_raw += raw[k];
        }
        let mean_raw = sum_raw / (SELF_FEAT_DIM as f32);
        if mean_raw < 1e-5 {
            return;
        }
        let mut target = [0.0f32; SELF_FEAT_DIM];
        let mut sum_t = 0.0f32;
        for k in 0..SELF_FEAT_DIM {
            let s = (raw[k] / mean_raw).min(4.0);
            target[k] = (0.15 + s.powf(1.5)).clamp(0.15, 4.5);
            sum_t += target[k];
        }
        let norm = (SELF_FEAT_DIM as f32) / sum_t.max(1e-5);
        for k in 0..SELF_FEAT_DIM {
            target[k] = (target[k] * norm).clamp(0.15, 4.5);
        }
        let mut sum_t2 = 0.0f32;
        for k in 0..SELF_FEAT_DIM {
            sum_t2 += target[k];
        }
        let norm2 = (SELF_FEAT_DIM as f32) / sum_t2.max(1e-5);
        let blend = (self.self_outcome_updates as f32 / 8.0).clamp(0.15, 1.0);
        let mut sum_w = 0.0f32;
        for k in 0..SELF_FEAT_DIM {
            let w = (1.0 - blend) + (target[k] * norm2) * blend;
            self.w_self[k] = w;
            sum_w += w;
        }
        self.inv_w_self_sum = 1.0 / sum_w.max(1e-5);
    }

    /// Returns the top 3 entity feature dimension indices by learned salience weight.
    pub fn top_entity_dims(&self) -> [usize; 3] {
        let mut idxs: [usize; ENTITY_FEAT_DIM] = std::array::from_fn(|k| k);
        idxs.sort_unstable_by(|&a, &b| {
            self.w_entity[b]
                .partial_cmp(&self.w_entity[a])
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        [idxs[0], idxs[1], idxs[2]]
    }

    #[inline(always)]
    pub fn entity_dist_sq(&self, a: &[f32; ENTITY_FEAT_DIM], b: &[f32; ENTITY_FEAT_DIM]) -> f32 {
        weighed_dist_sq(&self.w_entity, a, b) * self.inv_w_entity_sum
    }

    #[inline]
    pub fn entity_dist(&self, a: &[f32; ENTITY_FEAT_DIM], b: &[f32; ENTITY_FEAT_DIM]) -> f32 {
        self.entity_dist_sq(a, b).sqrt()
    }

    #[inline]
    pub fn self_dist_sq(&self, a: &[f32; SELF_FEAT_DIM], b: &[f32; SELF_FEAT_DIM]) -> f32 {
        let mut acc = 0.0f32;
        for k in 0..SELF_FEAT_DIM {
            let d = a[k] - b[k];
            acc += self.w_self[k] * d * d;
        }
        acc * self.inv_w_self_sum
    }

    #[inline]
    pub fn self_dist(&self, a: &[f32; SELF_FEAT_DIM], b: &[f32; SELF_FEAT_DIM]) -> f32 {
        self.self_dist_sq(a, b).sqrt()
    }
}

/// One self-discovered entity prototype in continuous feature space.
#[derive(Clone, Copy, Debug)]
pub struct EntityConcept {
    pub id: u16,
    pub is_agent: bool,
    pub dist_band: u8,
    pub center: [f32; ENTITY_FEAT_DIM],
    pub count: u32,
    pub freshness: f32,
}

/// What changes in one's state: the four parts of the body, then closeness to others.
pub type Change = [f32; 5];

/// A running average that settles as evidence grows but never stops adapting.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunningMean {
    mean: Change,
    n: u32,
}

impl RunningMean {
    #[inline]
    pub fn add(&mut self, x: &Change, slowest: f32) {
        self.n = self.n.saturating_add(1);
        let rate = (1.0 / self.n as f32).max(slowest);
        for (m, x) in self.mean.iter_mut().zip(x) {
            *m += (x - *m) * rate;
        }
    }

    #[inline]
    pub fn mean(&self) -> Change {
        self.mean
    }

    /// The average, held back towards `usual` while there is little evidence.
    #[inline]
    pub fn held_to(&self, usual: &Change) -> Change {
        let trust = self.n.min(1_000) as f32;
        let trust = trust / (trust + 2.0);
        std::array::from_fn(|k| usual[k] + (self.mean[k] - usual[k]) * trust)
    }

    /// The average of both bodies of evidence.
    pub fn joined(&self, other: &Self) -> Self {
        let (a, b) = (self.n as f32, other.n as f32);
        Self {
            mean: std::array::from_fn(|k| {
                (self.mean[k] * a + other.mean[k] * b) / (a + b).max(1.0)
            }),
            n: self.n.saturating_add(other.n),
        }
    }
}

/// One self-discovered internal/ambient context prototype.
#[derive(Clone, Copy, Debug)]
pub struct SelfProto {
    pub id: u16,
    pub center: [f32; SELF_FEAT_DIM],
    pub count: u32,
    pub freshness: f32,
    /// What usually follows within a few ticks in this situation, whatever one does.
    pub usual_later: RunningMean,
}

/// Bounded self-growing prototype memory with natural freshness decay (Mill Principle).
#[derive(Clone, Debug)]
pub struct ConceptSpace {
    pub entities: Vec<EntityConcept>,
    pub self_protos: Vec<SelfProto>,
    next_entity_id: u16,
    next_self_id: u16,
    pub forgotten_concepts: u64,
}

impl Default for ConceptSpace {
    fn default() -> Self {
        Self::new()
    }
}

impl ConceptSpace {
    pub fn new() -> Self {
        Self {
            entities: Vec::with_capacity(MAX_CONCEPTS),
            self_protos: Vec::with_capacity(MAX_SELF_PROTOS),
            next_entity_id: 1,
            next_self_id: 1,
            forgotten_concepts: 0,
        }
    }

    /// Classifies an entity without mutating prototypes (for fast scoring/rollout).
    pub fn lookup_entity(&self, e: &PerceivedEntity, sal: &FeatureSalience) -> Option<u16> {
        let band = dist_band(e.dist_norm);
        let mut best_id = 0u16;
        let mut best_d2 = f32::INFINITY;
        for c in &self.entities {
            if c.is_agent != e.is_agent || c.dist_band != band {
                continue;
            }
            let d2 = sal.entity_dist_sq(&e.features, &c.center);
            if d2 < best_d2 {
                best_d2 = d2;
                best_id = c.id;
            }
        }
        if best_id != 0 && best_d2 < TWIN {
            Some(best_id)
        } else {
            None
        }
    }

    /// Finds the closest contact-band (`dist_band == 0`) prototype matching the same feature vector.
    /// Used by mental rollout to estimate what an entity would yield if approached to contact.
    pub fn lookup_contact_twin(&self, e: &PerceivedEntity, sal: &FeatureSalience) -> Option<u16> {
        let mut best_id = 0u16;
        let mut best_d2 = f32::INFINITY;
        for c in &self.entities {
            if c.is_agent != e.is_agent || c.dist_band != 0 {
                continue;
            }
            let d2 = sal.entity_dist_sq(&e.features, &c.center);
            if d2 < best_d2 {
                best_d2 = d2;
                best_id = c.id;
            }
        }
        if best_id != 0 && best_d2 < TWIN {
            Some(best_id)
        } else {
            None
        }
    }

    /// Returns the continuous center vector of an entity concept by ID.
    pub fn entity_center(&self, id: u16) -> Option<&[f32; ENTITY_FEAT_DIM]> {
        self.entities.iter().find(|c| c.id == id).map(|c| &c.center)
    }

    /// Mints a new concept at `feat` to split a conflicting subtype out of an existing cluster.
    pub fn mint_split_entity(
        &mut self,
        feat: [f32; ENTITY_FEAT_DIM],
        is_agent: bool,
        band: u8,
    ) -> u16 {
        if self.entities.len() >= MAX_CONCEPTS {
            if let Some((worst, _)) = self
                .entities
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.freshness
                        .partial_cmp(&b.freshness)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.entities.swap_remove(worst);
                self.forgotten_concepts += 1;
            }
        }
        let id = self.next_entity_id;
        self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
        self.entities.push(EntityConcept {
            id,
            is_agent,
            dist_band: band,
            center: feat,
            count: 1,
            freshness: 0.90,
        });
        id
    }

    /// Consolidates redundant entity prototypes that sit close together under sharpened salience
    /// and pass the caller's causal compatibility check.
    pub fn merge_redundant_entities(
        &mut self,
        sal: &FeatureSalience,
        out_remaps: &mut Vec<(u16, u16)>,
        can_merge: impl Fn(u16, u16) -> bool,
    ) {
        out_remaps.clear();
        if sal.outcome_updates() < 6 || self.entities.len() < 2 {
            return;
        }
        const MAX_MERGES: usize = 8;
        let mut merges = 0usize;
        while merges < MAX_MERGES && self.entities.len() >= 2 {
            let mut found: Option<(usize, usize)> = None;
            let len = self.entities.len();
            'outer: for i in 0..len {
                for j in (i + 1)..len {
                    let a = &self.entities[i];
                    let b = &self.entities[j];
                    if a.is_agent != b.is_agent || a.dist_band != b.dist_band {
                        continue;
                    }
                    if sal.entity_dist_sq(&a.center, &b.center) < SAME_KIND
                        && can_merge(a.id, b.id)
                    {
                        found = Some((i, j));
                        break 'outer;
                    }
                }
            }
            let Some((i, j)) = found else {
                break;
            };
            let a = self.entities[i];
            let b = self.entities[j];
            let (keep_idx, rem_idx, keep_c, rem_c) = if a.count > b.count
                || (a.count == b.count && a.freshness >= b.freshness)
            {
                (i, j, a, b)
            } else {
                (j, i, b, a)
            };
            let wa = keep_c.count.max(1) as f32;
            let wb = rem_c.count.max(1) as f32;
            let inv = 1.0 / (wa + wb);
            let mut merged_center = [0.0f32; ENTITY_FEAT_DIM];
            for k in 0..ENTITY_FEAT_DIM {
                merged_center[k] = (keep_c.center[k] * wa + rem_c.center[k] * wb) * inv;
            }
            self.entities[keep_idx].center = merged_center;
            self.entities[keep_idx].count = keep_c.count.saturating_add(rem_c.count).min(10_000);
            self.entities[keep_idx].freshness = keep_c.freshness.max(rem_c.freshness);
            out_remaps.push((rem_c.id, keep_c.id));
            self.entities.swap_remove(rem_idx);
            merges += 1;
        }
    }

    /// Single-pass entity classification AND contact-twin lookup (cuts distance work in half).
    pub fn classify_entity_and_twin(
        &mut self,
        e: &PerceivedEntity,
        sal: &FeatureSalience,
        plasticity: f32,
    ) -> (u16, u16) {
        let band = dist_band(e.dist_norm);
        let need_twin = band > 0;
        let mut best_same_idx = usize::MAX;
        let mut best_same_d2 = MET_BEFORE;
        let mut best_twin_id = 0u16;
        let mut best_twin_d2 = TWIN;

        for (idx, c) in self.entities.iter().enumerate() {
            if c.is_agent != e.is_agent {
                continue;
            }
            let same_band = c.dist_band == band;
            let is_twin_band = need_twin && c.dist_band == 0;
            if !same_band && !is_twin_band {
                continue;
            }
            let d2 = sal.entity_dist_sq(&e.features, &c.center);
            if same_band && d2 < best_same_d2 {
                best_same_d2 = d2;
                best_same_idx = idx;
            }
            if is_twin_band && d2 < best_twin_d2 {
                best_twin_d2 = d2;
                best_twin_id = c.id;
            }
        }

        let twin_id = best_twin_id;
        if best_same_idx != usize::MAX {
            let c = &mut self.entities[best_same_idx];
            c.count = c.count.saturating_add(1);
            c.freshness = (c.freshness + 0.14).min(1.0);
            let step = (plasticity / (c.count.min(32) as f32)).clamp(0.015, 0.25);
            for k in 0..ENTITY_FEAT_DIM {
                c.center[k] += (e.features[k] - c.center[k]) * step;
            }
            return (c.id, twin_id);
        }

        if self.entities.len() >= MAX_CONCEPTS {
            if let Some((worst, _)) = self
                .entities
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.freshness
                        .partial_cmp(&b.freshness)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.entities.swap_remove(worst);
                self.forgotten_concepts += 1;
            }
        }
        let id = self.next_entity_id;
        self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
        self.entities.push(EntityConcept {
            id,
            is_agent: e.is_agent,
            dist_band: band,
            center: e.features,
            count: 1,
            freshness: 0.85,
        });
        (id, twin_id)
    }

    /// Classifies an entity, nudging the closest matching prototype or minting a new one.
    pub fn classify_or_mint_entity(
        &mut self,
        e: &PerceivedEntity,
        sal: &FeatureSalience,
        plasticity: f32,
    ) -> u16 {
        let band = dist_band(e.dist_norm);
        let mut best_idx = usize::MAX;
        let mut best_d2 = f32::INFINITY;
        for (idx, c) in self.entities.iter().enumerate() {
            if c.is_agent != e.is_agent || c.dist_band != band {
                continue;
            }
            let d2 = sal.entity_dist_sq(&e.features, &c.center);
            if d2 < best_d2 {
                best_d2 = d2;
                best_idx = idx;
            }
        }
        if best_idx != usize::MAX && best_d2 < MET_BEFORE {
            let c = &mut self.entities[best_idx];
            c.count = c.count.saturating_add(1);
            c.freshness = (c.freshness + 0.14).min(1.0);
            let step = (plasticity / (c.count.min(32) as f32)).clamp(0.015, 0.25);
            for k in 0..ENTITY_FEAT_DIM {
                c.center[k] += (e.features[k] - c.center[k]) * step;
            }
            return c.id;
        }

        if self.entities.len() >= MAX_CONCEPTS {
            if let Some((worst, _)) = self
                .entities
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.freshness
                        .partial_cmp(&b.freshness)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.entities.swap_remove(worst);
                self.forgotten_concepts += 1;
            }
        }
        let id = self.next_entity_id;
        self.next_entity_id = self.next_entity_id.wrapping_add(1).max(1);
        self.entities.push(EntityConcept {
            id,
            is_agent: e.is_agent,
            dist_band: band,
            center: e.features,
            count: 1,
            freshness: 0.85,
        });
        id
    }

    /// Classifies self context without mutating prototypes.
    pub fn lookup_self(&self, feat: &[f32; SELF_FEAT_DIM], sal: &FeatureSalience) -> Option<u16> {
        let mut best_id = 0u16;
        let mut best_d2 = f32::INFINITY;
        for p in &self.self_protos {
            let d2 = sal.self_dist_sq(feat, &p.center);
            if d2 < best_d2 {
                best_d2 = d2;
                best_id = p.id;
            }
        }
        if best_id != 0 && best_d2 < 0.1296 {
            Some(best_id)
        } else {
            None
        }
    }

    /// Classifies self context, updating or minting a bounded prototype.
    pub fn classify_or_mint_self(
        &mut self,
        feat: &[f32; SELF_FEAT_DIM],
        sal: &FeatureSalience,
        plasticity: f32,
    ) -> u16 {
        let mut best_idx = usize::MAX;
        let mut best_d2 = f32::INFINITY;
        for (idx, p) in self.self_protos.iter().enumerate() {
            let d2 = sal.self_dist_sq(feat, &p.center);
            if d2 < best_d2 {
                best_d2 = d2;
                best_idx = idx;
            }
        }
        if best_idx != usize::MAX && best_d2 < 0.0900 {
            let p = &mut self.self_protos[best_idx];
            p.count = p.count.saturating_add(1);
            p.freshness = (p.freshness + 0.14).min(1.0);
            let step = (plasticity / (p.count.min(32) as f32)).clamp(0.015, 0.25);
            for k in 0..SELF_FEAT_DIM {
                p.center[k] += (feat[k] - p.center[k]) * step;
            }
            return p.id;
        }

        if self.self_protos.len() >= MAX_SELF_PROTOS {
            if let Some((worst, _)) = self
                .self_protos
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.freshness
                        .partial_cmp(&b.freshness)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                self.self_protos.swap_remove(worst);
                self.forgotten_concepts += 1;
            }
        }
        let id = self.next_self_id;
        self.next_self_id = self.next_self_id.wrapping_add(1).max(1);
        self.self_protos.push(SelfProto {
            id,
            center: *feat,
            count: 1,
            freshness: 0.85,
            usual_later: RunningMean::default(),
        });
        id
    }

    /// Natural time-based decay and pruning of stale unused prototypes.
    pub fn decay_and_prune(&mut self, amount: f32) {
        for c in &mut self.entities {
            c.freshness = (c.freshness - amount).max(0.0);
        }
        let before_e = self.entities.len();
        self.entities.retain(|c| c.freshness > 0.02);
        self.forgotten_concepts += (before_e - self.entities.len()) as u64;

        for p in &mut self.self_protos {
            p.freshness = (p.freshness - amount).max(0.0);
        }
        let before_s = self.self_protos.len();
        self.self_protos.retain(|p| p.freshness > 0.02);
        self.forgotten_concepts += (before_s - self.self_protos.len()) as u64;
    }
}
