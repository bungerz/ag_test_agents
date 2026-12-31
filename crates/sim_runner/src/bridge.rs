//! Adapter bridging `world_core` and `mind_core` strictly through the SensoryMotor contract.
//! Ensures invisible lineage metadata is never exposed to minds.

use mind_core::{
    Action, AgentView, AuditProvenance, AutonomousMind, FeelingSignals, HeardSignal, MatterView,
    Perception,
};
use world_core::scales::{CHILDHOOD_TICKS, DAY_TICKS, YEAR_TICKS};
use world_core::{MatterKind, MatterObject, World, WorldAction};

pub const VIEW_RADIUS: usize = 4;
pub const HEAR_RADIUS: usize = 6;

#[inline]
fn to_matter_view(obj_idx: usize, obj: &MatterObject, bx: usize, by: usize) -> MatterView {
    let p = obj.props;
    MatterView {
        handle: obj_idx,
        dx: (obj.x as i32 - bx as i32).clamp(-127, 127) as i8,
        dy: (obj.y as i32 - by as i32).clamp(-127, 127) as i8,
        mass: p.mass,
        hardness: p.hardness,
        sharpness: p.sharpness,
        flexibility: p.flexibility,
        moisture: p.moisture,
        nutrition: p.nutrition,
        decay: p.decay,
        temperature: p.temperature,
        viability: p.viability,
        durability: p.durability,
        growth: obj.growth,
        is_living_plant: obj.kind == MatterKind::LivingPlant,
        is_fauna: obj.kind == MatterKind::Fauna,
        is_placed: obj.is_placed,
        part_count: obj.part_count,
        part_summary: obj.part_summary,
        mark_tokens: obj.marks.tokens,
        mark_len: obj.marks.len,
        mark_clarity: obj.marks.clarity,
    }
}

/// Fills a preallocated `Perception` buffer for `agent_idx` with zero steady-state allocations.
pub fn fill_perception(
    world: &World,
    agent_idx: usize,
    _body_snapshot: &[(usize, usize, bool)],
    out: &mut Perception,
) {
    let b = &world.bodies[agent_idx];
    let bx = b.x;
    let by = b.y;
    let ti = world.tile_idx(bx, by);
    let tile = &world.tiles[ti];

    out.tick = world.tick;
    out.x = bx;
    out.y = by;
    out.world_width = world.width;
    out.world_height = world.height;
    out.energy = b.energy;
    out.warmth = b.warmth;
    out.integrity = b.integrity;
    out.stamina = b.stamina;
    out.strength = b.strength;
    out.age_ratio = (b.age_ticks as f32 / b.max_lifespan.max(1) as f32).clamp(0.0, 1.0);
    out.tile_temp = tile.temp;
    out.tile_shelter = tile.shelter;
    out.season_phase = ((world.tick % YEAR_TICKS as u64) as f32) / YEAR_TICKS as f32;
    out.day_phase = ((world.tick % DAY_TICKS as u64) as f32) / DAY_TICKS as f32;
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
    out.last_harmed_by = b.last_harmed_by;
    out.carrying = b.carrying.and_then(|cidx| {
        let obj = &world.objects[cidx];
        if obj.alive {
            Some(to_matter_view(cidx, obj, bx, by))
        } else {
            None
        }
    });

    out.local_objects.clear();
    // Pass 1: inner 3x3 (dist <= 1) — full interaction fidelity up to 32 objects.
    let in_min_x = bx.saturating_sub(1);
    let in_max_x = (bx + 1).min(world.width - 1);
    let in_min_y = by.saturating_sub(1);
    let in_max_y = (by + 1).min(world.height - 1);
    'inner: for ty in in_min_y..=in_max_y {
        let row = ty * world.width;
        for tx in in_min_x..=in_max_x {
            let t = &world.tiles[row + tx];
            for &oidx in &t.objects {
                let obj = &world.objects[oidx];
                if obj.alive {
                    out.local_objects.push(to_matter_view(oidx, obj, bx, by));
                    if out.local_objects.len() >= 32 {
                        break 'inner;
                    }
                }
            }
        }
    }

    // Pass 2: outer ring (dist 2..=VIEW_RADIUS) — capped at 2/tile and 48 total objects.
    if out.local_objects.len() < 48 {
        let min_x = bx.saturating_sub(VIEW_RADIUS);
        let max_x = (bx + VIEW_RADIUS).min(world.width - 1);
        let min_y = by.saturating_sub(VIEW_RADIUS);
        let max_y = (by + VIEW_RADIUS).min(world.height - 1);
        'outer: for ty in min_y..=max_y {
            let row = ty * world.width;
            let dy = ty.abs_diff(by);
            for tx in min_x..=max_x {
                if tx.abs_diff(bx).max(dy) <= 1 {
                    continue;
                }
                let t = &world.tiles[row + tx];
                let mut pushed = 0usize;
                for &oidx in &t.objects {
                    let obj = &world.objects[oidx];
                    if obj.alive {
                        out.local_objects.push(to_matter_view(oidx, obj, bx, by));
                        pushed += 1;
                        if out.local_objects.len() >= 48 {
                            break 'outer;
                        }
                        if pushed >= 2 {
                            break;
                        }
                    }
                }
            }
        }
    }

    out.nearby_agents.clear();
    out.heard_signals.clear();
    world.for_each_body_near(bx, by, HEAR_RADIUS, |j| {
        if j == agent_idx {
            return;
        }
        let ob = &world.bodies[j];
        let dx = (ob.x as i32 - bx as i32).clamp(-127, 127) as i8;
        let dy = (ob.y as i32 - by as i32).clamp(-127, 127) as i8;
        let dist = dx.unsigned_abs().max(dy.unsigned_abs()) as usize;

        if dist <= VIEW_RADIUS && out.nearby_agents.len() < 8 {
            let (carrying_sharp, carrying_food) = ob
                .carrying
                .map(|cidx| {
                    let o = &world.objects[cidx];
                    (o.props.sharpness >= 0.35, o.props.usable_nutrition() >= 0.08)
                })
                .unwrap_or((false, false));
            out.nearby_agents.push(AgentView {
                handle: j,
                entity_id: ob.id,
                dx,
                dy,
                action_tag: ob.last_action_tag,
                visible_schema: ob.last_visible_schema,
                visible_effects: ob.last_visible_effects,
                signal_tokens: ob.last_signal.0,
                signal_len: ob.last_signal.1,
                carrying_any: ob.carrying.is_some(),
                carrying_sharp,
                carrying_food,
                is_young: ob.age_ticks < CHILDHOOD_TICKS,
                apparent_comfort: ob.feelings.comfort,
            });
        }

        if ob.last_signal.1 > 0 && out.heard_signals.len() < 6 {
            out.heard_signals.push(HeardSignal {
                sender_id: ob.id,
                dx,
                dy,
                token: ob.last_signal.0[0],
            });
        }
    });
}

/// Builds strictly invisible provenance records for scientific cultural-ratchet tracking.
pub fn build_audit_provenance(
    perception: &Perception,
    minds: &[Box<dyn AutonomousMind>],
    out: &mut Vec<AuditProvenance>,
) {
    out.clear();
    for a in &perception.nearby_agents {
        if a.visible_schema < 255 && a.handle < minds.len() {
            if let Some((origin_body_id, origin_gen, cultural_hops)) =
                minds[a.handle].audit_origin_for_schema(a.visible_schema)
            {
                out.push(AuditProvenance {
                    entity_id: a.entity_id,
                    schema: a.visible_schema,
                    origin_body_id,
                    origin_gen,
                    cultural_hops,
                });
            }
        }
    }
}

#[inline]
pub fn to_world_action(action: Action) -> WorldAction {
    match action {
        Action::Idle => WorldAction::Idle,
        Action::Move(dx, dy) => WorldAction::Move(dx, dy),
        Action::PickUp(h) => WorldAction::PickUp(h),
        Action::Drop => WorldAction::Drop,
        Action::PlaceCarried => WorldAction::PlaceCarried,
        Action::Eat(h) => WorldAction::Eat(h),
        Action::ApplyForceMatter(h) => WorldAction::ApplyForceMatter(h),
        Action::ApplyForceAgent(h) => WorldAction::ApplyForceAgent(h),
        Action::Bind(h) => WorldAction::Bind(h),
        Action::Rest => WorldAction::Rest,
        Action::EmitSignal(tok, len) => WorldAction::EmitSignal(tok, len),
        Action::MarkSurface(h, tok, len) => WorldAction::MarkSurface(h, tok, len),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::{Dna, WorldPreset};

    /// Everyone nearby must hear a signal when making exactly one decision, no matter
    /// whether their body slot is processed before or after the speaker's.
    #[test]
    fn every_listener_hears_a_signal_at_exactly_one_decision() {
        for speaker in 0..2usize {
            let listener = 1 - speaker;
            let mut w = World::new(48, 48, WorldPreset::TemperateValley, 1);
            for k in 0..2 {
                let dna = Dna::sample_baseline(&mut w.rng);
                w.spawn_body(20 + 2 * k, 20, dna, true);
            }
            w.rebuild_body_grid();
            let mut p = Perception::default();
            let mut heard_when_deciding = Vec::new();
            for tick in 0..4 {
                w.begin_tick();
                for i in 0..2 {
                    fill_perception(&w, i, &[], &mut p);
                    if i == listener {
                        heard_when_deciding.push(p.heard_signals.len());
                    }
                    if i == speaker && tick == 0 {
                        w.apply_agent_action(i, WorldAction::EmitSignal([1, 0, 0, 0], 1));
                    }
                }
                w.finish_tick();
            }
            assert_eq!(heard_when_deciding, [0, 1, 0, 0], "speaker in slot {speaker}");
        }
    }

    /// A plant laden with fruit and one just stripped must not look the same.
    #[test]
    fn eyes_can_tell_a_full_plant_from_a_stripped_one() {
        let mut world = World::new(24, 24, WorldPreset::ALL[0], 3);
        let slot = {
            let dna = Dna::sample_baseline(&mut world.rng);
            world.spawn_body(12, 12, dna, true)
        };
        world.rebuild_body_grid();
        let see = |world: &World| {
            let mut p = Perception::default();
            fill_perception(world, slot, &[], &mut p);
            let v = p.local_objects.iter().find(|o| o.is_living_plant).copied();
            v.expect("a plant is in view")
        };
        let plant = see(&world).handle;
        world.objects[plant].growth = 0.9;
        assert!(see(&world).is_full_plant());
        world.objects[plant].growth = 0.2;
        assert!(!see(&world).is_full_plant());
    }
}
