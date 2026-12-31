//! Adapter bridging `world_core` and `mind_core` strictly through the SensoryMotor contract.
//! Ensures invisible lineage metadata is never exposed to minds.

use mind_core::{Action, AgentView, FeelingSignals, MatterView, Perception};
use world_core::scales::{DAY_TICKS, YEAR_TICKS};
use world_core::{MatterKind, MatterObject, World, WorldAction};

pub const VIEW_RADIUS: usize = 4;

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
        is_living_plant: obj.kind == MatterKind::LivingPlant,
        is_fauna: obj.kind == MatterKind::Fauna,
        is_placed: obj.is_placed,
        part_count: obj.part_count,
        mark_tokens: obj.marks.tokens,
        mark_len: obj.marks.len,
        mark_clarity: obj.marks.clarity,
    }
}

/// Fills a preallocated `Perception` buffer for `agent_idx` with zero steady-state allocations.
pub fn fill_perception(
    world: &World,
    agent_idx: usize,
    body_snapshot: &[(usize, usize, bool)],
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
    out.carrying = b.carrying.and_then(|cidx| {
        let obj = &world.objects[cidx];
        if obj.alive {
            Some(to_matter_view(cidx, obj, bx, by))
        } else {
            None
        }
    });

    out.local_objects.clear();
    let min_x = bx.saturating_sub(VIEW_RADIUS);
    let max_x = (bx + VIEW_RADIUS).min(world.width - 1);
    let min_y = by.saturating_sub(VIEW_RADIUS);
    let max_y = (by + VIEW_RADIUS).min(world.height - 1);
    for ty in min_y..=max_y {
        let row = ty * world.width;
        let dy = ty.abs_diff(by);
        for tx in min_x..=max_x {
            let distant = tx.abs_diff(bx).max(dy) >= 2;
            let t = &world.tiles[row + tx];
            let mut pushed = 0usize;
            for &oidx in &t.objects {
                let obj = &world.objects[oidx];
                if obj.alive {
                    out.local_objects.push(to_matter_view(oidx, obj, bx, by));
                    pushed += 1;
                    if distant && pushed >= 3 {
                        break;
                    }
                }
            }
        }
    }

    out.nearby_agents.clear();
    for (j, &(ox, oy, alive)) in body_snapshot.iter().enumerate() {
        if j == agent_idx || !alive {
            continue;
        }
        if ox.abs_diff(bx) <= VIEW_RADIUS && oy.abs_diff(by) <= VIEW_RADIUS {
            let ob = &world.bodies[j];
            out.nearby_agents.push(AgentView {
                handle: j,
                dx: (ox as i32 - bx as i32).clamp(-127, 127) as i8,
                dy: (oy as i32 - by as i32).clamp(-127, 127) as i8,
                action_tag: ob.last_action_tag,
                signal_tokens: ob.last_signal.0,
                signal_len: ob.last_signal.1,
                carrying_any: ob.carrying.is_some(),
                apparent_comfort: ob.feelings.comfort,
            });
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
