//! Non-learning control baselines for honest scientific comparison.

use crate::interface::{Action, AutonomousMind, MindTelemetry, Perception};

#[inline]
fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

/// Chooses uniformly among valid primitive physical actions with zero memory.
#[derive(Clone, Debug, Default)]
pub struct RandomMind;

impl RandomMind {
    pub fn new() -> Self {
        Self
    }
}

impl AutonomousMind for RandomMind {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action {
        let r = mix64(rng_seed);
        let choice = (r % 10) as u8;
        match choice {
            0..=4 => {
                let dx = (((r >> 8) % 3) as i8) - 1;
                let dy = (((r >> 12) % 3) as i8) - 1;
                Action::Move(dx, dy)
            }
            5 => Action::Rest,
            6 => {
                if let Some(obj) = perception
                    .local_objects
                    .iter()
                    .find(|o| o.chebyshev_dist() == 0 && o.usable_nutrition() > 0.04)
                {
                    Action::Eat(Some(obj.handle))
                } else if perception.carrying.is_some() {
                    Action::Eat(None)
                } else {
                    Action::Idle
                }
            }
            7 => {
                if perception.carrying.is_none() {
                    if let Some(obj) = perception
                        .local_objects
                        .iter()
                        .find(|o| o.chebyshev_dist() <= 1 && !o.is_living_plant && !o.is_fauna)
                    {
                        Action::PickUp(obj.handle)
                    } else {
                        Action::Idle
                    }
                } else {
                    Action::Drop
                }
            }
            8 => {
                if let Some(obj) = perception
                    .local_objects
                    .iter()
                    .find(|o| o.chebyshev_dist() <= 1)
                {
                    Action::ApplyForceMatter(obj.handle)
                } else {
                    Action::Idle
                }
            }
            _ => Action::Idle,
        }
    }

    fn observe_outcome(&mut self, _next: &Perception) {}

    fn telemetry(&self) -> MindTelemetry {
        MindTelemetry::default()
    }
}

/// Minimal non-learning reflex baseline:
/// eats if nutritious matter is on its exact tile and hungry, rests if exhausted, else wanders.
#[derive(Clone, Debug, Default)]
pub struct SimpleReflexMind;

impl SimpleReflexMind {
    pub fn new() -> Self {
        Self
    }
}

impl AutonomousMind for SimpleReflexMind {
    fn decide(&mut self, perception: &Perception, rng_seed: u64) -> Action {
        if perception.energy < 0.72 {
            if let Some(c) = perception.carrying {
                if c.usable_nutrition() > 0.04 {
                    return Action::Eat(None);
                }
            }
            if let Some(obj) = perception
                .local_objects
                .iter()
                .find(|o| o.chebyshev_dist() == 0 && o.usable_nutrition() > 0.04)
            {
                return Action::Eat(Some(obj.handle));
            }
        }
        if perception.stamina < 0.22 {
            return Action::Rest;
        }
        let r = mix64(rng_seed);
        let dirs = [
            (1i8, 0i8),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ];
        let (dx, dy) = dirs[(r as usize) % dirs.len()];
        Action::Move(dx, dy)
    }

    fn observe_outcome(&mut self, _next: &Perception) {}

    fn telemetry(&self) -> MindTelemetry {
        MindTelemetry::default()
    }
}
