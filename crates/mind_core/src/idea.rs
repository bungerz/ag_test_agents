//! Composable causal Idea structures, coarse physical situation bits, and action templates.

use crate::context::ContextEvidence;
use crate::interface::{AgentView, Perception};

/// Hard upper bound on active ideas inside one living mind.
pub const MAX_IDEAS: usize = 192;

/// Number of material-grounded primitive motor schemas.
pub const NUM_TEMPLATES: usize = 37;

/// Bit positions for compact physical situation encoding (`u64`).
pub mod sit {
    pub const HUNGRY: u64 = 1 << 0;
    pub const VERY_HUNGRY: u64 = 1 << 1;
    pub const CHILLY: u64 = 1 << 2;
    pub const COLD: u64 = 1 << 3;
    pub const TIRED: u64 = 1 << 4;
    pub const INJURED: u64 = 1 << 5;
    pub const ENV_COLD: u64 = 1 << 6;
    pub const ON_SHELTER: u64 = 1 << 7;
    pub const CARRY_ANY: u64 = 1 << 8;
    pub const CARRY_NUTR: u64 = 1 << 9;
    pub const CARRY_HARD: u64 = 1 << 10;
    pub const CARRY_SHARP: u64 = 1 << 11;
    pub const CARRY_FLEX: u64 = 1 << 12;
    pub const CARRY_FUEL: u64 = 1 << 13;
    pub const CARRY_WARM: u64 = 1 << 14;
    pub const CARRY_HEAVY: u64 = 1 << 15;
    pub const TILE_NUTR: u64 = 1 << 16;
    pub const TILE_WARM: u64 = 1 << 17;
    pub const NEAR_NUTR: u64 = 1 << 18;
    pub const NEAR_WARM: u64 = 1 << 19;
    pub const NEAR_SHELTER: u64 = 1 << 20;
    pub const NEAR_PLANT: u64 = 1 << 21;
    pub const NEAR_HARD: u64 = 1 << 22;
    pub const NEAR_FLEX: u64 = 1 << 23;
    pub const NEAR_FUEL: u64 = 1 << 24;
    pub const NEAR_FAUNA: u64 = 1 << 25;
    pub const ADJ_PLANT: u64 = 1 << 26;
    pub const ADJ_HARD: u64 = 1 << 27;
    pub const ADJ_FUEL: u64 = 1 << 28;
    pub const ADJ_NUTR: u64 = 1 << 29;
    pub const ADJ_FLEX: u64 = 1 << 30;
    pub const ADJ_FAUNA: u64 = 1 << 31;
    pub const NEAR_AGENT: u64 = 1 << 32;
    pub const NEAR_LARGE_FAUNA: u64 = 1 << 33;
    pub const ADJ_COMPOSITE: u64 = 1 << 34;
    pub const HEARD_SIG_A: u64 = 1 << 35;
    pub const HEARD_SIG_B: u64 = 1 << 36;
    pub const ADJ_MARKABLE: u64 = 1 << 37;
    pub const NEAR_MARKED: u64 = 1 << 38;
    pub const NEAR_FAMILIAR_GOOD: u64 = 1 << 39;
    pub const NEAR_FAMILIAR_BAD: u64 = 1 << 40;
    pub const ADJ_AGENT: u64 = 1 << 41;
    pub const NEAR_FULL_PLANT: u64 = 1 << 42;
    pub const ADJ_FULL_PLANT: u64 = 1 << 43;

    /// Number of situation bits in use.
    pub const COUNT: usize = 44;

    /// Masks out volatile need bits when checking causal environment preconditions.
    pub const ENV_MASK: u64 = !(HUNGRY | VERY_HUNGRY | CHILLY | COLD | TIRED | INJURED);
}

/// Bit positions for observed transition effects (`u32`, aligned with key bits where helpful).
pub mod eff {
    pub const ENERGY_ROSE: u32 = 1 << 0;
    pub const WARMTH_ROSE: u32 = 1 << 1;
    pub const INTEGRITY_ROSE: u32 = 1 << 2;
    pub const STAMINA_ROSE: u32 = 1 << 3;
    pub const GAINED_CARRY: u32 = 1 << 4;
    pub const GAINED_CARRY_NUTR: u32 = 1 << 5;
    pub const REACHED_TILE_NUTR: u32 = 1 << 6;
    pub const REACHED_TILE_WARM: u32 = 1 << 7;
    pub const REACHED_SHELTER: u32 = 1 << 8;
    pub const SHELTER_ROSE: u32 = 1 << 9;
    pub const FIRE_STARTED: u32 = 1 << 10;
    pub const SHARP_ROSE: u32 = 1 << 11;
    pub const BOUND_COMPOSITE: u32 = 1 << 12;
    pub const ADJ_PLANT_GAINED: u32 = 1 << 13;
    pub const ADJ_FUEL_GAINED: u32 = 1 << 14;
    pub const ADJ_HARD_GAINED: u32 = 1 << 15;
    pub const FOOD_CLOSER: u32 = 1 << 16;
    pub const WARM_CLOSER: u32 = 1 << 17;
    pub const MOVED: u32 = 1 << 18;
    pub const NEAR_NUTR_GAINED: u32 = 1 << 19;
    pub const MATTER_SOFTENED: u32 = 1 << 20;
    pub const CLOSENESS_ROSE: u32 = 1 << 21;
    pub const ADJ_FAUNA_GAINED: u32 = 1 << 22;
    pub const SIGNAL_EMITTED: u32 = 1 << 23;
    pub const SURFACE_MARKED: u32 = 1 << 24;
    pub const SIGNAL_CLOSER: u32 = 1 << 26;
    pub const MARK_CLOSER: u32 = 1 << 27;
}

/// Encodes raw sensory perception into a compact situation bitmask.
pub fn encode_situation(p: &Perception) -> (u64, u8, u8) {
    let mut bits = 0u64;
    if p.energy < 0.78 {
        bits |= sit::HUNGRY;
    }
    if p.energy < 0.42 {
        bits |= sit::VERY_HUNGRY;
    }
    if p.warmth < 0.68 {
        bits |= sit::CHILLY;
    }
    if p.warmth < 0.40 {
        bits |= sit::COLD;
    }
    if p.stamina < 0.45 {
        bits |= sit::TIRED;
    }
    if p.integrity < 0.70 {
        bits |= sit::INJURED;
    }
    if p.tile_temp < 0.40 {
        bits |= sit::ENV_COLD;
    }
    if p.tile_shelter >= 0.25 {
        bits |= sit::ON_SHELTER;
    }
    if p.tile_temp >= 0.56 {
        bits |= sit::TILE_WARM;
    }

    if let Some(c) = p.carrying {
        bits |= sit::CARRY_ANY;
        if c.usable_nutrition() >= 0.08 {
            bits |= sit::CARRY_NUTR;
        }
        if c.hardness >= 0.55 {
            bits |= sit::CARRY_HARD;
        }
        if c.sharpness >= 0.35 {
            bits |= sit::CARRY_SHARP;
        }
        if c.flexibility >= 0.45 {
            bits |= sit::CARRY_FLEX;
        }
        if c.is_dry_fuel() {
            bits |= sit::CARRY_FUEL;
        }
        if c.is_warm_source() {
            bits |= sit::CARRY_WARM;
        }
        if c.mass >= 0.40 && c.hardness >= 0.50 {
            bits |= sit::CARRY_HEAVY;
        }
    }

    if !p.nearby_agents.is_empty() {
        bits |= sit::NEAR_AGENT;
        if p.nearby_agents
            .iter()
            .any(|a| a.dx.unsigned_abs().max(a.dy.unsigned_abs()) <= 1)
        {
            bits |= sit::ADJ_AGENT;
        }
    }
    for s in &p.heard_signals {
        if s.token == 1 {
            bits |= sit::HEARD_SIG_A;
        } else if s.token == 2 {
            bits |= sit::HEARD_SIG_B;
        }
    }

    let (around, min_food_dist, min_warm_dist) = encode_place(p, 0, 0);
    (bits | around, min_food_dist, min_warm_dist)
}

/// How far a person sees around themselves.
const SIGHT: u8 = 4;

/// Describes what lies around the place `dx`, `dy` steps away, as far as it is in view: the same
/// words for one's own place and for someone else's.
fn encode_place(p: &Perception, dx: i8, dy: i8) -> (u64, u8, u8) {
    let mut bits = 0u64;
    let mut min_food_dist = 255u8;
    let mut min_warm_dist = 255u8;

    for obj in &p.local_objects {
        let d = obj.dx.abs_diff(dx).max(obj.dy.abs_diff(dy));
        if d > SIGHT {
            continue;
        }
        let nut = obj.usable_nutrition();
        if nut >= 0.06 {
            bits |= sit::NEAR_NUTR;
            if d < min_food_dist {
                min_food_dist = d;
            }
            if d == 0 {
                bits |= sit::TILE_NUTR;
            }
            if d <= 1 {
                bits |= sit::ADJ_NUTR;
            }
        }
        if obj.is_warm_source() {
            bits |= sit::NEAR_WARM;
            if d < min_warm_dist {
                min_warm_dist = d;
            }
        }
        if obj.is_shelter_like() && d >= 1 {
            bits |= sit::NEAR_SHELTER;
        }
        if obj.is_living_plant {
            bits |= sit::NEAR_PLANT;
            if d <= 1 {
                bits |= sit::ADJ_PLANT;
            }
        }
        if obj.is_full_plant() {
            bits |= sit::NEAR_FULL_PLANT;
            if d <= 1 {
                bits |= sit::ADJ_FULL_PLANT;
            }
        }
        if obj.hardness >= 0.65 && !obj.is_living_plant && !obj.is_fauna {
            bits |= sit::NEAR_HARD;
            if d <= 1 {
                bits |= sit::ADJ_HARD;
            }
        }
        if obj.flexibility >= 0.45 && !obj.is_living_plant && !obj.is_fauna {
            bits |= sit::NEAR_FLEX;
            if d <= 1 {
                bits |= sit::ADJ_FLEX;
            }
        }
        if obj.is_dry_fuel() {
            bits |= sit::NEAR_FUEL;
            if d <= 1 {
                bits |= sit::ADJ_FUEL;
            }
        }
        if obj.is_fauna {
            bits |= sit::NEAR_FAUNA;
            if obj.mass >= 1.4 {
                bits |= sit::NEAR_LARGE_FAUNA;
            }
            if d <= 1 {
                bits |= sit::ADJ_FAUNA;
            }
        }
        if obj.part_count >= 2 && d <= 1 {
            bits |= sit::ADJ_COMPOSITE;
        }
        if d <= 1 && !obj.is_living_plant && !obj.is_fauna && obj.durability >= 0.25 {
            bits |= sit::ADJ_MARKABLE;
        }
        if obj.mark_len > 0 && obj.mark_clarity >= 0.15 && d >= 1 {
            bits |= sit::NEAR_MARKED;
        }
    }

    (bits, min_food_dist, min_warm_dist)
}

/// Everything that can be seen of someone else's situation: what lies around them and what kind of
/// thing they carry, never what they feel.
const SEEN_OF_OTHERS: u64 = sit::CARRY_ANY
    | sit::CARRY_NUTR
    | sit::CARRY_SHARP
    | SEEN_NEXT_TO_OTHERS
    | sit::NEAR_NUTR
    | sit::NEAR_WARM
    | sit::NEAR_SHELTER
    | sit::NEAR_PLANT
    | sit::NEAR_FULL_PLANT
    | sit::NEAR_HARD
    | sit::NEAR_FLEX
    | sit::NEAR_FUEL
    | sit::NEAR_FAUNA
    | sit::NEAR_LARGE_FAUNA
    | sit::NEAR_MARKED;
const SEEN_NEXT_TO_OTHERS: u64 = sit::TILE_NUTR
    | sit::ADJ_NUTR
    | sit::ADJ_PLANT
    | sit::ADJ_FULL_PLANT
    | sit::ADJ_HARD
    | sit::ADJ_FUEL
    | sit::ADJ_FLEX
    | sit::ADJ_FAUNA
    | sit::ADJ_COMPOSITE
    | sit::ADJ_MARKABLE;

/// Someone else's situation as a watcher sees it.
#[derive(Clone, Copy, Debug)]
pub struct SeenSituation {
    pub entity_id: u64,
    tick: u64,
    watcher: (usize, usize),
    dist: u8,
    bits: u64,
}

impl SeenSituation {
    pub fn of(a: &AgentView, p: &Perception) -> Self {
        let mut bits = encode_place(p, a.dx, a.dy).0;
        for (seen, bit) in [
            (a.carrying_any, sit::CARRY_ANY),
            (a.carrying_food, sit::CARRY_NUTR),
            (a.carrying_sharp, sit::CARRY_SHARP),
        ] {
            if seen {
                bits |= bit;
            }
        }
        Self {
            entity_id: a.entity_id,
            tick: p.tick,
            watcher: (p.x, p.y),
            dist: a.chebyshev_dist(),
            bits: bits & SEEN_OF_OTHERS,
        }
    }

    /// What was off before and could have been seen coming on by now, and what did come on. What
    /// comes into view because the watcher itself moved is never counted.
    pub fn changes(&self, now: &SeenSituation) -> Option<(u64, u64)> {
        if self.entity_id != now.entity_id || now.tick != self.tick + 1 {
            return None;
        }
        let watched = if self.watcher == now.watcher {
            SEEN_OF_OTHERS
        } else if self.dist < SIGHT && now.dist < SIGHT {
            // Everything next to them was in view both times.
            SEEN_OF_OTHERS & (SEEN_NEXT_TO_OTHERS | sit::CARRY_ANY | sit::CARRY_NUTR | sit::CARRY_SHARP)
        } else {
            sit::CARRY_ANY | sit::CARRY_NUTR | sit::CARRY_SHARP
        };
        let off = watched & !self.bits;
        Some((off, now.bits & off))
    }
}

/// Material-grounded physical motor schemas (zero knowledge of which helps survival).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ActionTemplate {
    EatCarried = 0,
    EatLocalNutritious = 1,
    PickUpNutritious = 2,
    PickUpHard = 3,
    PickUpFlexible = 4,
    PickUpDryFuel = 5,
    PickUpWarm = 6,
    Drop = 7,
    PlaceCarried = 8,
    ApplyForcePlant = 9,
    ApplyForceHard = 10,
    ApplyForceDryFuel = 11,
    ApplyForceNutritious = 12,
    ApplyForceFauna = 13,
    BindFlexible = 14,
    MoveTowardNutritious = 15,
    MoveTowardWarm = 16,
    MoveTowardShelter = 17,
    MoveTowardPlant = 18,
    MoveTowardHard = 19,
    MoveTowardDryFuel = 20,
    MoveExplore = 21,
    Rest = 22,
    MoveTowardFauna = 23,
    MoveTowardAgent = 24,
    EmitSignalA = 25,
    EmitSignalB = 26,
    MoveTowardSignalA = 27,
    MoveTowardSignalB = 28,
    MoveAwayFromSignalA = 29,
    MoveAwayFromSignalB = 30,
    MarkNearbySurface = 31,
    MoveTowardMarked = 32,
    MoveAwayFromAgent = 33,
    ApplyForceAgent = 34,
    ApplyForceFullPlant = 35,
    MoveTowardFullPlant = 36,
}

impl ActionTemplate {
    pub const ALL: [ActionTemplate; NUM_TEMPLATES] = [
        ActionTemplate::EatCarried,
        ActionTemplate::EatLocalNutritious,
        ActionTemplate::PickUpNutritious,
        ActionTemplate::PickUpHard,
        ActionTemplate::PickUpFlexible,
        ActionTemplate::PickUpDryFuel,
        ActionTemplate::PickUpWarm,
        ActionTemplate::Drop,
        ActionTemplate::PlaceCarried,
        ActionTemplate::ApplyForcePlant,
        ActionTemplate::ApplyForceHard,
        ActionTemplate::ApplyForceDryFuel,
        ActionTemplate::ApplyForceNutritious,
        ActionTemplate::ApplyForceFauna,
        ActionTemplate::BindFlexible,
        ActionTemplate::MoveTowardNutritious,
        ActionTemplate::MoveTowardWarm,
        ActionTemplate::MoveTowardShelter,
        ActionTemplate::MoveTowardPlant,
        ActionTemplate::MoveTowardHard,
        ActionTemplate::MoveTowardDryFuel,
        ActionTemplate::MoveExplore,
        ActionTemplate::Rest,
        ActionTemplate::MoveTowardFauna,
        ActionTemplate::MoveTowardAgent,
        ActionTemplate::EmitSignalA,
        ActionTemplate::EmitSignalB,
        ActionTemplate::MoveTowardSignalA,
        ActionTemplate::MoveTowardSignalB,
        ActionTemplate::MoveAwayFromSignalA,
        ActionTemplate::MoveAwayFromSignalB,
        ActionTemplate::MarkNearbySurface,
        ActionTemplate::MoveTowardMarked,
        ActionTemplate::MoveAwayFromAgent,
        ActionTemplate::ApplyForceAgent,
        ActionTemplate::ApplyForceFullPlant,
        ActionTemplate::MoveTowardFullPlant,
    ];

    /// Minimal physical precondition bit required to even attempt the motor schema.
    pub fn physical_req(self) -> u64 {
        match self {
            ActionTemplate::EatCarried => sit::CARRY_ANY,
            ActionTemplate::EatLocalNutritious => sit::TILE_NUTR,
            ActionTemplate::PickUpNutritious => sit::ADJ_NUTR,
            ActionTemplate::PickUpHard => sit::ADJ_HARD,
            ActionTemplate::PickUpFlexible => sit::ADJ_FLEX,
            ActionTemplate::PickUpDryFuel => sit::ADJ_FUEL,
            ActionTemplate::PickUpWarm => sit::NEAR_WARM,
            ActionTemplate::Drop => sit::CARRY_ANY,
            ActionTemplate::PlaceCarried => sit::CARRY_ANY,
            ActionTemplate::ApplyForcePlant => sit::ADJ_PLANT,
            ActionTemplate::ApplyForceHard => sit::ADJ_HARD,
            ActionTemplate::ApplyForceDryFuel => sit::ADJ_FUEL,
            ActionTemplate::ApplyForceNutritious => sit::ADJ_NUTR,
            ActionTemplate::ApplyForceFauna => sit::ADJ_FAUNA,
            ActionTemplate::BindFlexible => sit::CARRY_ANY | sit::ADJ_FLEX,
            ActionTemplate::MoveTowardNutritious => sit::NEAR_NUTR,
            ActionTemplate::MoveTowardWarm => sit::NEAR_WARM,
            ActionTemplate::MoveTowardShelter => sit::NEAR_SHELTER,
            ActionTemplate::MoveTowardPlant => sit::NEAR_PLANT,
            ActionTemplate::MoveTowardHard => sit::NEAR_HARD,
            ActionTemplate::MoveTowardDryFuel => sit::NEAR_FUEL,
            ActionTemplate::MoveExplore => 0,
            ActionTemplate::Rest => 0,
            ActionTemplate::MoveTowardFauna => sit::NEAR_FAUNA,
            ActionTemplate::MoveTowardAgent => sit::NEAR_AGENT,
            ActionTemplate::EmitSignalA => 0,
            ActionTemplate::EmitSignalB => 0,
            ActionTemplate::MoveTowardSignalA => sit::HEARD_SIG_A,
            ActionTemplate::MoveTowardSignalB => sit::HEARD_SIG_B,
            ActionTemplate::MoveAwayFromSignalA => sit::HEARD_SIG_A,
            ActionTemplate::MoveAwayFromSignalB => sit::HEARD_SIG_B,
            ActionTemplate::MarkNearbySurface => sit::ADJ_MARKABLE,
            ActionTemplate::MoveTowardMarked => sit::NEAR_MARKED,
            ActionTemplate::MoveAwayFromAgent => sit::NEAR_AGENT,
            ActionTemplate::ApplyForceAgent => sit::ADJ_AGENT,
            ActionTemplate::ApplyForceFullPlant => sit::ADJ_FULL_PLANT,
            ActionTemplate::MoveTowardFullPlant => sit::NEAR_FULL_PLANT,
        }
    }

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Strictly invisible audit tag describing how an Idea first entered this mind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IdeaSource {
    SelfInvented = 0,
    ObservedCopy = 1,
    ArtifactReverseEng = 2,
}

/// Body of a learned causal idea: either a single primitive schema or a reusable chunk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdeaBody {
    Primitive(ActionTemplate),
    Chunk([u64; 2]),
}

/// One learned causal unit inside a GrowingIdeaMind.
#[derive(Clone, Debug)]
pub struct Idea {
    pub id: u64,
    /// Invisible provenance lineage ID for honest scientific tracking.
    pub lineage_id: u64,
    /// Strictly invisible audit metadata (never read by decision/selection logic).
    pub origin_body_id: u64,
    pub origin_gen: u32,
    pub cultural_hops: u32,
    pub source: IdeaSource,
    /// 1 for primitives, >1 for hierarchical chunks built from earlier ideas.
    pub depth: u8,
    /// Situation this idea is about: the physical minimum for the action, plus every condition
    /// this mind has learned makes a real difference.
    pub precondition: u64,
    pub body: IdeaBody,
    /// Observed physical transition bits this idea produces.
    pub expected_effects: u32,
    /// Exponentially smoothed lived body changes: [energy, warmth, integrity, stamina, closeness].
    pub expected_delta: [f32; 5],
    /// Lived track record in [-1.0, 1.0].
    pub reality_score: f32,
    pub uses: u32,
    /// Decays over time when unused; drives natural forgetting.
    pub freshness: f32,
    /// Lived outcomes by situation, for single actions only (`None` until first lived).
    pub evidence: Option<Box<ContextEvidence>>,
}
