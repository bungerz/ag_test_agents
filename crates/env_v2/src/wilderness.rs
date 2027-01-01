//! World 1: Universal protocol adapter wrapping `world_core::World`.
//! Exposes raw unnamed continuous features and opaque primitive motor options —
//! zero domain-specific predicates or macro-action names.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SIGNAL_DIM,
};
use mind_core::FeelingSignals;
use world_core::scales::{CHILDHOOD_TICKS, DAY_TICKS, LIFT_RATIO, YEAR_TICKS};
use world_core::{FeelingState, MatterKind, MatterObject, World, WorldAction};

pub const VIEW_RADIUS: usize = 4;
pub const HEAR_RADIUS: usize = 6;
/// Things made out at once.
const MATTER_IN_VIEW: usize = 10;

const TILES_IN_VIEW: usize = (2 * VIEW_RADIUS + 1) * (2 * VIEW_RADIUS + 1);
/// Every tile in view as `(dx, dy, distance)`, ring after ring. Within a ring the four sides take
/// turns, so that wherever one stops looking, no side was favoured.
static LOOK_ORDER: [(i32, i32, usize); TILES_IN_VIEW] = {
    let mut order = [(0, 0, 0); TILES_IN_VIEW];
    let (mut n, mut d) = (1, 1);
    while d <= VIEW_RADIUS as i32 {
        let mut along = 0;
        while along < 2 * d {
            // One step further along each side, starting straight ahead and going round the corner.
            let (a, b) = if along < d { (d, along) } else { (2 * d - along, d) };
            let sides = [(a, b), (-a, -b), (-b, a), (b, -a)];
            let mut side = 0;
            while side < 4 {
                order[n] = (sides[side].0, sides[side].1, d as usize);
                n += 1;
                side += 1;
            }
            along += 1;
        }
        d += 1;
    }
    order
};

/// Stateless adapter mapping `world_core::World` to/from `UniversalObservation` / `ActionOption`.
pub struct WildernessAdapter;

impl WildernessAdapter {
    #[inline]
    fn matter_features(world: &World, obj: &MatterObject) -> [f32; ENTITY_FEAT_DIM] {
        let p = obj.props;
        [
            (p.mass / 3.0).clamp(0.0, 1.0),
            p.hardness,
            p.sharpness,
            p.flexibility,
            p.moisture,
            p.usable_nutrition(),
            p.decay,
            p.temperature,
            p.viability,
            p.durability,
            if obj.kind == MatterKind::LivingPlant { 1.0 } else { 0.0 },
            if obj.kind == MatterKind::Fauna { 1.0 } else { 0.0 },
            if obj.is_placed { 1.0 } else { 0.0 },
            (obj.part_count as f32 / 4.0).clamp(0.0, 1.0),
            obj.marks.clarity,
            if obj.marks.len > 0 {
                (obj.marks.tokens[0] as f32 / 4.0).clamp(0.0, 1.0)
            } else {
                0.0
            },
            // How full a living plant is: little when stripped or just sprouted, much when laden.
            if world.enable_fullness_sight { obj.growth } else { 0.0 },
        ]
    }

    /// Lets others see what someone is doing, and to what.
    pub fn let_it_be_seen(world: &mut World, agent_idx: usize, obs: &UniversalObservation, choice: usize) {
        let option = obs.options[choice];
        let body = &mut world.bodies[agent_idx];
        body.last_visible_schema = option.verb;
        body.last_visible_param = option.param;
        body.last_visible_target = obs.target_of(option);
    }

    /// Populates a reusable `UniversalObservation` for `agent_idx` with raw entities and valid primitive options.
    pub fn fill_observation(world: &World, agent_idx: usize, out: &mut UniversalObservation) {
        Self::fill_observation_inner(world, agent_idx, out, true);
    }

    /// Populates a reusable `UniversalObservation` after `finish_tick` for `observe_outcome`,
    /// skipping primitive `ActionOption` construction.
    pub fn fill_outcome_observation(
        world: &World,
        agent_idx: usize,
        out: &mut UniversalObservation,
    ) {
        Self::fill_observation_inner(world, agent_idx, out, false);
    }

    fn fill_observation_inner(
        world: &World,
        agent_idx: usize,
        out: &mut UniversalObservation,
        build_options: bool,
    ) {
        let b = &world.bodies[agent_idx];
        let bx = b.x;
        let by = b.y;
        let ti = world.tile_idx(bx, by);
        let tile = &world.tiles[ti];

        out.tick = world.tick;
        out.age_ratio = (b.age_ticks as f32 / b.max_lifespan.max(1) as f32).clamp(0.0, 1.0);
        out.homeostasis = [b.energy, b.warmth, b.integrity, b.stamina];
        out.feelings = FeelingSignals {
            closeness: b.feelings.closeness,
            fear: b.feelings.fear,
            curiosity: b.feelings.curiosity,
            newness: b.feelings.newness,
            anger: b.feelings.anger,
            pride: b.feelings.pride,
            care: b.feelings.care,
            unfairness: b.feelings.unfairness,
            // Feelings are only worked out at the end of a tick. Comfort is there from birth.
            comfort: FeelingState::comfort_of(b.homeostasis()),
            homeostatic_delta: b.feelings.homeostatic_delta,
        };
        out.last_contact_harm_id = b.last_harmed_by;
        out.last_contact_help_id = b.last_received_from;

        let carry_feats = b
            .carrying
            .and_then(|cidx| {
                let o = &world.objects[cidx];
                if o.alive {
                    Some(o.props)
                } else {
                    None
                }
            });
        let season_phase = ((world.tick % YEAR_TICKS as u64) as f32) / YEAR_TICKS as f32;
        let day_phase = ((world.tick % DAY_TICKS as u64) as f32) / DAY_TICKS as f32;

        // Cues 0-1: the two sounds a body can make.
        out.cues = [0.0; CUE_DIM];
        out.entities.clear();

        // 1. Collect nearby living bodies (up to 4 closest within VIEW_RADIUS) and check heard signals.
        let mut agent_candidates = [(0usize, 0usize, 0i8, 0i8); 16];
        let mut n_ag = 0usize;
        world.for_each_body_near(bx, by, HEAR_RADIUS, |j| {
            if j == agent_idx {
                return;
            }
            let ob = &world.bodies[j];
            if let (1.., token @ 1..=2) = (ob.audible_signal.1, ob.audible_signal.0[0]) {
                out.cues[token as usize - 1] = 1.0;
            }
            let dx = (ob.x as i32 - bx as i32).clamp(-127, 127) as i8;
            let dy = (ob.y as i32 - by as i32).clamp(-127, 127) as i8;
            let d = dx.unsigned_abs().max(dy.unsigned_abs()) as usize;
            if d <= VIEW_RADIUS && n_ag < 16 {
                agent_candidates[n_ag] = (d, j, dx, dy);
                n_ag += 1;
            }
        });
        let ag_slice = &mut agent_candidates[..n_ag];
        ag_slice.sort_unstable_by_key(|&(d, _, _, _)| d);
        for &(d, j, dx, dy) in ag_slice.iter().take(4) {
            let ob = &world.bodies[j];
            let (c_any, c_sharp, c_food) = ob
                .carrying
                .map(|cidx| {
                    let o = &world.objects[cidx];
                    (
                        1.0f32,
                        o.props.sharpness,
                        o.props.usable_nutrition(),
                    )
                })
                .unwrap_or((0.0, 0.0, 0.0));
            let mut sig = [0.0f32; SIGNAL_DIM];
            if ob.audible_signal.1 > 0 {
                for k in 0..(ob.audible_signal.1 as usize).min(SIGNAL_DIM) {
                    sig[k] = (ob.audible_signal.0[k] as f32 / 4.0).clamp(0.0, 1.0);
                }
            }
            let mut feats = [0.0f32; ENTITY_FEAT_DIM];
            feats[0] = (ob.strength / 2.0).clamp(0.0, 1.0);
            feats[1] = 0.25;
            feats[2] = c_sharp;
            feats[5] = c_food;
            feats[7] = ob.warmth;
            let comfort = FeelingState::comfort_of(ob.homeostasis());
            feats[9] = comfort;
            feats[13] = if ob.age_ticks < CHILDHOOD_TICKS { 1.0 } else { 0.0 };
            feats[14] = c_any;

            out.entities.push(PerceivedEntity {
                doing: None,
                handle: j,
                identity: ob.id,
                is_agent: true,
                dist_norm: (d as f32 / VIEW_RADIUS as f32).clamp(0.0, 1.0),
                dir: [
                    (dx as f32 / VIEW_RADIUS as f32).clamp(-1.0, 1.0),
                    (dy as f32 / VIEW_RADIUS as f32).clamp(-1.0, 1.0),
                ],
                features: feats,
                last_verb: ob.last_visible_schema,
                last_param: ob.last_visible_param,
                last_target: ob.last_visible_target,
                last_signal: sig,
                apparent_state: comfort,
            });
        }

        // 2. Nearby matter, from the nearest outwards. More is made out of a tile the closer it is.
        let mut room = MATTER_IN_VIEW;
        for &(dx, dy, d) in LOOK_ORDER.iter() {
            let (x, y) = (bx as i32 + dx, by as i32 + dy);
            if room == 0 {
                break;
            }
            if !world.in_bounds(x, y) {
                continue;
            }
            let here = &world.tiles[world.tile_idx(x as usize, y as usize)].objects;
            let alive = here.iter().filter(|&&o| world.objects[o].alive);
            for &oidx in alive.take([4, 2, 1][d.min(2)].min(room)) {
                room -= 1;
                out.entities.push(PerceivedEntity {
                doing: None,
                    handle: oidx,
                    identity: 0,
                    is_agent: false,
                    dist_norm: d as f32 / VIEW_RADIUS as f32,
                    dir: [dx as f32 / VIEW_RADIUS as f32, dy as f32 / VIEW_RADIUS as f32],
                    features: Self::matter_features(world, &world.objects[oidx]),
                    last_verb: 255,
                    last_param: 0,
                    last_target: None,
                    last_signal: [0.0; SIGNAL_DIM],
                    apparent_state: 0.0,
                });
            }
        }

        out.self_features = [
            if carry_feats.is_some() { 1.0 } else { 0.0 },
            carry_feats.map(|p| (p.mass / 3.0).clamp(0.0, 1.0)).unwrap_or(0.0),
            carry_feats.map(|p| p.hardness).unwrap_or(0.0),
            carry_feats.map(|p| p.sharpness).unwrap_or(0.0),
            carry_feats.map(|p| p.flexibility).unwrap_or(0.0),
            carry_feats.map(|p| p.usable_nutrition()).unwrap_or(0.0),
            carry_feats.map(|p| p.temperature).unwrap_or(0.0),
            tile.temp,
            tile.shelter,
            season_phase,
            day_phase,
            0.0,
        ];

        out.options.clear();
        if !build_options {
            return;
        }
        // 3. Build physically valid opaque primitive ActionOptions.
        // verb 0: Rest
        out.options.push(ActionOption {
            verb: 0,
            target_slot: None,
            param: 0,
        });
        // verb 1: Explore movement (4 cardinal headings)
        for dir_p in 0..4u8 {
            out.options.push(ActionOption {
                verb: 1,
                target_slot: None,
                param: dir_p,
            });
        }
        // Carrying-based self options
        if b.carrying.is_some() {
            // verb 4 (None): Eat carried
            out.options.push(ActionOption {
                verb: 4,
                target_slot: None,
                param: 0,
            });
            // verb 6: Drop
            out.options.push(ActionOption {
                verb: 6,
                target_slot: None,
                param: 0,
            });
            // verb 7: PlaceCarried
            out.options.push(ActionOption {
                verb: 7,
                target_slot: None,
                param: 0,
            });
        }
        // verb 11: EmitSignal (tokens 1, 2)
        if world.enable_signals {
            out.options.push(ActionOption {
                verb: 11,
                target_slot: None,
                param: 1,
            });
            out.options.push(ActionOption {
                verb: 11,
                target_slot: None,
                param: 2,
            });
        }

        let lift_cap = b.strength * LIFT_RATIO;
        let has_carry = b.carrying.is_some();

        for (slot, ent) in out.entities.iter().enumerate() {
            let slot_u16 = slot as u16;
            if ent.dist_norm > 0.01 {
                // verb 2: Approach entity
                out.options.push(ActionOption {
                    verb: 2,
                    target_slot: Some(slot_u16),
                    param: 0,
                });
                // verb 3: Retreat from agents or fauna
                if ent.is_agent || ent.features[11] > 0.5 {
                    out.options.push(ActionOption {
                        verb: 3,
                        target_slot: Some(slot_u16),
                        param: 0,
                    });
                }
            }
            // Adjacent/contact interactions (dist <= 1 => dist_norm <= 0.26 for VIEW_RADIUS=4)
            if ent.dist_norm <= 0.26 {
                if ent.is_agent {
                    // verb 8: Force against agent
                    out.options.push(ActionOption {
                        verb: 8,
                        target_slot: Some(slot_u16),
                        param: 0,
                    });
                    // verb 10: Give carried to free-handed agent
                    if has_carry && world.enable_give && ent.features[14] < 0.5 {
                        out.options.push(ActionOption {
                            verb: 10,
                            target_slot: Some(slot_u16),
                            param: 0,
                        });
                    }
                } else {
                    let is_plant = ent.features[10] > 0.5;
                    let is_fauna = ent.features[11] > 0.5;
                    // verb 4: Eat on same tile (dist == 0)
                    if ent.dist_norm < 0.01 && !is_plant && !is_fauna {
                        out.options.push(ActionOption {
                            verb: 4,
                            target_slot: Some(slot_u16),
                            param: 0,
                        });
                    }
                    // verb 5: PickUp if hands free and liftable
                    if !has_carry
                        && !is_plant
                        && !is_fauna
                        && ent.features[0] * 3.0 <= lift_cap
                    {
                        out.options.push(ActionOption {
                            verb: 5,
                            target_slot: Some(slot_u16),
                            param: 0,
                        });
                    }
                    // verb 8: ApplyForce on adjacent matter
                    out.options.push(ActionOption {
                        verb: 8,
                        target_slot: Some(slot_u16),
                        param: 0,
                    });
                    // verb 9: Bind if carrying and inanimate
                    if has_carry && !is_plant && !is_fauna {
                        out.options.push(ActionOption {
                            verb: 9,
                            target_slot: Some(slot_u16),
                            param: 0,
                        });
                    }
                    // verb 12: MarkSurface on inanimate matter
                    if world.enable_marks && !is_plant && !is_fauna && ent.features[9] >= 0.25 {
                        out.options.push(ActionOption {
                            verb: 12,
                            target_slot: Some(slot_u16),
                            param: 1,
                        });
                    }
                }
            }
            if out.options.len() >= 44 {
                break;
            }
        }
    }

    /// Translates the chosen `ActionOption` index back into a concrete `world_core::WorldAction`.
    pub fn to_world_action(obs: &UniversalObservation, opt_idx: usize) -> (WorldAction, u8) {
        let Some(&opt) = obs.options.get(opt_idx) else {
            return (WorldAction::Idle, 255);
        };
        let target_ent = opt.target_slot.and_then(|s| obs.entities.get(s as usize));
        let act = match opt.verb {
            0 => WorldAction::Rest,
            1 => {
                let dirs = [(1i8, 0i8), (-1, 0), (0, 1), (0, -1)];
                let (dx, dy) = dirs[(opt.param as usize) % dirs.len()];
                WorldAction::Move(dx, dy)
            }
            2 => {
                if let Some(e) = target_ent {
                    let dx = if e.dir[0] > 0.05 {
                        1
                    } else if e.dir[0] < -0.05 {
                        -1
                    } else {
                        0
                    };
                    let dy = if e.dir[1] > 0.05 {
                        1
                    } else if e.dir[1] < -0.05 {
                        -1
                    } else {
                        0
                    };
                    WorldAction::Move(dx, dy)
                } else {
                    WorldAction::Idle
                }
            }
            3 => {
                if let Some(e) = target_ent {
                    let dx = if e.dir[0] > 0.05 {
                        -1
                    } else if e.dir[0] < -0.05 {
                        1
                    } else {
                        0
                    };
                    let dy = if e.dir[1] > 0.05 {
                        -1
                    } else if e.dir[1] < -0.05 {
                        1
                    } else {
                        0
                    };
                    WorldAction::Move(dx, dy)
                } else {
                    WorldAction::Idle
                }
            }
            4 => match target_ent {
                Some(e) if !e.is_agent => WorldAction::Eat(Some(e.handle)),
                None => WorldAction::Eat(None),
                _ => WorldAction::Idle,
            },
            5 => match target_ent {
                Some(e) if !e.is_agent => WorldAction::PickUp(e.handle),
                _ => WorldAction::Idle,
            },
            6 => WorldAction::Drop,
            7 => WorldAction::PlaceCarried,
            8 => match target_ent {
                Some(e) if e.is_agent => WorldAction::ApplyForceAgent(e.handle),
                Some(e) => WorldAction::ApplyForceMatter(e.handle),
                None => WorldAction::Idle,
            },
            9 => match target_ent {
                Some(e) if !e.is_agent => WorldAction::Bind(e.handle),
                _ => WorldAction::Idle,
            },
            10 => match target_ent {
                Some(e) if e.is_agent => WorldAction::GiveCarried(e.handle),
                _ => WorldAction::Idle,
            },
            11 => WorldAction::EmitSignal([opt.param.max(1), 0, 0, 0], 1),
            12 => match target_ent {
                Some(e) if !e.is_agent => WorldAction::MarkSurface(e.handle, [1, 0, 0, 0], 1),
                _ => WorldAction::Idle,
            },
            _ => WorldAction::Idle,
        };
        (act, opt.verb)
    }
}
