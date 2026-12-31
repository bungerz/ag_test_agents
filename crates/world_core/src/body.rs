//! Mortal biological bodies, inherited DNA baselines, and lifetime plasticity.

use crate::feelings::FeelingState;
use crate::rng::SeededRng;
use crate::scales::{BASE_HUMAN_STRENGTH, LIFESPAN_TICKS};

/// Inherited biological baseline: 4 physical traits + 8 feeling sensitivities.
/// Encodes zero action rules or cultural knowledge.
#[derive(Clone, Copy, Debug)]
pub struct Dna {
    // 4 body traits
    pub base_frame: f32,
    pub metabolism_rate: f32,
    pub cold_tolerance: f32,
    pub lifespan_scale: f32,
    // 8 feeling sensitivities
    pub closeness_sens: f32,
    pub fear_sens: f32,
    pub curiosity_sens: f32,
    pub anger_sens: f32,
    pub pride_sens: f32,
    pub care_sens: f32,
    pub unfairness_sens: f32,
    pub novelty_sens: f32,
}

impl Dna {
    pub fn sample_baseline(rng: &mut SeededRng) -> Self {
        let mut t = |spread: f32| (1.0 + rng.next_normal() * spread).clamp(0.65, 1.35);
        Self {
            base_frame: t(0.10),
            metabolism_rate: t(0.08),
            cold_tolerance: t(0.12),
            lifespan_scale: t(0.10),
            closeness_sens: t(0.15),
            fear_sens: t(0.15),
            curiosity_sens: t(0.18),
            anger_sens: t(0.15),
            pride_sens: t(0.15),
            care_sens: t(0.15),
            unfairness_sens: t(0.15),
            novelty_sens: t(0.18),
        }
    }

    pub fn inherit(a: &Dna, b: &Dna, rng: &mut SeededRng) -> Self {
        let mut mix = |va: f32, vb: f32, spread: f32| {
            let base = if rng.next_f32() < 0.5 { va } else { vb };
            (base + rng.next_normal() * spread).clamp(0.6, 1.45)
        };
        Self {
            base_frame: mix(a.base_frame, b.base_frame, 0.04),
            metabolism_rate: mix(a.metabolism_rate, b.metabolism_rate, 0.03),
            cold_tolerance: mix(a.cold_tolerance, b.cold_tolerance, 0.04),
            lifespan_scale: mix(a.lifespan_scale, b.lifespan_scale, 0.04),
            closeness_sens: mix(a.closeness_sens, b.closeness_sens, 0.05),
            fear_sens: mix(a.fear_sens, b.fear_sens, 0.05),
            curiosity_sens: mix(a.curiosity_sens, b.curiosity_sens, 0.06),
            anger_sens: mix(a.anger_sens, b.anger_sens, 0.05),
            pride_sens: mix(a.pride_sens, b.pride_sens, 0.05),
            care_sens: mix(a.care_sens, b.care_sens, 0.05),
            unfairness_sens: mix(a.unfairness_sens, b.unfairness_sens, 0.05),
            novelty_sens: mix(a.novelty_sens, b.novelty_sens, 0.06),
        }
    }
}

/// Reason a body ceased living (used for honest scientific diagnostics).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DeathCause {
    Alive = 0,
    Starvation = 1,
    Hypothermia = 2,
    Injury = 3,
    OldAge = 4,
}

/// Physical mortal body inside the world.
#[derive(Clone, Debug)]
pub struct Body {
    pub id: u64,
    pub dna: Dna,
    pub x: usize,
    pub y: usize,
    pub energy: f32,
    pub warmth: f32,
    pub integrity: f32,
    pub stamina: f32,
    pub age_ticks: u32,
    pub max_lifespan: u32,
    /// Current effective physical strength (shaped by DNA and lifetime exertion).
    pub strength: f32,
    /// Lifetime acclimation to cold temperatures.
    pub cold_acclimation: f32,
    /// Currently carried object index into `World::objects`.
    pub carrying: Option<usize>,
    pub alive: bool,
    pub death_cause: DeathCause,
    /// Last broad physical posture/action tag visible to nearby observers.
    pub last_action_tag: u8,
    /// Most recent involuntary/voluntary signal emitted.
    pub last_signal: ([u8; 4], u8),
    /// Whether this body rested during the current tick.
    pub resting_this_tick: bool,
    /// Recent physical harm received this tick (feeds raw pain/fear/anger/unfairness).
    pub harm_this_tick: f32,
    /// Recent energy/warmth change tracked for homeostatic delta.
    pub prev_homeostasis: [f32; 4],
    /// Current raw feeling state.
    pub feelings: FeelingState,
    /// Cumulative cold damage experienced (for seasonal adaptation diagnostics).
    pub total_cold_damage: f32,
    /// Cumulative positive energy eaten.
    pub total_energy_gained: f32,
    /// Number of times this body ate nutrition.
    pub eat_count: u32,
    /// Number of successful force actions performed.
    pub force_count: u32,
    /// Number of times this body started a fire, shaped sharpness, bound, harvested, placed shelter.
    pub fire_starts: u32,
    pub shape_events: u32,
    pub bind_events: u32,
    pub harvest_events: u32,
    pub place_events: u32,
}

impl Body {
    pub fn new(id: u64, dna: Dna, x: usize, y: usize, start_adult: bool) -> Self {
        let max_lifespan = ((LIFESPAN_TICKS as f32) * dna.lifespan_scale).round() as u32;
        let age_ticks = if start_adult {
            (max_lifespan as f32 * 0.14) as u32
        } else {
            0
        };
        let strength = if start_adult {
            BASE_HUMAN_STRENGTH * dna.base_frame
        } else {
            BASE_HUMAN_STRENGTH * dna.base_frame * 0.35
        };
        Self {
            id,
            dna,
            x,
            y,
            energy: 0.90,
            warmth: 0.85,
            integrity: 1.0,
            stamina: 1.0,
            age_ticks,
            max_lifespan,
            strength,
            cold_acclimation: 0.0,
            carrying: None,
            alive: true,
            death_cause: DeathCause::Alive,
            last_action_tag: 0,
            last_signal: ([0; 4], 0),
            resting_this_tick: false,
            harm_this_tick: 0.0,
            prev_homeostasis: [0.90, 0.85, 1.0, 1.0],
            feelings: FeelingState::default(),
            total_cold_damage: 0.0,
            total_energy_gained: 0.0,
            eat_count: 0,
            force_count: 0,
            fire_starts: 0,
            shape_events: 0,
            bind_events: 0,
            harvest_events: 0,
            place_events: 0,
        }
    }

    #[inline]
    pub fn homeostasis(&self) -> [f32; 4] {
        [self.energy, self.warmth, self.integrity, self.stamina]
    }

    #[inline]
    pub fn digest(&self, h: &mut u64) {
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        mix(h, self.id);
        mix(h, self.x as u64);
        mix(h, self.y as u64);
        mix(h, self.alive as u64);
        mix(h, self.age_ticks as u64);
        mix(h, self.carrying.map(|v| v as u64 + 1).unwrap_or(0));
        mix(h, self.energy.to_bits() as u64);
        mix(h, self.warmth.to_bits() as u64);
        mix(h, self.integrity.to_bits() as u64);
        mix(h, self.stamina.to_bits() as u64);
        mix(h, self.strength.to_bits() as u64);
        mix(h, self.cold_acclimation.to_bits() as u64);
    }
}
