//! Read-only measurement of starving: who gets through it, whether food was in sight,
//! and what people did while they were dying. Never seen by any mind.

use mind_core::{Action, Perception};

/// A starving stretch begins below this energy (about a quarter of a full body, one day of life)...
const STARTS_BELOW: f32 = 0.25;
/// ...and has been survived once energy is back above this.
const SURVIVED_ABOVE: f32 = 0.40;
/// No body burns more energy than this in one tick, so whoever had less and is gone has starved.
const BURNT_IN_ONE_TICK: f32 = 0.03;
/// The smallest usable nutrition a body can eat (same bar as the physics).
const EDIBLE: f32 = 0.04;

pub const DOING: [&str; 9] = [
    "eat", "move", "rest", "force", "strike", "carry", "signal", "mark", "idle",
];

fn doing_index(action: Action) -> usize {
    match action {
        Action::Eat(_) => 0,
        Action::Move(..) => 1,
        Action::Rest => 2,
        Action::ApplyForceMatter(_) | Action::Bind(_) => 3,
        Action::ApplyForceAgent(_) => 4,
        Action::PickUp(_) | Action::Drop | Action::PlaceCarried => 5,
        Action::EmitSignal(..) => 6,
        Action::MarkSurface(..) => 7,
        Action::Idle => 8,
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Stretch {
    last_energy: f32,
    ticks: u64,
    food_in_sight: u64,
    doing: [u64; DOING.len()],
}

/// Totals over all starving stretches that ended in recovery or in starvation.
#[derive(Clone, Copy, Debug, Default)]
pub struct StarvingTotals {
    pub survived: u64,
    pub died: u64,
    /// Of those who died: how many saw food at any moment of the stretch.
    pub died_saw_food: u64,
    pub dying_ticks: u64,
    pub dying_ticks_food_in_sight: u64,
    pub dying_doing: [u64; DOING.len()],
}

impl StarvingTotals {
    pub fn add(&mut self, o: &StarvingTotals) {
        self.survived += o.survived;
        self.died += o.died;
        self.died_saw_food += o.died_saw_food;
        self.dying_ticks += o.dying_ticks;
        self.dying_ticks_food_in_sight += o.dying_ticks_food_in_sight;
        for (a, b) in self.dying_doing.iter_mut().zip(o.dying_doing) {
            *a += b;
        }
    }

    pub fn survived_share(&self) -> f64 {
        self.survived as f64 / (self.survived + self.died).max(1) as f64
    }

    pub fn describe(&self) -> String {
        let pct = |a: u64, b: u64| 100.0 * a as f64 / b.max(1) as f64;
        let doing: Vec<String> = DOING
            .iter()
            .zip(self.dying_doing)
            .map(|(name, n)| format!("{name} {:.0}%", pct(n, self.dying_ticks)))
            .collect();
        format!(
            "starving days survived: {}/{} ({:.1}%) | of those who died, {:.0}% saw food; food was in sight {:.0}% of their time\n  while dying: {}",
            self.survived,
            self.survived + self.died,
            100.0 * self.survived_share(),
            pct(self.died_saw_food, self.died),
            pct(self.dying_ticks_food_in_sight, self.dying_ticks),
            doing.join(", ")
        )
    }
}

pub struct StarvingTracker {
    slots: Vec<Option<Stretch>>,
    pub totals: StarvingTotals,
}

impl StarvingTracker {
    pub fn new(slots: usize) -> Self {
        Self {
            slots: vec![None; slots],
            totals: StarvingTotals::default(),
        }
    }

    /// Records one living person's decision.
    pub fn observe(&mut self, slot: usize, p: &Perception, action: Action) {
        if p.energy < STARTS_BELOW && self.slots[slot].is_none() {
            self.slots[slot] = Some(Stretch::default());
        }
        if p.energy > SURVIVED_ABOVE && self.slots[slot].take().is_some() {
            self.totals.survived += 1;
        }
        let Some(stretch) = &mut self.slots[slot] else {
            return;
        };
        let food_in_sight = p
            .carrying
            .iter()
            .chain(&p.local_objects)
            .any(|o| o.usable_nutrition() > EDIBLE);
        stretch.last_energy = p.energy;
        stretch.ticks += 1;
        stretch.food_in_sight += u64::from(food_in_sight);
        stretch.doing[doing_index(action)] += 1;
    }

    /// Someone new now lives in this slot. If a stretch is still open, its person died in this very
    /// tick and the slot was reused before the death could be seen.
    pub fn born(&mut self, slot: usize) {
        if let Some(stretch) = self.slots[slot] {
            self.died(slot, stretch.last_energy < BURNT_IN_ONE_TICK);
        }
    }

    /// Records a death; only starvation ends a stretch as "died".
    pub fn died(&mut self, slot: usize, of_starvation: bool) {
        let Some(stretch) = self.slots[slot].take() else {
            return;
        };
        if of_starvation {
            self.totals.add(&StarvingTotals {
                survived: 0,
                died: 1,
                died_saw_food: u64::from(stretch.food_in_sight > 0),
                dying_ticks: stretch.ticks,
                dying_ticks_food_in_sight: stretch.food_in_sight,
                dying_doing: stretch.doing,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mind_core::MatterView;

    /// A baby can be born into the slot of someone who died in the same tick.
    #[test]
    fn a_baby_in_a_dead_persons_slot_is_not_a_recovery() {
        let at = |energy: f32| Perception { energy, ..Default::default() };
        let mut t = StarvingTracker::new(1);
        t.observe(0, &at(0.2), Action::Rest);
        t.observe(0, &at(0.005), Action::Rest);
        t.born(0);
        t.observe(0, &at(0.8), Action::Rest);
        assert_eq!((t.totals.survived, t.totals.died), (0, 1));
    }

    #[test]
    fn counts_recoveries_and_starvation_deaths_only() {
        let at = |energy: f32, food: bool| Perception {
            energy,
            local_objects: food
                .then(|| MatterView { nutrition: 0.5, dx: 3, ..Default::default() })
                .into_iter()
                .collect(),
            ..Default::default()
        };
        let mut t = StarvingTracker::new(3);
        // Slot 0 recovers, slot 1 starves beside food, slot 2 dies of something else while starving.
        t.observe(0, &at(0.2, false), Action::Rest);
        t.observe(0, &at(0.35, false), Action::Rest);
        assert_eq!(t.totals.survived, 0, "not yet out of danger");
        t.observe(0, &at(0.5, false), Action::Rest);
        t.observe(0, &at(0.5, false), Action::Rest);
        t.observe(1, &at(0.2, false), Action::Idle);
        t.observe(1, &at(0.1, true), Action::EmitSignal([1, 0, 0, 0], 1));
        t.died(1, true);
        t.observe(2, &at(0.2, true), Action::Rest);
        t.died(2, false);
        let s = t.totals;
        assert_eq!((s.survived, s.died, s.died_saw_food), (1, 1, 1));
        assert_eq!((s.dying_ticks, s.dying_ticks_food_in_sight), (2, 1));
        assert_eq!((s.dying_doing[6], s.dying_doing[8]), (1, 1));
        assert_eq!(s.survived_share(), 0.5);
    }
}
