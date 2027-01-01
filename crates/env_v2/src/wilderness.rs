//! World 1: Universal protocol adapter wrapping `world_core::World`.
//! Exposes raw unnamed continuous features and opaque primitive motor options —
//! zero domain-specific predicates or macro-action names.

use mind_core::v2::{
    ActionOption, PerceivedEntity, UniversalObservation, CUE_DIM, ENTITY_FEAT_DIM, SIGNAL_DIM,
};
use mind_core::FeelingSignals;
use world_core::scales::{CHILDHOOD_TICKS, LIFT_RATIO};
use world_core::{MatterKind, MatterObject, World, WorldAction};

pub const VIEW_RADIUS: usize = 4;
pub const HEAR_RADIUS: usize = 6;

/// Stateless adapter mapping `world_core::World` to/from `UniversalObservation` / `ActionOption`.
pub struct WildernessAdapter;

impl WildernessAdapter {
    #[inline]
    fn matter_features(obj: &MatterObject) -> [f32; ENTITY_FEAT_DIM] {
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
        ]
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
            anger: b.feelings.anger,
            pride: b.feelings.pride,
            care: b.feelings.care,
            unfairness: b.feelings.unfairness,
            comfort: b.feelings.comfort,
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

        let mut heard_tok1 = 0.0f32;
        let mut heard_tok2 = 0.0f32;
        let mut heard_dir_pos_x = 0.0f32;
        let mut heard_dir_neg_x = 0.0f32;
        let mut heard_dir_pos_y = 0.0f32;
        let mut heard_dir_neg_y = 0.0f32;
        let mut best_sig_d = usize::MAX;
        out.entities.clear();

        // 1. Collect nearby living bodies (up to 4 closest within VIEW_RADIUS) and check heard signals.
        let mut agent_candidates = [(0usize, 0usize, 0i8, 0i8); 16];
        let mut n_ag = 0usize;
        world.for_each_body_near(bx, by, HEAR_RADIUS, |j| {
            if j == agent_idx {
                return;
            }
            let ob = &world.bodies[j];
            let dx = (ob.x as i32 - bx as i32).clamp(-127, 127) as i8;
            let dy = (ob.y as i32 - by as i32).clamp(-127, 127) as i8;
            let d = dx.unsigned_abs().max(dy.unsigned_abs()) as usize;
            if ob.last_signal.1 > 0 {
                if ob.last_signal.0[0] == 2 {
                    heard_tok2 = 1.0;
                } else {
                    heard_tok1 = 1.0;
                }
                if d < best_sig_d {
                    best_sig_d = d;
                    heard_dir_pos_x = if dx > 0 { 1.0 } else { 0.0 };
                    heard_dir_neg_x = if dx < 0 { 1.0 } else { 0.0 };
                    heard_dir_pos_y = if dy > 0 { 1.0 } else { 0.0 };
                    heard_dir_neg_y = if dy < 0 { 1.0 } else { 0.0 };
                }
            }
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
            if ob.last_signal.1 > 0 {
                for k in 0..(ob.last_signal.1 as usize).min(SIGNAL_DIM) {
                    sig[k] = (ob.last_signal.0[k] as f32 / 4.0).clamp(0.0, 1.0);
                }
            }
            let mut feats = [0.0f32; ENTITY_FEAT_DIM];
            feats[0] = (ob.strength / 2.0).clamp(0.0, 1.0);
            feats[1] = 0.25;
            feats[2] = c_sharp;
            feats[5] = c_food;
            feats[7] = ob.warmth;
            feats[9] = ob.feelings.comfort;
            feats[13] = if ob.age_ticks < CHILDHOOD_TICKS { 1.0 } else { 0.0 };
            feats[14] = c_any;

            out.entities.push(PerceivedEntity {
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
                last_param: 0,
                last_signal: sig,
                apparent_state: ob.feelings.comfort,
            });
        }

        // 2. Ring-ordered early-stop scan for nearby matter (d = 0, 1, 2..=VIEW_RADIUS, cap 10, zero sort).
        const MAX_MATTER: usize = 10;
        let mut matter_candidates = [(0usize, 0usize, 0i8, 0i8); MAX_MATTER];
        let mut n_mat = 0usize;
        let w = world.width;
        let h = world.height;
        let mut local_mark1 = 0.0f32;
        let mut local_mark2 = 0.0f32;

        // Ring 0: exact tile (bx, by), up to 4 living objects.
        let mut pushed0 = 0usize;
        for &oidx in &world.tiles[by * w + bx].objects {
            let obj = &world.objects[oidx];
            if obj.alive {
                if obj.marks.len > 0 && obj.marks.clarity > 0.01 {
                    if obj.marks.tokens[0] == 2 {
                        local_mark2 = local_mark2.max(obj.marks.clarity);
                    } else {
                        local_mark1 = local_mark1.max(obj.marks.clarity);
                    }
                }
                if n_mat < MAX_MATTER && pushed0 < 4 {
                    matter_candidates[n_mat] = (0, oidx, 0, 0);
                    n_mat += 1;
                    pushed0 += 1;
                }
            }
        }

        // Ring 1: adjacent 8 neighbors (up to 2 objects per tile), breaking immediately at MAX_MATTER.
        if n_mat < MAX_MATTER {
            let i_min_x = bx.saturating_sub(1);
            let i_max_x = (bx + 1).min(w - 1);
            let i_min_y = by.saturating_sub(1);
            let i_max_y = (by + 1).min(h - 1);
            'ring1: for ty in i_min_y..=i_max_y {
                let row = ty * w;
                let dy = (ty as i32 - by as i32) as i8;
                for tx in i_min_x..=i_max_x {
                    if tx == bx && ty == by {
                        continue;
                    }
                    let dx = (tx as i32 - bx as i32) as i8;
                    let mut tp = 0usize;
                    for &oidx in &world.tiles[row + tx].objects {
                        if world.objects[oidx].alive {
                            matter_candidates[n_mat] = (1, oidx, dx, dy);
                            n_mat += 1;
                            tp += 1;
                            if n_mat >= MAX_MATTER {
                                break 'ring1;
                            }
                            if tp >= 2 {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Outer perimeter rings r = 2..=VIEW_RADIUS: walk only the Chebyshev ring perimeter,
        // taking at most 1 living object per tile and stopping as soon as MAX_MATTER is reached.
        if n_mat < MAX_MATTER {
            let bx_i = bx as i32;
            let by_i = by as i32;
            let w_i = w as i32;
            let h_i = h as i32;
            'rings: for r in 2..=(VIEW_RADIUS as i32) {
                let r_u = r as usize;
                let min_x = (bx_i - r).max(0);
                let max_x = (bx_i + r).min(w_i - 1);
                let min_y = (by_i - r).max(0);
                let max_y = (by_i + r).min(h_i - 1);
                // Top and bottom edges of ring r
                for &ty_i in &[by_i - r, by_i + r] {
                    if ty_i < 0 || ty_i >= h_i {
                        continue;
                    }
                    let row = (ty_i as usize) * w;
                    let dy = (ty_i - by_i) as i8;
                    for tx_i in min_x..=max_x {
                        for &oidx in &world.tiles[row + (tx_i as usize)].objects {
                            if world.objects[oidx].alive {
                                matter_candidates[n_mat] = (r_u, oidx, (tx_i - bx_i) as i8, dy);
                                n_mat += 1;
                                if n_mat >= MAX_MATTER {
                                    break 'rings;
                                }
                                break;
                            }
                        }
                    }
                }
                // Left and right edges of ring r (excluding corners already scanned)
                let inner_min_y = min_y.max(by_i - r + 1);
                let inner_max_y = max_y.min(by_i + r - 1);
                if inner_min_y <= inner_max_y {
                    for &tx_i in &[bx_i - r, bx_i + r] {
                        if tx_i < 0 || tx_i >= w_i {
                            continue;
                        }
                        let tx_u = tx_i as usize;
                        let dx = (tx_i - bx_i) as i8;
                        for ty_i in inner_min_y..=inner_max_y {
                            let row = (ty_i as usize) * w;
                            for &oidx in &world.tiles[row + tx_u].objects {
                                if world.objects[oidx].alive {
                                    matter_candidates[n_mat] = (r_u, oidx, dx, (ty_i - by_i) as i8);
                                    n_mat += 1;
                                    if n_mat >= MAX_MATTER {
                                        break 'rings;
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        for &(d, oidx, dx, dy) in &matter_candidates[..n_mat] {
            let obj = &world.objects[oidx];
            out.entities.push(PerceivedEntity {
                handle: oidx,
                identity: 0,
                is_agent: false,
                dist_norm: (d as f32 / VIEW_RADIUS as f32).clamp(0.0, 1.0),
                dir: [
                    (dx as f32 / VIEW_RADIUS as f32).clamp(-1.0, 1.0),
                    (dy as f32 / VIEW_RADIUS as f32).clamp(-1.0, 1.0),
                ],
                features: Self::matter_features(obj),
                last_verb: 255,
                last_param: 0,
                last_signal: [0.0; SIGNAL_DIM],
                apparent_state: 0.0,
            });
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
            0.0,
            0.0,
            0.0,
        ];
        out.ambient_cues = [0.0; CUE_DIM];
        out.ambient_cues[0] = heard_tok1;
        out.ambient_cues[1] = heard_tok2;
        out.ambient_cues[2] = local_mark1;
        out.ambient_cues[3] = local_mark2;
        out.ambient_cues[4] = heard_dir_pos_x;
        out.ambient_cues[5] = heard_dir_neg_x;
        out.ambient_cues[6] = heard_dir_pos_y;
        out.ambient_cues[7] = heard_dir_neg_y;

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

        // Pass A: emit locomotion (Approach/Retreat) and same-tile Eat across all visible entities first
        // so dense contact tiles never truncate Approach options to d = 2..=4 entities.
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
            } else if !ent.is_agent {
                let is_plant = ent.features[10] > 0.5;
                let is_fauna = ent.features[11] > 0.5;
                // verb 4: Eat on same tile (dist == 0)
                if !is_plant && !is_fauna {
                    out.options.push(ActionOption {
                        verb: 4,
                        target_slot: Some(slot_u16),
                        param: 0,
                    });
                }
            }
        }

        // Pass B: contact/adjacent physical manipulations (dist <= 1 => dist_norm <= 0.26).
        for (slot, ent) in out.entities.iter().enumerate() {
            if ent.dist_norm > 0.26 {
                continue;
            }
            let slot_u16 = slot as u16;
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
            if out.options.len() >= 48 {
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
