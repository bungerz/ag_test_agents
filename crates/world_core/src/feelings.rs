//! Raw internal feelings computed purely from body state and immediate surroundings.
//! Outputs scalar intensities only — never behavioral directives.

use crate::body::Dna;

#[derive(Clone, Copy, Debug, Default)]
pub struct FeelingState {
    /// Warmth of being near other living bodies.
    pub closeness: f32,
    /// Alarm from physical harm, sudden danger, or steep bodily deficit.
    pub fear: f32,
    /// Drive triggered by unfamiliar physical state or surroundings.
    pub curiosity: f32,
    /// What unfamiliar surroundings alone stir up, however comfortable the body is.
    pub newness: f32,
    /// Irritation from pain, injury, or thwarted physical state.
    pub anger: f32,
    /// Satisfaction from recent bodily improvement or successful exertion.
    pub pride: f32,
    /// Concern triggered by nearby young or distressed bodies.
    pub care: f32,
    /// Resentment when harmed or losing energy without reciprocal gain.
    pub unfairness: f32,
    /// Overall bodily comfort in [0.0, 1.0].
    pub comfort: f32,
    /// Net change in bodily well-being since the previous step.
    pub homeostatic_delta: f32,
}

impl FeelingState {
    /// Overall bodily comfort in this state.
    pub fn comfort_of([energy, warmth, integrity, stamina]: [f32; 4]) -> f32 {
        (energy * 0.35 + warmth * 0.30 + integrity * 0.25 + stamina * 0.10).clamp(0.0, 1.0)
    }

    /// Computes raw feeling scalars from physical/bodily state alone.
    #[allow(clippy::too_many_arguments)]
    pub fn compute(
        dna: &Dna,
        energy: f32,
        warmth: f32,
        integrity: f32,
        stamina: f32,
        prev: [f32; 4],
        harm_this_tick: f32,
        nearby_bodies: usize,
        nearby_distressed_young: bool,
        nearby_distressed_relief: f32,
        novelty_stimulus: f32,
    ) -> Self {
        let d_energy = energy - prev[0];
        let d_warmth = warmth - prev[1];
        let d_integ = integrity - prev[2];
        let d_stam = stamina - prev[3];
        let homeostatic_delta =
            d_energy * 2.2 + d_warmth * 1.6 + d_integ * 3.0 + d_stam * 0.35;

        let comfort = Self::comfort_of([energy, warmth, integrity, stamina]);
        let deficit = (1.0 - comfort).clamp(0.0, 1.0);
        let proximity = (nearby_bodies as f32 / 4.0).clamp(0.0, 1.0);

        Self {
            closeness: (proximity * dna.closeness_sens
                + nearby_distressed_relief.clamp(0.0, 1.0) * 0.45 * dna.care_sens)
                .clamp(0.0, 1.0),
            fear: ((harm_this_tick * 3.0 + (0.45 - warmth).max(0.0) * 1.2 + (0.35 - energy).max(0.0) * 1.1)
                * dna.fear_sens)
                .clamp(0.0, 1.0),
            curiosity: ((novelty_stimulus.clamp(0.0, 1.0) * 0.7 + comfort * 0.3)
                * dna.curiosity_sens)
                .clamp(0.0, 1.0),
            newness: (novelty_stimulus.clamp(0.0, 1.0) * 0.7 * dna.curiosity_sens).clamp(0.0, 1.0),
            anger: ((harm_this_tick * 3.5 + deficit * 0.25) * dna.anger_sens).clamp(0.0, 1.0),
            pride: ((homeostatic_delta.max(0.0) * 6.0) * dna.pride_sens).clamp(0.0, 1.0),
            care: (if nearby_distressed_young { 0.8 } else { 0.0 } * dna.care_sens).clamp(0.0, 1.0),
            unfairness: ((harm_this_tick * 4.0) * dna.unfairness_sens).clamp(0.0, 1.0),
            comfort,
            homeostatic_delta,
        }
    }
}
