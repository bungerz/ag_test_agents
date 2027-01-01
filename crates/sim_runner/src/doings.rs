//! What people do with the land and with each other, counted from outside. Only watches:
//! nothing in here ever reaches a mind or changes a world.

use env_v2::wilderness::VIEW_RADIUS;
use world_core::scales::{CHILDHOOD_TICKS, PLANT_FULL_ENOUGH, SEASON_TICKS, TOO_LITTLE_TO_FEED};
use world_core::{MatterKind, World, WorldAction};

#[derive(Clone, Copy, Debug, Default)]
struct Life {
    id: u64,
    alive: bool,
    /// Born during the run, and not yet counted as grown up or as having died young.
    growing: bool,
    at: (usize, usize),
}

/// Counts for one world. Feed it every action before it is applied, and the world after every tick.
#[derive(Clone, Debug, Default)]
pub struct Doings {
    plant_strikes: u64,
    empty_plant_strikes: u64,
    bites: u64,
    /// Bites of something that feeds nobody.
    useless_bites: u64,
    grew_up: u64,
    died_young: u64,
    /// Pairs near each other who both lived another season, and how many were near again then.
    near_pairs: u64,
    near_pairs_still: u64,
    /// The same for all pairs, near or not: what chance alone would give.
    all_pairs: u64,
    all_pairs_near: u64,
    lives: Vec<Life>,
    a_season_ago: Vec<Life>,
}

fn near(a: &Life, b: &Life) -> bool {
    a.at.0.abs_diff(b.at.0).max(a.at.1.abs_diff(b.at.1)) <= VIEW_RADIUS
}

impl Doings {
    /// Notes what person `who` is about to do.
    pub fn before(&mut self, world: &World, who: usize, action: &WorldAction) {
        if let WorldAction::Eat(what) = *action {
            let mouthful = what.or(world.bodies[who].carrying).and_then(|o| world.objects.get(o));
            let feeds = mouthful.is_some_and(|o| o.props.usable_nutrition() > TOO_LITTLE_TO_FEED);
            self.bites += 1;
            self.useless_bites += u64::from(!feeds);
        }
        if let WorldAction::ApplyForceMatter(target) = *action {
            let Some(o) = world.objects.get(target) else { return };
            if o.alive && o.kind == MatterKind::LivingPlant {
                self.plant_strikes += 1;
                self.empty_plant_strikes += u64::from(o.growth < PLANT_FULL_ENOUGH);
            }
        }
    }

    pub fn after_tick(&mut self, world: &World) {
        self.lives.resize(world.bodies.len(), Life::default());
        for (life, b) in self.lives.iter_mut().zip(&world.bodies) {
            let gone = life.id != b.id || !b.alive;
            if life.growing && gone {
                self.died_young += 1;
                life.growing = false;
            }
            if b.alive {
                if life.id != b.id {
                    life.growing = b.generation > 0;
                }
                if life.growing && b.age_ticks >= CHILDHOOD_TICKS {
                    self.grew_up += 1;
                    life.growing = false;
                }
            }
            (life.id, life.alive, life.at) = (b.id, b.alive, (b.x, b.y));
        }
        if world.tick % SEASON_TICKS as u64 == 0 {
            self.compare_with_a_season_ago();
        }
    }

    fn compare_with_a_season_ago(&mut self) {
        let both: Vec<(&Life, &Life)> = self
            .a_season_ago
            .iter()
            .zip(&self.lives)
            .filter(|(then, now)| then.alive && now.alive && then.id == now.id)
            .collect();
        for (i, (then_a, now_a)) in both.iter().enumerate() {
            for (then_b, now_b) in &both[i + 1..] {
                let now = u64::from(near(now_a, now_b));
                self.all_pairs += 1;
                self.all_pairs_near += now;
                if near(then_a, then_b) {
                    self.near_pairs += 1;
                    self.near_pairs_still += now;
                }
            }
        }
        self.a_season_ago.clone_from(&self.lives);
    }

    /// Everything counted, with what the world itself keeps count of.
    pub fn metrics(&self, world: &World) -> [(&'static str, f64); 21] {
        [
            ("plant_strikes", self.plant_strikes),
            ("empty_plant_strikes", self.empty_plant_strikes),
            ("bites", self.bites),
            ("useless_bites", self.useless_bites),
            ("grew_up", self.grew_up),
            ("died_young", self.died_young),
            ("near_pairs", self.near_pairs),
            ("near_pairs_still", self.near_pairs_still),
            ("all_pairs", self.all_pairs),
            ("all_pairs_near", self.all_pairs_near),
            ("shaped", world.total_shape_events),
            ("bound", world.total_bind_events),
            ("fires", world.total_fire_starts),
            ("shelters", world.total_shelter_placements),
            ("marks", world.total_marks_made),
            ("gives", world.total_gives),
            ("food_gives", world.total_food_gives),
            ("joint_strikes", world.total_combined_force_hits),
            ("joint_kills", world.total_large_fauna_coop_kills),
            ("joint_lifts", world.total_heavy_boulder_coop_moves),
            ("eats", world.bodies.iter().map(|b| b.eat_count as u64).sum()),
        ]
        .map(|(k, v)| (k, v as f64))
    }
}

/// The wilderness as an experiment sees it.
pub struct Wilderness {
    pub world: World,
    pub doings: Doings,
}

impl Wilderness {
    pub fn new(world: World) -> Self {
        Self { world, doings: Doings::default() }
    }

    pub fn metrics(&self) -> [(&'static str, f64); 21] {
        self.doings.metrics(&self.world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::{Dna, WorldPreset};

    fn land_with(people: &[(usize, usize)]) -> World {
        let mut world = World::new(48, 48, WorldPreset::ALL[0], 5);
        for &(x, y) in people {
            let dna = Dna::sample_baseline(&mut world.rng);
            world.spawn_body(x, y, dna, true);
        }
        world
    }

    #[test]
    fn strikes_on_full_and_empty_plants_are_told_apart() {
        let mut world = land_with(&[(10, 10)]);
        let plant = world
            .objects
            .iter()
            .position(|o| o.alive && o.kind == MatterKind::LivingPlant)
            .expect("there is a plant");
        let mut seen = Doings::default();
        for growth in [0.9, 0.2] {
            world.objects[plant].growth = growth;
            seen.before(&world, 0, &WorldAction::ApplyForceMatter(plant));
        }
        seen.before(&world, 0, &WorldAction::Rest);
        assert_eq!((seen.plant_strikes, seen.empty_plant_strikes), (2, 1));
    }

    #[test]
    fn useless_bites_are_told_from_meals() {
        let mut world = land_with(&[(10, 10)]);
        let thing = (0..world.objects.len())
            .find(|&o| world.objects[o].alive && world.objects[o].kind != MatterKind::LivingPlant)
            .expect("something lies around");
        let mut seen = Doings::default();
        for nutrition in [0.9, 0.0] {
            let p = &mut world.objects[thing].props;
            (p.nutrition, p.decay, p.hardness) = (nutrition, 0.0, 0.0);
            seen.before(&world, 0, &WorldAction::Eat(Some(thing)));
        }
        world.bodies[0].carrying = None;
        seen.before(&world, 0, &WorldAction::Eat(None));
        assert_eq!((seen.bites, seen.useless_bites), (3, 2));
    }

    #[test]
    fn people_who_stay_together_are_told_from_people_who_part() {
        let mut world = land_with(&[(10, 10), (11, 10), (30, 30)]);
        let mut seen = Doings::default();
        world.tick = SEASON_TICKS as u64;
        seen.after_tick(&world);
        world.tick *= 2;
        seen.after_tick(&world);
        assert_eq!((seen.near_pairs, seen.near_pairs_still), (1, 1));
        assert_eq!((seen.all_pairs, seen.all_pairs_near), (3, 1));
        world.bodies[1].x = 40;
        world.tick += SEASON_TICKS as u64;
        seen.after_tick(&world);
        assert_eq!((seen.near_pairs, seen.near_pairs_still), (2, 1));
    }

    #[test]
    fn children_grow_up_or_die_young() {
        let mut world = land_with(&[(10, 10), (11, 10)]);
        for b in &mut world.bodies {
            (b.generation, b.age_ticks) = (1, 0);
        }
        let mut seen = Doings::default();
        seen.after_tick(&world);
        world.bodies[0].age_ticks = CHILDHOOD_TICKS;
        world.bodies[1].alive = false;
        seen.after_tick(&world);
        seen.after_tick(&world);
        assert_eq!((seen.grew_up, seen.died_young), (1, 1));
    }
}
