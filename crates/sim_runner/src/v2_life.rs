//! One shared life loop for every v2 world: perceive, decide, act, live with the outcome,
//! be born, die. Experiments differ only in which world and which mind they plug in.

use crate::doings::Wilderness;
use env_v2::{AlienChemistryEnv, CoopFrontierEnv, CrisisFrontierEnv, MacroArenaEnv, WildernessAdapter};
use mind_core::v2::{
    MacroHumanMind, MacroMindConfig, UniversalMind, UniversalObservation, UniversalRandomMind,
    ENTITY_FEAT_DIM,
};
use world_core::DeathCause;

#[inline]
pub fn agent_seed(world_seed: u64, tick: u64, idx: usize) -> u64 {
    let mut z = world_seed
        ^ tick.wrapping_mul(0x9e3779b97f4a7c15)
        ^ (idx as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 30)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// `None` is the random baseline.
pub fn make_mind(cfg: Option<MacroMindConfig>) -> Box<dyn UniversalMind> {
    match cfg {
        Some(cfg) => Box::new(MacroHumanMind::new_with_config(cfg)),
        None => Box::new(UniversalRandomMind::new()),
    }
}

/// A world that bodies can live in, seen from the experiment's side.
pub trait Habitat {
    fn begin_tick(&mut self) {}
    /// Number of body slots in use.
    fn slots(&self) -> usize;
    fn alive(&self, i: usize) -> bool;
    fn generation(&self, _i: usize) -> u32 {
        0
    }
    /// What body `i` perceives when it has to choose.
    fn perceive(&self, i: usize, out: &mut UniversalObservation);
    /// What body `i` perceives of the result. Options may be left out.
    fn perceive_outcome(&self, i: usize, out: &mut UniversalObservation) {
        self.perceive(i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize);
    /// Whether this choice is to rest. Only for counting, and only where there is such a choice.
    fn rests(&self, _obs: &UniversalObservation, _choice: usize) -> bool {
        false
    }
    fn finish_tick(&mut self);
    /// `(slot, generation)` of every child born in the tick that just finished.
    fn births(&self) -> Vec<(usize, u32)> {
        Vec::new()
    }
    fn death_cause(&self, _i: usize) -> Option<DeathCause> {
        None
    }
}

impl Habitat for AlienChemistryEnv {
    fn slots(&self) -> usize {
        self.agents.len()
    }
    fn alive(&self, i: usize) -> bool {
        self.agents[i].alive
    }
    fn perceive(&self, i: usize, out: &mut UniversalObservation) {
        self.fill_observation(i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        self.apply_action(i, obs.options[choice]);
    }
    fn finish_tick(&mut self) {
        self.step_end();
    }
}

impl Habitat for MacroArenaEnv {
    fn begin_tick(&mut self) {
        MacroArenaEnv::begin_tick(self);
    }
    fn slots(&self) -> usize {
        self.agents.len()
    }
    fn alive(&self, i: usize) -> bool {
        self.agents[i].alive
    }
    fn generation(&self, i: usize) -> u32 {
        self.agents[i].generation
    }
    fn perceive(&self, i: usize, out: &mut UniversalObservation) {
        self.fill_observation(i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        self.apply_action(i, obs, choice);
    }
    fn finish_tick(&mut self) {
        MacroArenaEnv::finish_tick(self);
    }
    fn births(&self) -> Vec<(usize, u32)> {
        self.births_this_tick.iter().map(|b| (b.slot_idx, b.generation)).collect()
    }
}

impl Habitat for CrisisFrontierEnv {
    fn begin_tick(&mut self) {
        CrisisFrontierEnv::begin_tick(self);
    }
    fn slots(&self) -> usize {
        self.agents.len()
    }
    fn alive(&self, i: usize) -> bool {
        self.agents[i].alive
    }
    fn generation(&self, i: usize) -> u32 {
        self.agents[i].generation
    }
    fn perceive(&self, i: usize, out: &mut UniversalObservation) {
        self.fill_observation(i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        self.apply_action(i, obs, choice);
    }
    fn finish_tick(&mut self) {
        CrisisFrontierEnv::finish_tick(self);
    }
    fn births(&self) -> Vec<(usize, u32)> {
        self.births_this_tick.iter().map(|b| (b.slot_idx, b.generation)).collect()
    }
}

impl Habitat for CoopFrontierEnv {
    fn begin_tick(&mut self) {
        CoopFrontierEnv::begin_tick(self);
    }
    fn slots(&self) -> usize {
        self.agents.len()
    }
    fn alive(&self, i: usize) -> bool {
        self.agents[i].alive
    }
    fn generation(&self, i: usize) -> u32 {
        self.agents[i].generation
    }
    fn perceive(&self, i: usize, out: &mut UniversalObservation) {
        self.fill_observation(i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        self.apply_action(i, obs, choice);
    }
    fn finish_tick(&mut self) {
        CoopFrontierEnv::finish_tick(self);
    }
    fn births(&self) -> Vec<(usize, u32)> {
        self.births_this_tick.iter().map(|b| (b.slot_idx, b.generation)).collect()
    }
}

impl Habitat for Wilderness {
    fn begin_tick(&mut self) {
        self.world.begin_tick();
    }
    fn slots(&self) -> usize {
        self.world.bodies.len()
    }
    fn alive(&self, i: usize) -> bool {
        self.world.bodies[i].alive
    }
    fn generation(&self, i: usize) -> u32 {
        self.world.bodies[i].generation
    }
    fn perceive(&self, i: usize, out: &mut UniversalObservation) {
        WildernessAdapter::fill_observation(&self.world, i, out);
    }
    fn perceive_outcome(&self, i: usize, out: &mut UniversalObservation) {
        WildernessAdapter::fill_outcome_observation(&self.world, i, out);
    }
    fn act(&mut self, i: usize, obs: &UniversalObservation, choice: usize) {
        let (action, _) = WildernessAdapter::to_world_action(obs, choice);
        self.doings.before(&self.world, i, &action);
        WildernessAdapter::let_it_be_seen(&mut self.world, i, obs, choice);
        self.world.apply_agent_action(i, action);
    }
    fn rests(&self, obs: &UniversalObservation, choice: usize) -> bool {
        obs.options[choice].verb == 0
    }
    fn finish_tick(&mut self) {
        self.world.finish_tick();
        self.doings.after_tick(&self.world);
    }
    fn births(&self) -> Vec<(usize, u32)> {
        let w = &self.world;
        w.births_this_tick.iter().map(|b| (b.slot_idx, w.bodies[b.slot_idx].generation)).collect()
    }
    fn death_cause(&self, i: usize) -> Option<DeathCause> {
        Some(self.world.bodies[i].death_cause)
    }
}

/// What all lives of one run add up to.
#[derive(Clone, Debug, Default)]
pub struct LifeTally {
    pub lives: u64,
    pub ticks_lived: u64,
    /// Lives and ticks of everyone born during the run.
    pub born_lives: u64,
    pub born_ticks: u64,
    pub births: u64,
    pub max_generation: u32,
    pub end_living: u64,
    pub starved: u64,
    pub froze: u64,
    pub injured: u64,
    pub old_age: u64,
    pub concepts: u64,
    pub habits: u64,
    pub habit_fires: u64,
    pub routines: u64,
    pub routine_fires: u64,
    pub deliberate_fires: u64,
    pub social_priors: u64,
    /// Choices made while nothing was lacking, and how many of them were to rest.
    pub calm: u64,
    pub calm_rest: u64,
    pub salience: [f64; ENTITY_FEAT_DIM],
}

impl LifeTally {
    fn close_life(&mut self, mind: &dyn UniversalMind, ticks: u64, generation: u32) {
        let tel = mind.telemetry();
        self.lives += 1;
        self.ticks_lived += ticks;
        if generation > 0 {
            self.born_lives += 1;
            self.born_ticks += ticks;
        }
        self.concepts += tel.concepts_active as u64;
        self.habits += tel.habits_active as u64;
        self.habit_fires += tel.habit_fires;
        self.routines += tel.routines_active as u64;
        self.routine_fires += tel.routine_fires;
        self.deliberate_fires += tel.deliberate_fires;
        self.social_priors += tel.social_priors_seeded;
        for (sum, w) in self.salience.iter_mut().zip(mind.salience_weights()) {
            *sum += *w as f64;
        }
    }

    fn count_death(&mut self, cause: Option<DeathCause>) {
        match cause {
            Some(DeathCause::Starvation) => self.starved += 1,
            Some(DeathCause::Hypothermia) => self.froze += 1,
            Some(DeathCause::Injury) => self.injured += 1,
            Some(DeathCause::OldAge) => self.old_age += 1,
            Some(DeathCause::Alive) | None => {}
        }
    }
}

/// Lets everyone in `world` live for up to `ticks`, with a blank mind for every newborn.
pub fn live<H: Habitat>(
    world: &mut H,
    cfg: Option<MacroMindConfig>,
    max_slots: usize,
    ticks: u64,
    seed: u64,
) -> LifeTally {
    let mut minds: Vec<Box<dyn UniversalMind>> = (0..max_slots).map(|_| make_mind(cfg)).collect();
    let mut obs = vec![UniversalObservation::default(); max_slots];
    let mut living = vec![false; max_slots];
    let mut lived = vec![0u64; max_slots];
    let mut generation = vec![0u32; max_slots];
    let mut born = vec![false; max_slots];
    let mut tally = LifeTally::default();
    for i in 0..world.slots() {
        living[i] = world.alive(i);
        generation[i] = world.generation(i);
    }

    for t in 0..ticks {
        world.begin_tick();
        let mut anyone = false;
        for i in 0..world.slots() {
            if !world.alive(i) {
                continue;
            }
            anyone = true;
            lived[i] += 1;
            world.perceive(i, &mut obs[i]);
            let choice = minds[i].decide(&obs[i], agent_seed(seed, t, i));
            if obs[i].homeostasis[0] >= 0.75 && obs[i].homeostasis.iter().all(|&h| h > 0.5) {
                tally.calm += 1;
                tally.calm_rest += u64::from(world.rests(&obs[i], choice));
            }
            world.act(i, &obs[i], choice);
        }
        if !anyone {
            break;
        }
        world.finish_tick();

        born.fill(false);
        for (slot, gen) in world.births() {
            // The slot's former body may have died in this very tick.
            if living[slot] {
                tally.close_life(minds[slot].as_ref(), lived[slot], generation[slot]);
            }
            minds[slot] = make_mind(cfg);
            (living[slot], lived[slot], generation[slot], born[slot]) = (true, 0, gen, true);
            tally.births += 1;
            tally.max_generation = tally.max_generation.max(gen);
        }
        for i in 0..world.slots() {
            if born[i] {
                continue;
            }
            if world.alive(i) {
                world.perceive_outcome(i, &mut obs[i]);
                minds[i].observe_outcome(&obs[i]);
            } else if living[i] {
                tally.close_life(minds[i].as_ref(), lived[i], generation[i]);
                tally.count_death(world.death_cause(i));
                living[i] = false;
            }
        }
    }

    for i in 0..world.slots() {
        if living[i] {
            tally.close_life(minds[i].as_ref(), lived[i], generation[i]);
            tally.end_living += u64::from(world.alive(i));
        }
    }
    tally
}
