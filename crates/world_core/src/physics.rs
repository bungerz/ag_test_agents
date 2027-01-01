//! General material-attribute physics: heat, fire, rot, growth, shaping, binding,
//! combined multi-person force, shelter buffering, path wear, and biology.

use crate::body::{DeathCause, Dna};
use crate::feelings::FeelingState;
use crate::matter::{MatterKind, MatterProps};
use crate::scales::{
    BASE_HUMAN_STRENGTH, BIND_MIN_FLEX, CHILDHOOD_TICKS, COLD_ACCLIMATION_RATE,
    COLD_DAMAGE_MAX_RATE, COLD_DAMAGE_THRESHOLD, COOK_TEMP, DAY_TICKS, DECAY_BASE_RATE,
    ENERGY_BURN_BASE, ENERGY_BURN_REST_MULT, FIRE_FUEL_BURN_RATE, FORCE_ENERGY_COST,
    FORCE_STAMINA_COST, GERMINATION_CHANCE_PER_TICK, HEAL_RATE, IGNITION_TEMP, INFANCY_TICKS,
    INFANT_NURSE_PARENT_COST, INFANT_NURSE_RATE, LIFT_RATIO, MARK_WEATHER_RATE, MAX_LIVING_BODIES,
    MAX_PLANTS_PER_TILE, MAX_SHED_PER_TILE, MOVE_ENERGY_COST, MOVE_STAMINA_COST, OBJECT_COOL_RATE,
    PASSIVE_STAMINA_RECOVERY, PATH_WEAR_DECAY, PATH_WEAR_STEP, PLANT_FULL_ENOUGH,
    PLANT_GROWTH_RATE, TOO_LITTLE_TO_FEED,
    REPRO_COOLDOWN_TICKS, REPRO_ENERGY_COST_PARTNER, REPRO_ENERGY_COST_PRIMARY, REPRO_MIN_AGE,
    REPRO_MIN_ENERGY, REPRO_MIN_INTEGRITY, REPRO_MIN_WARMTH, REST_STAMINA_RECOVERY,
    STRENGTH_PLASTICITY_RATE, WARMTH_CONVERGENCE_RATE,
};
use crate::world::{BirthEvent, PendingForce, World, WorldAction};

impl World {
    /// Prepares a new tick before bodies submit actions.
    pub fn begin_tick(&mut self) {
        self.pending_forces.clear();
        self.births_this_tick.clear();
        for b in &mut self.bodies {
            if b.alive {
                b.prev_homeostasis = b.homeostasis();
                b.prev_comfort = b.feelings.comfort;
                b.resting_this_tick = false;
                b.harm_this_tick = 0.0;
                b.last_harmed_by = 0;
                b.last_received_from = 0;
                b.last_received_nutr = 0.0;
                b.last_signal = ([0; 4], 0);
                b.last_visible_schema = 255;
                b.last_visible_param = 0;
                b.last_visible_target = None;
                b.last_visible_effects = 0;
            }
        }
        self.rebuild_body_grid();
    }

    /// Executes one body's physical action. Force actions against matter are queued
    /// into `pending_forces` so simultaneous hits combine physically.
    pub fn apply_agent_action(&mut self, agent_idx: usize, action: WorldAction) {
        if agent_idx >= self.bodies.len() || !self.bodies[agent_idx].alive {
            return;
        }
        match action {
            WorldAction::Idle => {
                self.bodies[agent_idx].last_action_tag = 0;
            }
            WorldAction::Move(dx, dy) => self.action_move(agent_idx, dx, dy),
            WorldAction::PickUp(obj_idx) => self.action_pickup(agent_idx, obj_idx),
            WorldAction::Drop => self.action_drop(agent_idx),
            WorldAction::PlaceCarried => self.action_place_carried(agent_idx),
            WorldAction::Eat(opt_obj) => self.action_eat(agent_idx, opt_obj),
            WorldAction::ApplyForceMatter(obj_idx) => self.queue_force_matter(agent_idx, obj_idx),
            WorldAction::ApplyForceAgent(target_idx) => {
                self.action_force_agent(agent_idx, target_idx)
            }
            WorldAction::Bind(obj_idx) => self.action_bind(agent_idx, obj_idx),
            WorldAction::Rest => {
                self.bodies[agent_idx].resting_this_tick = true;
                self.bodies[agent_idx].last_action_tag = 9;
            }
            WorldAction::EmitSignal(tokens, len) => {
                let len = len.min(4);
                let b = &mut self.bodies[agent_idx];
                b.stamina = (b.stamina - 0.015).max(0.0);
                if self.enable_signals && len > 0 {
                    b.last_signal = (tokens, len);
                    b.last_action_tag = 10;
                    b.last_visible_effects |= 1 << 23;
                    self.total_signals_emitted += 1;
                } else {
                    b.last_signal = ([0; 4], 0);
                    b.last_action_tag = 10;
                }
            }
            WorldAction::MarkSurface(obj_idx, tokens, len) => {
                self.action_mark_surface(agent_idx, obj_idx, tokens, len);
            }
            WorldAction::GiveCarried(target_idx) => {
                self.action_give_carried(agent_idx, target_idx);
            }
        }
    }

    /// Resolves queued matter forces, advances environment physics, updates bodies & feelings.
    pub fn finish_tick(&mut self) {
        self.resolve_pending_forces();
        self.step_environment();
        self.step_bodies();
        // Sound travels at the tick boundary, so turn order never decides who hears it.
        for b in &mut self.bodies {
            b.audible_signal = b.last_signal;
        }
        self.rebuild_body_grid();
        self.tick += 1;
    }

    fn action_move(&mut self, agent_idx: usize, dx: i8, dy: i8) {
        let dx = dx.clamp(-1, 1) as i32;
        let dy = dy.clamp(-1, 1) as i32;
        if dx == 0 && dy == 0 {
            return;
        }
        let (x, y, carrying, age_ticks, parent_ids, integrity) = {
            let b = &self.bodies[agent_idx];
            (b.x, b.y, b.carrying, b.age_ticks, b.parent_ids, b.integrity)
        };
        if age_ticks < INFANCY_TICKS && (parent_ids[0] != 0 || parent_ids[1] != 0) {
            let has_living_parent = self.bodies.iter().any(|ob| {
                ob.alive && (ob.id == parent_ids[0] || ob.id == parent_ids[1])
            });
            if has_living_parent {
                return;
            }
        }
        let nx = x as i32 + dx;
        let ny = y as i32 + dy;
        if !self.in_bounds(nx, ny) {
            return;
        }
        let nx = nx as usize;
        let ny = ny as usize;
        let cur_ti = self.tile_idx(x, y);
        let dst_ti = self.tile_idx(nx, ny);
        let elev_gain = (self.tiles[dst_ti].elevation - self.tiles[cur_ti].elevation).max(0.0);
        let wear_discount = 1.0 - self.tiles[dst_ti].wear * 0.42;
        let carried_mass = carrying.map(|i| self.objects[i].props.mass).unwrap_or(0.0);
        let injury_tax = 1.0 + (0.70 - integrity).max(0.0) * 1.2;
        let burden = (1.0 + carried_mass * 0.45 + elev_gain * 1.4) * injury_tax;

        let stam_cost = MOVE_STAMINA_COST * wear_discount * burden;
        if self.bodies[agent_idx].stamina < stam_cost * 0.5 {
            return;
        }

        self.bodies[agent_idx].x = nx;
        self.bodies[agent_idx].y = ny;
        self.bodies[agent_idx].stamina = (self.bodies[agent_idx].stamina - stam_cost).max(0.0);
        self.bodies[agent_idx].energy =
            (self.bodies[agent_idx].energy - MOVE_ENERGY_COST * wear_discount * burden).max(0.0);
        self.bodies[agent_idx].last_action_tag = 1;

        if let Some(cidx) = carrying {
            self.objects[cidx].x = nx;
            self.objects[cidx].y = ny;
        }
        self.tiles[dst_ti].wear = (self.tiles[dst_ti].wear + PATH_WEAR_STEP).min(1.0);
    }

    fn action_pickup(&mut self, agent_idx: usize, obj_idx: usize) {
        if obj_idx >= self.objects.len() || !self.objects[obj_idx].alive {
            return;
        }
        let (bx, by, strength, already_carrying) = {
            let b = &self.bodies[agent_idx];
            (b.x, b.y, b.strength, b.carrying)
        };
        if already_carrying.is_some() {
            return;
        }
        let obj = &self.objects[obj_idx];
        if obj.carried_by.is_some() || obj.kind == MatterKind::LivingPlant {
            return;
        }
        if obj.kind == MatterKind::Fauna && obj.fauna_energy > 0.2 {
            return;
        }
        if obj.x.abs_diff(bx) > 1 || obj.y.abs_diff(by) > 1 {
            return;
        }
        // Single-body physical lifting ceiling.
        if obj.props.mass > strength * LIFT_RATIO {
            return;
        }
        let was_placed = obj.is_placed;
        let ox = obj.x;
        let oy = obj.y;
        self.remove_object_from_tile(obj_idx);
        let obj_mut = &mut self.objects[obj_idx];
        obj_mut.carried_by = Some(agent_idx);
        obj_mut.is_placed = false;
        obj_mut.x = bx;
        obj_mut.y = by;
        self.bodies[agent_idx].carrying = Some(obj_idx);
        self.bodies[agent_idx].last_action_tag = 2;
        if was_placed {
            self.recompute_shelter_around(ox, oy);
        }
    }

    fn action_drop(&mut self, agent_idx: usize) {
        let Some(obj_idx) = self.bodies[agent_idx].carrying.take() else {
            return;
        };
        let (bx, by) = (self.bodies[agent_idx].x, self.bodies[agent_idx].y);
        let obj = &mut self.objects[obj_idx];
        obj.carried_by = None;
        obj.is_placed = false;
        obj.x = bx;
        obj.y = by;
        let ti = self.tile_idx(bx, by);
        self.tiles[ti].objects.push(obj_idx);
        self.bodies[agent_idx].last_action_tag = 3;
    }

    fn action_place_carried(&mut self, agent_idx: usize) {
        let Some(obj_idx) = self.bodies[agent_idx].carrying.take() else {
            return;
        };
        let (bx, by) = (self.bodies[agent_idx].x, self.bodies[agent_idx].y);
        let shelter_contrib = {
            let obj = &mut self.objects[obj_idx];
            obj.carried_by = None;
            obj.is_placed = true;
            obj.x = bx;
            obj.y = by;
            obj.props.shelter_factor()
        };
        let ti = self.tile_idx(bx, by);
        self.tiles[ti].objects.push(obj_idx);
        self.bodies[agent_idx].last_action_tag = 4;
        self.bodies[agent_idx].place_events += 1;
        if shelter_contrib > 0.15 {
            self.bodies[agent_idx].last_visible_effects |= 1 << 9;
            self.recompute_shelter_around(bx, by);
            self.total_shelter_placements += 1;
        }
    }

    fn action_eat(&mut self, agent_idx: usize, opt_obj: Option<usize>) {
        let (bx, by, carrying) = {
            let b = &self.bodies[agent_idx];
            (b.x, b.y, b.carrying)
        };
        let target_idx = match opt_obj.or(carrying) {
            Some(idx) if idx < self.objects.len() && self.objects[idx].alive => idx,
            _ => return,
        };
        let obj = &self.objects[target_idx];
        if obj.carried_by != Some(agent_idx) && (obj.x.abs_diff(bx) > 0 || obj.y.abs_diff(by) > 0) {
            return;
        }
        if obj.kind == MatterKind::LivingPlant || obj.kind == MatterKind::Fauna {
            return;
        }
        let usable = obj.props.usable_nutrition();
        if usable <= TOO_LITTLE_TO_FEED {
            return;
        }
        let bite = usable.min(0.45);
        let gain = bite * 0.85;
        let b = &mut self.bodies[agent_idx];
        b.energy = (b.energy + gain).min(1.0);
        b.total_energy_gained += gain;
        b.eat_count += 1;
        b.last_action_tag = 5;
        b.last_visible_effects |= 1 << 0;

        // Reduce remaining nutrition proportional to bite taken.
        let obj_mut = &mut self.objects[target_idx];
        obj_mut.props.nutrition = (obj_mut.props.nutrition - bite * 1.15).max(0.0);
        if obj_mut.props.nutrition < 0.04 && obj_mut.props.durability < 0.6 {
            self.destroy_object(target_idx);
        }
    }

    fn queue_force_matter(&mut self, agent_idx: usize, obj_idx: usize) {
        if obj_idx >= self.objects.len() || !self.objects[obj_idx].alive {
            return;
        }
        let (bx, by, strength, carrying, stamina, integrity) = {
            let b = &self.bodies[agent_idx];
            (b.x, b.y, b.strength, b.carrying, b.stamina, b.integrity)
        };
        if stamina < FORCE_STAMINA_COST * 0.5 {
            return;
        }
        let obj = &self.objects[obj_idx];
        if obj.carried_by.is_some() && obj.carried_by != Some(agent_idx) {
            return;
        }
        if obj.x.abs_diff(bx) > 1 || obj.y.abs_diff(by) > 1 {
            return;
        }

        let (striker_hardness, striker_sharpness, striker_dry_woody, striker_mass) =
            if let Some(cidx) = carrying {
                let p = self.objects[cidx].props;
                (p.hardness, p.sharpness, p.is_dry_fuel(), p.mass)
            } else {
                (0.28, 0.05, false, 0.25)
            };

        let eff_strength = strength * (0.55 + 0.45 * (integrity / 0.70).min(1.0));
        let force_mag =
            eff_strength * (0.75 + striker_mass * 0.35) * (1.0 + striker_sharpness * 0.65);

        let b = &mut self.bodies[agent_idx];
        b.stamina = (b.stamina - FORCE_STAMINA_COST).max(0.0);
        b.energy = (b.energy - FORCE_ENERGY_COST).max(0.0);
        b.force_count += 1;
        b.last_action_tag = 6;
        // Body plasticity: physical exertion slowly strengthens the body up to its biological ceiling.
        let adult_cap = b.adult_strength_ceiling();
        if b.strength < adult_cap {
            b.strength = (b.strength + STRENGTH_PLASTICITY_RATE * 0.4).min(adult_cap);
        }

        self.pending_forces.push(PendingForce {
            actor_idx: agent_idx,
            target_obj_idx: obj_idx,
            striker_obj_idx: carrying,
            force_mag,
            striker_hardness,
            striker_sharpness,
            striker_dry_woody,
            striker_mass,
        });
    }

    fn resolve_pending_forces(&mut self) {
        if self.pending_forces.is_empty() {
            return;
        }
        let mut forces = std::mem::take(&mut self.pending_forces);
        if self.enable_combined_force {
            forces.sort_unstable_by_key(|f| f.target_obj_idx);
        }

        let mut i = 0;
        while i < forces.len() {
            let target = forces[i].target_obj_idx;
            let start = i;
            let mut total_force = 0.0f32;
            let mut max_hardness = 0.0f32;
            let mut max_sharpness = 0.0f32;
            let mut any_dry_woody = false;
            let mut max_striker_mass = 0.0f32;
            if self.enable_combined_force {
                while i < forces.len() && forces[i].target_obj_idx == target {
                    let f = forces[i];
                    total_force += f.force_mag;
                    max_hardness = max_hardness.max(f.striker_hardness);
                    max_sharpness = max_sharpness.max(f.striker_sharpness);
                    any_dry_woody |= f.striker_dry_woody;
                    max_striker_mass = max_striker_mass.max(f.striker_mass);
                    i += 1;
                }
            } else {
                let f = forces[i];
                total_force = f.force_mag;
                max_hardness = f.striker_hardness;
                max_sharpness = f.striker_sharpness;
                any_dry_woody = f.striker_dry_woody;
                max_striker_mass = f.striker_mass;
                i += 1;
            }
            let contributors = i - start;
            if contributors > 1 {
                self.total_combined_force_hits += 1;
            }
            let primary_actor = forces[start].actor_idx;

            if target >= self.objects.len() || !self.objects[target].alive {
                continue;
            }

            let kind = self.objects[target].kind;
            let (tx, ty) = (self.objects[target].x, self.objects[target].y);
            let target_props = self.objects[target].props;

            match kind {
                MatterKind::LivingPlant => {
                    // Shaking/striking a mature plant harvests edible fruit, seeds, fiber, or wood.
                    // Simultaneous multi-person shaking conserves biomass fairly (up to 2 shakes/tick).
                    let shakes = contributors.min(2);
                    for _ in 0..shakes {
                        let growth = self.objects[target].growth;
                        if growth < PLANT_FULL_ENOUGH || total_force < 0.55 {
                            break;
                        }
                        let ti = self.tile_idx(tx, ty);
                        let edible_on_tile = self.tiles[ti]
                            .objects
                            .iter()
                            .filter(|&&oidx| {
                                let o = &self.objects[oidx];
                                o.alive
                                    && o.kind != MatterKind::LivingPlant
                                    && !o.is_placed
                                    && o.props.nutrition > 0.05
                            })
                            .count();
                        if edible_on_tile < MAX_SHED_PER_TILE + 3 {
                            self.objects[target].growth = (growth - 0.35).max(0.15);
                            let roll = self.rng.next_f32();
                            let drop_props_opt = if roll < 0.55 {
                                Some(MatterProps {
                                    mass: 0.16,
                                    hardness: 0.18,
                                    sharpness: 0.0,
                                    flexibility: 0.15,
                                    moisture: 0.55,
                                    nutrition: self.rng.next_range_f32(0.45, 0.72),
                                    decay: 0.0,
                                    temperature: self.tiles[ti].temp,
                                    viability: 0.75,
                                    durability: 0.40,
                                })
                            } else {
                                let organic_clutter = self.tiles[ti]
                                    .objects
                                    .iter()
                                    .filter(|&&oidx| {
                                        let o = &self.objects[oidx];
                                        o.alive
                                            && !o.is_placed
                                            && o.kind != MatterKind::LivingPlant
                                            && o.kind != MatterKind::Fauna
                                            && o.props.nutrition <= 0.02
                                            && o.props.hardness < 0.70
                                    })
                                    .count();
                                if organic_clutter >= 2 {
                                    None
                                } else if roll < 0.80 {
                                    Some(MatterProps {
                                        mass: 0.40,
                                        hardness: 0.46,
                                        sharpness: 0.10,
                                        flexibility: 0.22,
                                        moisture: if self.mild_climate_override { 0.48 } else { 0.20 },
                                        nutrition: 0.0,
                                        decay: 0.0,
                                        temperature: self.tiles[ti].temp,
                                        viability: 0.0,
                                        durability: 0.65,
                                    })
                                } else {
                                    Some(MatterProps {
                                        mass: 0.14,
                                        hardness: 0.12,
                                        sharpness: 0.0,
                                        flexibility: 0.84,
                                        moisture: 0.22,
                                        nutrition: 0.0,
                                        decay: 0.0,
                                        temperature: self.tiles[ti].temp,
                                        viability: 0.0,
                                        durability: 0.62,
                                    })
                                }
                            };
                            if let Some(drop_props) = drop_props_opt {
                                if self
                                    .spawn_object(tx, ty, drop_props, MatterKind::RawMatter)
                                    .is_some()
                                {
                                    self.bodies[primary_actor].harvest_events += 1;
                                    for f in &forces[start..i] {
                                        self.bodies[f.actor_idx].last_visible_effects |= 1 << 19;
                                    }
                                }
                            }
                        } else {
                            break;
                        }
                    }
                }
                MatterKind::Fauna => {
                    // Large fauna (mass >= 1.4) physically resist weak uncoordinated solo strikes
                    // and retaliate, creating a real physical advantage to combined force or sharp tools.
                    let is_large = target_props.mass >= 1.4;
                    let (prev_force, prev_actor, prev_ttl) = {
                        let o = &self.objects[target];
                        (o.recent_force, o.recent_force_actor, o.recent_force_ttl)
                    };
                    let flanked = self.enable_combined_force
                        && is_large
                        && prev_ttl > 0
                        && prev_actor != 0
                        && forces[start..i]
                            .iter()
                            .any(|f| self.bodies[f.actor_idx].id != prev_actor);
                    let effective_force = if flanked {
                        total_force + prev_force * 0.85
                    } else {
                        total_force
                    };
                    let threshold_met = !is_large
                        || effective_force >= target_props.mass * 0.95
                        || (max_sharpness >= 0.55 && effective_force >= target_props.mass * 0.70);
                    if !threshold_met {
                        self.objects[target].fauna_energy =
                            (self.objects[target].fauna_energy - 0.03).max(0.05);
                        if is_large {
                            let lead_id = self.bodies[primary_actor].id;
                            let o = &mut self.objects[target];
                            o.recent_force = total_force;
                            o.recent_force_actor = lead_id;
                            o.recent_force_ttl = 2;
                        }
                        for f in &forces[start..i] {
                            let b = &mut self.bodies[f.actor_idx];
                            if b.alive {
                                b.integrity = (b.integrity - 0.06).max(0.0);
                                b.harm_this_tick += 0.06;
                            }
                        }
                    } else {
                        if is_large && flanked && contributors == 1 {
                            self.total_combined_force_hits += 1;
                        }
                        let dmg = (effective_force * (0.35 + max_sharpness * 0.65))
                            / (0.55 + target_props.mass * 0.55);
                        self.objects[target].fauna_energy -= dmg;
                        if self.objects[target].fauna_energy <= 0.0 {
                            let nutrition = target_props.nutrition;
                            let mass = target_props.mass;
                            self.destroy_object(target);
                            let meat_count = if is_large { 3 } else { 1 };
                            let sinew_count = if is_large { 2 } else { 1 };
                            for _ in 0..meat_count {
                                let meat = MatterProps {
                                    mass: if is_large {
                                        0.35
                                    } else {
                                        (mass * 0.35).clamp(0.20, 0.75)
                                    },
                                    hardness: 0.14,
                                    sharpness: 0.0,
                                    flexibility: 0.35,
                                    moisture: if is_large { 0.78 } else { 0.65 },
                                    nutrition: if is_large {
                                        0.92
                                    } else {
                                        nutrition.max(0.75)
                                    },
                                    decay: 0.0,
                                    temperature: 0.58,
                                    viability: 0.0,
                                    durability: 0.40,
                                };
                                self.spawn_object(tx, ty, meat, MatterKind::RawMatter);
                            }
                            for _ in 0..sinew_count {
                                let sinew = MatterProps {
                                    mass: 0.14,
                                    hardness: 0.16,
                                    sharpness: 0.0,
                                    flexibility: 0.88,
                                    moisture: 0.25,
                                    nutrition: 0.0,
                                    decay: 0.0,
                                    temperature: 0.55,
                                    viability: 0.0,
                                    durability: 0.75,
                                };
                                self.spawn_object(tx, ty, sinew, MatterKind::RawMatter);
                            }
                            self.bodies[primary_actor].harvest_events += 1;
                            if is_large && (contributors >= 2 || flanked) {
                                self.total_large_fauna_coop_kills += 1;
                            }
                            for f in &forces[start..i] {
                                self.bodies[f.actor_idx].last_visible_effects |= 1 << 19;
                            }
                        }
                    }
                }
                MatterKind::RawMatter | MatterKind::Composite => {
                    // 1. Friction heat -> ignition when dry woody matter is struck repeatedly.
                    if target_props.is_dry_fuel() && (any_dry_woody || total_force >= 0.9) {
                        let was_burning = self.objects[target].props.is_burning();
                        let heat_gain = 0.22 * total_force * (1.0 - target_props.moisture);
                        let new_temp = (target_props.temperature + heat_gain).min(0.98);
                        self.objects[target].props.temperature = new_temp;
                        self.objects[target].props.moisture =
                            (target_props.moisture - 0.08 * total_force).max(0.0);
                        if !was_burning && new_temp >= IGNITION_TEMP {
                            self.burning_objects.push(target);
                            self.bodies[primary_actor].fire_starts += 1;
                            self.total_fire_starts += 1;
                            for f in &forces[start..i] {
                                self.bodies[f.actor_idx].last_visible_effects |= 1 << 10;
                            }
                        }
                    }

                    // 2. Knapping/shaping: hard striker on hard brittle stone increases sharpness.
                    if target_props.hardness >= 0.65 && max_hardness >= 0.55 {
                        let before = self.objects[target].props.sharpness;
                        let after = (before + 0.14 * total_force * max_hardness).min(0.98);
                        self.objects[target].props.sharpness = after;
                        if after - before > 0.04 {
                            self.bodies[primary_actor].shape_events += 1;
                            self.total_shape_events += 1;
                            for f in &forces[start..i] {
                                self.bodies[f.actor_idx].last_visible_effects |= 1 << 11;
                            }
                        }
                    }

                    // 3. Crushing hard nutritious matter lowers hardness (unlocks digestibility).
                    if target_props.nutrition >= 0.25 && target_props.hardness >= 0.30 {
                        let soft_delta = 0.18 * total_force * (0.5 + max_hardness);
                        self.objects[target].props.hardness =
                            (target_props.hardness - soft_delta).max(0.05);
                        self.bodies[primary_actor].shape_events += 1;
                        self.total_shape_events += 1;
                        for f in &forces[start..i] {
                            self.bodies[f.actor_idx].last_visible_effects |= 1 << 20;
                        }
                    }

                    // 4. Heavy displacement: combined force exceeding mass shifts heavy objects slightly.
                    if target_props.mass > 1.2 && total_force > target_props.mass * 0.9 {
                        let dir_x = (self.bodies[primary_actor].x as i32 - tx as i32).signum();
                        let dir_y = (self.bodies[primary_actor].y as i32 - ty as i32).signum();
                        let nx = (tx as i32 + dir_x).clamp(0, self.width as i32 - 1) as usize;
                        let ny = (ty as i32 + dir_y).clamp(0, self.height as i32 - 1) as usize;
                        if (nx != tx || ny != ty) && self.objects[target].carried_by.is_none() {
                            self.remove_object_from_tile(target);
                            self.objects[target].x = nx;
                            self.objects[target].y = ny;
                            let nti = self.tile_idx(nx, ny);
                            self.tiles[nti].objects.push(target);
                            if contributors >= 2 {
                                self.total_heavy_boulder_coop_moves += 1;
                            }
                        }
                    }

                    // Small durability wear from heavy impact (scaled gently).
                    let wear = (0.015 * max_striker_mass).min(0.05);
                    self.objects[target].props.durability =
                        (self.objects[target].props.durability - wear).max(0.05);
                }
            }
        }
    }

    /// Identical physical force directed at another body (no special combat rules).
    fn action_force_agent(&mut self, actor_idx: usize, target_idx: usize) {
        if actor_idx == target_idx
            || target_idx >= self.bodies.len()
            || !self.bodies[target_idx].alive
        {
            return;
        }
        let (ax, ay, strength, carrying, stamina) = {
            let b = &self.bodies[actor_idx];
            (b.x, b.y, b.strength, b.carrying, b.stamina)
        };
        if stamina < FORCE_STAMINA_COST * 0.5 {
            return;
        }
        let (tx, ty) = (self.bodies[target_idx].x, self.bodies[target_idx].y);
        if ax.abs_diff(tx) > 1 || ay.abs_diff(ty) > 1 {
            return;
        }
        let (striker_mass, striker_sharp) = if let Some(cidx) = carrying {
            (
                self.objects[cidx].props.mass,
                self.objects[cidx].props.sharpness,
            )
        } else {
            (0.25, 0.05)
        };
        let dmg = (strength * (0.05 + striker_mass * 0.05) * (1.0 + striker_sharp * 0.8))
            .clamp(0.03, 0.24);
        let is_non_infant = self.bodies[target_idx].age_ticks >= CHILDHOOD_TICKS / 2;

        let a = &mut self.bodies[actor_idx];
        let actor_id = a.id;
        a.stamina = (a.stamina - FORCE_STAMINA_COST * 1.3).max(0.0);
        a.energy = (a.energy - FORCE_ENERGY_COST).max(0.0);
        if is_non_infant {
            a.integrity = (a.integrity - 0.025).max(0.0);
            a.harm_this_tick += 0.025;
        }
        a.force_count += 1;
        a.last_action_tag = 7;

        let w = self.width;
        let t = &mut self.bodies[target_idx];
        t.integrity = (t.integrity - dmg).max(0.0);
        t.harm_this_tick += dmg;
        t.last_harmed_by = actor_id;
        if dmg > 0.14 {
            if let Some(dropped) = t.carrying.take() {
                let ti = t.y * w + t.x;
                let obj = &mut self.objects[dropped];
                obj.carried_by = None;
                obj.x = t.x;
                obj.y = t.y;
                self.tiles[ti].objects.push(dropped);
            }
        }
    }

    fn action_bind(&mut self, agent_idx: usize, obj_idx: usize) {
        let Some(carried_idx) = self.bodies[agent_idx].carrying else {
            return;
        };
        if carried_idx == obj_idx || obj_idx >= self.objects.len() || !self.objects[obj_idx].alive {
            return;
        }
        let (bx, by) = (self.bodies[agent_idx].x, self.bodies[agent_idx].y);
        let target = &self.objects[obj_idx];
        if target.carried_by.is_some()
            || target.kind == MatterKind::LivingPlant
            || target.kind == MatterKind::Fauna
            || target.x.abs_diff(bx) > 1
            || target.y.abs_diff(by) > 1
        {
            return;
        }
        let pa = self.objects[carried_idx].props;
        let pb = target.props;
        if pa.flexibility < BIND_MIN_FLEX && pb.flexibility < BIND_MIN_FLEX {
            return;
        }
        let parts_a = self.objects[carried_idx].part_count;
        let parts_b = target.part_count;
        let combined_parts = parts_a.saturating_add(parts_b).min(12);

        // Emergent composite properties from physical parts.
        let mut combined = MatterProps {
            mass: (pa.mass + pb.mass).min(4.5),
            hardness: pa.hardness.max(pb.hardness),
            // Binding a sharp tip to mass amplifies lever edge usefulness.
            sharpness: (pa.sharpness.max(pb.sharpness) * 1.15).min(1.0),
            flexibility: (pa.flexibility.min(pb.flexibility) + 0.15).min(1.0),
            moisture: (pa.moisture + pb.moisture) * 0.5,
            nutrition: (pa.nutrition + pb.nutrition).min(1.0),
            decay: (pa.decay + pb.decay) * 0.5,
            temperature: pa.temperature.max(pb.temperature),
            viability: pa.viability.max(pb.viability),
            durability: (pa.durability.max(pb.durability) * 1.10).min(1.0),
        };
        combined.clamp_all();

        let summary = [
            (pa.hardness + pb.hardness) * 0.5,
            pa.sharpness.max(pb.sharpness),
            (pa.flexibility + pb.flexibility) * 0.5,
            (pa.durability + pb.durability) * 0.5,
        ];

        self.destroy_object(obj_idx);
        let c = &mut self.objects[carried_idx];
        c.props = combined;
        c.kind = MatterKind::Composite;
        c.part_count = combined_parts;
        c.part_summary = summary;
        self.bodies[agent_idx].last_action_tag = 8;
        self.bodies[agent_idx].last_visible_effects |= 1 << 12;
        self.bodies[agent_idx].bind_events += 1;
        self.total_bind_events += 1;
    }

    fn action_mark_surface(&mut self, agent_idx: usize, obj_idx: usize, tokens: [u8; 4], len: u8) {
        if !self.enable_marks || len == 0 {
            return;
        }
        if obj_idx >= self.objects.len() || !self.objects[obj_idx].alive {
            return;
        }
        if self.bodies[agent_idx].stamina < 0.025 {
            return;
        }
        let (bx, by) = (self.bodies[agent_idx].x, self.bodies[agent_idx].y);
        let obj = &mut self.objects[obj_idx];
        if obj.kind == MatterKind::Fauna || obj.kind == MatterKind::LivingPlant {
            return;
        }
        if obj.x.abs_diff(bx) > 1 || obj.y.abs_diff(by) > 1 {
            return;
        }
        obj.marks.tokens = tokens;
        obj.marks.len = len.min(4);
        obj.marks.clarity = 1.0;
        let b = &mut self.bodies[agent_idx];
        b.stamina = (b.stamina - 0.025).max(0.0);
        b.last_action_tag = 11;
        b.last_visible_effects |= 1 << 24;
        self.total_marks_made += 1;
    }

    /// Hand-to-hand physical transfer of a carried object to an adjacent free-handed body.
    fn action_give_carried(&mut self, actor_idx: usize, target_idx: usize) {
        if !self.enable_give
            || actor_idx == target_idx
            || target_idx >= self.bodies.len()
            || !self.bodies[target_idx].alive
        {
            return;
        }
        let Some(obj_idx) = self.bodies[actor_idx].carrying else {
            return;
        };
        if obj_idx >= self.objects.len() || !self.objects[obj_idx].alive {
            return;
        }
        if self.bodies[actor_idx].stamina < 0.015 || self.bodies[target_idx].carrying.is_some() {
            return;
        }
        let (ax, ay, actor_id) = (
            self.bodies[actor_idx].x,
            self.bodies[actor_idx].y,
            self.bodies[actor_idx].id,
        );
        let (tx, ty, target_str, target_comfort, target_energy) = (
            self.bodies[target_idx].x,
            self.bodies[target_idx].y,
            self.bodies[target_idx].strength,
            self.bodies[target_idx].feelings.comfort,
            self.bodies[target_idx].energy,
        );
        if ax.abs_diff(tx) > 1 || ay.abs_diff(ty) > 1 {
            return;
        }
        if self.objects[obj_idx].props.mass > target_str * LIFT_RATIO {
            return;
        }
        let usable_nutr = self.objects[obj_idx].props.usable_nutrition();
        let a = &mut self.bodies[actor_idx];
        a.carrying = None;
        a.stamina = (a.stamina - 0.015).max(0.0);
        a.last_action_tag = 12;
        a.last_visible_effects |= 1 << 28;
        a.give_events += 1;

        let t = &mut self.bodies[target_idx];
        t.carrying = Some(obj_idx);
        t.last_received_from = actor_id;
        t.last_received_nutr = usable_nutr;

        let obj = &mut self.objects[obj_idx];
        obj.carried_by = Some(target_idx);
        obj.x = tx;
        obj.y = ty;

        self.total_gives += 1;
        if usable_nutr >= 0.06 {
            self.total_food_gives += 1;
        }
        if target_comfort < 0.55 || target_energy < 0.45 {
            self.total_give_to_distressed += 1;
        }
    }

    fn step_environment(&mut self) {
        // 1. Clear transient fire heat, decay path wear.
        for tile in &mut self.tiles {
            tile.fire_heat = 0.0;
            if tile.wear > 0.0 {
                tile.wear = (tile.wear - PATH_WEAR_DECAY).max(0.0);
            }
        }

        // 2. Burning objects radiate heat, dry nearby matter, cook food, consume fuel.
        let mut still_burning = Vec::with_capacity(self.burning_objects.len());
        let mut burned_out = Vec::new();
        let burning_list = std::mem::take(&mut self.burning_objects);
        for bidx in burning_list {
            if bidx >= self.objects.len() || !self.objects[bidx].alive {
                continue;
            }
            let (bx, by, is_burn) = {
                let o = &self.objects[bidx];
                (o.x, o.y, o.props.is_burning())
            };
            if !is_burn {
                continue;
            }
            let min_x = bx.saturating_sub(2);
            let max_x = (bx + 2).min(self.width - 1);
            let min_y = by.saturating_sub(2);
            let max_y = (by + 2).min(self.height - 1);
            for ty in min_y..=max_y {
                for tx in min_x..=max_x {
                    let d = bx.abs_diff(tx) + by.abs_diff(ty);
                    let heat = match d {
                        0 => 0.62,
                        1 => 0.42,
                        2 => 0.24,
                        _ => 0.10,
                    };
                    let ti = self.tile_idx(tx, ty);
                    self.tiles[ti].fire_heat = (self.tiles[ti].fire_heat + heat).min(0.85);
                    if d <= 1 {
                        // Heat dries moisture, softens hard food (cooking), and slows rot.
                        for i in 0..self.tiles[ti].objects.len() {
                            let oidx = self.tiles[ti].objects[i];
                            if oidx == bidx || !self.objects[oidx].alive {
                                continue;
                            }
                            let op = &mut self.objects[oidx].props;
                            op.moisture = (op.moisture - 0.035).max(0.0);
                            op.temperature = (op.temperature + 0.08).min(0.80);
                            if op.temperature >= COOK_TEMP && op.nutrition > 0.15 {
                                op.hardness = (op.hardness - 0.04).max(0.05);
                                op.decay = (op.decay - 0.01).max(0.0);
                            }
                        }
                    }
                }
            }
            let obj = &mut self.objects[bidx];
            obj.props.durability = (obj.props.durability - FIRE_FUEL_BURN_RATE).max(0.0);
            obj.props.moisture = (obj.props.moisture - 0.05).max(0.0);
            if obj.props.durability <= 0.02 || obj.props.moisture > 0.55 {
                obj.props.temperature = 0.50;
                burned_out.push(bidx);
            } else {
                still_burning.push(bidx);
            }
        }
        self.burning_objects = still_burning;
        for bidx in burned_out {
            if self.objects[bidx].props.durability <= 0.02 {
                self.destroy_object(bidx);
            }
        }

        // 3. Recompute tile temperatures with season, day, shelter, and fire heat.
        self.recompute_all_temperatures();

        // 4. Slow matter physics (rot, cooling, seed germination, plant growth/shedding, marks).
        // Update subset staggered across ticks for high throughput while keeping smooth continuous physics.
        let stride = 4usize;
        let phase = (self.tick as usize) % stride;
        let mut to_germinate: Vec<(usize, usize, usize)> = Vec::new();
        let mut to_shed: Vec<(usize, usize)> = Vec::new();
        let mut to_destroy: Vec<(usize, bool, usize, usize)> = Vec::new();

        let world_w = self.width;
        for idx in (phase..self.objects.len()).step_by(stride) {
            let obj = &mut self.objects[idx];
            if !obj.alive {
                continue;
            }
            let ti = obj.y * world_w + obj.x;
            let tile_temp = self.tiles[ti].temp;
            let soil_m = self.tiles[ti].soil_moisture;
            let soil_f = self.tiles[ti].soil_fertility;

            // Surface marks weather slowly based on hardness * durability.
            if !obj.marks.is_empty() {
                let res = (obj.props.hardness * obj.props.durability).max(0.15);
                obj.marks.clarity =
                    (obj.marks.clarity - (MARK_WEATHER_RATE * stride as f32) / res).max(0.0);
            }

            // Ambient cooling/warming for non-burning objects.
            if !obj.props.is_burning() {
                obj.props.temperature +=
                    (tile_temp - obj.props.temperature) * (OBJECT_COOL_RATE * stride as f32).min(0.9);
            }

            match obj.kind {
                MatterKind::LivingPlant => {
                    // Natural multi-year plant senescence (prevents immortal trees from clogging world).
                    let stress = if tile_temp < 0.25 || soil_m < 0.25 {
                        1.5
                    } else {
                        1.0
                    };
                    obj.props.decay = (obj.props.decay
                        + DECAY_BASE_RATE * 0.16 * stride as f32 * stress)
                        .min(1.0);
                    if obj.props.decay >= 0.98 {
                        self.tiles[ti].soil_fertility =
                            (self.tiles[ti].soil_fertility + 0.08).min(1.0);
                        to_destroy.push((idx, true, obj.x, obj.y));
                        continue;
                    }

                    let warmth_ok = ((tile_temp - 0.25) / 0.35).clamp(0.0, 1.2);
                    let growth_step =
                        PLANT_GROWTH_RATE * stride as f32 * soil_m * soil_f * warmth_ok;
                    obj.growth = (obj.growth + growth_step).min(1.0);
                    if obj.growth >= 0.99
                        && tile_temp >= 0.36
                        && self.rng.next_f32() < 0.015
                    {
                        obj.growth = 0.72;
                        to_shed.push((obj.x, obj.y));
                    }
                }
                MatterKind::RawMatter | MatterKind::Composite => {
                    // Decay is fast when moist and warm, dramatically slower when dry or cold.
                    let moist_factor = 0.12 + obj.props.moisture * 1.4;
                    let temp_factor = (tile_temp * 1.6).clamp(0.10, 1.4);
                    if obj.props.nutrition > 0.02 {
                        let d_rate = DECAY_BASE_RATE * stride as f32 * moist_factor * temp_factor;
                        obj.props.decay = (obj.props.decay + d_rate).min(1.0);
                        if obj.props.decay >= 0.98 && obj.props.durability < 0.55 {
                            self.tiles[ti].soil_fertility =
                                (self.tiles[ti].soil_fertility + 0.04).min(1.0);
                            to_destroy.push((idx, false, obj.x, obj.y));
                            continue;
                        }
                    } else if obj.carried_by.is_none() && obj.props.hardness < 0.70 {
                        // Humid warm era dampens loose woody fuel left outdoors.
                        if self.mild_climate_override && obj.props.hardness >= 0.20 && obj.props.hardness <= 0.68 {
                            obj.props.moisture = (obj.props.moisture + 0.025).min(0.52);
                        }
                        // Dead organic wood/fiber decomposes back into soil;
                        // placed structures & bound composites last ~4.5x longer so ruins endure
                        // without choking MAX_WORLD_OBJECTS over multi-decade runs.
                        let mult = if obj.is_placed || obj.part_count > 1 {
                            0.35
                        } else {
                            1.6
                        };
                        let d_rate =
                            DECAY_BASE_RATE * mult * stride as f32 * moist_factor * temp_factor;
                        obj.props.decay = (obj.props.decay + d_rate).min(1.0);
                        if obj.props.decay >= 0.98 {
                            self.tiles[ti].soil_fertility =
                                (self.tiles[ti].soil_fertility + 0.03).min(1.0);
                            to_destroy.push((idx, false, obj.x, obj.y));
                            continue;
                        }
                    }

                    // Viable seeds resting uncarried on moist mild soil can germinate.
                    if obj.carried_by.is_none()
                        && obj.props.viability >= 0.50
                        && soil_m >= 0.35
                        && tile_temp >= 0.35
                        && (self.tiles[ti].plant_count as usize) < MAX_PLANTS_PER_TILE
                        && self.rng.next_f32() < GERMINATION_CHANCE_PER_TICK * stride as f32
                    {
                        to_germinate.push((idx, obj.x, obj.y));
                    }
                }
                MatterKind::Fauna => {}
            }
        }

        for (idx, was_plant, px, py) in to_destroy {
            self.destroy_object(idx);
            if was_plant {
                let ti = self.tile_idx(px, py);
                let organic_clutter = self.tiles[ti]
                    .objects
                    .iter()
                    .filter(|&&oidx| {
                        let o = &self.objects[oidx];
                        o.alive
                            && !o.is_placed
                            && o.kind != MatterKind::LivingPlant
                            && o.kind != MatterKind::Fauna
                            && o.props.nutrition <= 0.02
                            && o.props.hardness < 0.70
                    })
                    .count();
                if organic_clutter < 2 {
                    let fallen_wood = MatterProps {
                        mass: 0.45,
                        hardness: 0.46,
                        sharpness: 0.06,
                        flexibility: 0.22,
                        moisture: if self.mild_climate_override { 0.48 } else { 0.20 },
                        nutrition: 0.0,
                        decay: 0.0,
                        temperature: self.tiles[ti].temp,
                        viability: 0.0,
                        durability: 0.62,
                    };
                    self.spawn_object(px, py, fallen_wood, MatterKind::RawMatter);
                }
            }
        }
        for (seed_idx, x, y) in to_germinate {
            let ti = self.tile_idx(x, y);
            if (self.tiles[ti].plant_count as usize) >= MAX_PLANTS_PER_TILE {
                continue;
            }
            // Canopy shading competition: seeds only sprout where 3x3 neighborhood has <= 2 plants.
            let min_x = x.saturating_sub(1);
            let max_x = (x + 1).min(self.width - 1);
            let min_y = y.saturating_sub(1);
            let max_y = (y + 1).min(self.height - 1);
            let mut neighbor_plants = 0usize;
            for ny in min_y..=max_y {
                for nx in min_x..=max_x {
                    neighbor_plants += self.tiles[self.tile_idx(nx, ny)].plant_count as usize;
                }
            }
            if neighbor_plants > 2 {
                continue;
            }
            self.destroy_object(seed_idx);
            let plant_props = MatterProps {
                mass: 1.8,
                hardness: 0.42,
                sharpness: 0.05,
                flexibility: 0.40,
                moisture: 0.55,
                nutrition: 0.30,
                decay: 0.0,
                temperature: self.tiles[ti].temp,
                viability: 0.72,
                durability: 0.75,
            };
            if let Some(pidx) = self.spawn_object(x, y, plant_props, MatterKind::LivingPlant) {
                self.objects[pidx].growth = 0.15;
                self.total_germinations += 1;
            }
        }
        for (x, y) in to_shed {
            let ti = self.tile_idx(x, y);
            let edible_on_tile = self.tiles[ti]
                .objects
                .iter()
                .filter(|&&oidx| {
                    let o = &self.objects[oidx];
                    o.alive
                        && o.kind != MatterKind::LivingPlant
                        && !o.is_placed
                        && o.props.nutrition > 0.05
                })
                .count();
            if edible_on_tile >= 2 {
                continue;
            }
            let roll = self.rng.next_f32();
            if roll >= 0.70 {
                let organic_clutter = self.tiles[ti]
                    .objects
                    .iter()
                    .filter(|&&oidx| {
                        let o = &self.objects[oidx];
                        o.alive
                            && !o.is_placed
                            && o.kind != MatterKind::LivingPlant
                            && o.kind != MatterKind::Fauna
                            && o.props.nutrition <= 0.02
                            && o.props.hardness < 0.70
                    })
                    .count();
                if organic_clutter >= 2 {
                    continue;
                }
            }
            let props = if roll < 0.70 {
                MatterProps {
                    mass: 0.16,
                    hardness: 0.16,
                    sharpness: 0.0,
                    flexibility: 0.14,
                    moisture: 0.56,
                    nutrition: self.rng.next_range_f32(0.45, 0.74),
                    decay: 0.0,
                    temperature: self.tiles[ti].temp,
                    viability: 0.78,
                    durability: 0.38,
                }
            } else {
                MatterProps {
                    mass: 0.38,
                    hardness: 0.46,
                    sharpness: 0.08,
                    flexibility: 0.25,
                    moisture: if self.mild_climate_override { 0.48 } else { 0.18 },
                    nutrition: 0.0,
                    decay: 0.0,
                    temperature: self.tiles[ti].temp,
                    viability: 0.0,
                    durability: 0.60,
                }
            };
            self.spawn_object(x, y, props, MatterKind::RawMatter);
        }

        // 5. Decay fauna stagger window every tick; simple fauna wandering every 8 ticks.
        for &fidx in &self.fauna_objects {
            if fidx < self.objects.len() && self.objects[fidx].alive {
                let o = &mut self.objects[fidx];
                if o.recent_force_ttl > 0 {
                    o.recent_force_ttl -= 1;
                    if o.recent_force_ttl == 0 {
                        o.recent_force = 0.0;
                        o.recent_force_actor = 0;
                    }
                }
            }
        }
        if self.tick % 8 == 0 {
            let mut alive_fauna = Vec::with_capacity(self.fauna_objects.len());
            let fauna_list = std::mem::take(&mut self.fauna_objects);
            for fidx in fauna_list {
                if fidx >= self.objects.len()
                    || !self.objects[fidx].alive
                    || self.objects[fidx].kind != MatterKind::Fauna
                {
                    continue;
                }
                alive_fauna.push(fidx);
                if self.objects[fidx].recent_force_ttl == 0 && self.rng.next_f32() < 0.55 {
                    let dx = (self.rng.next_range_usize(3) as i32) - 1;
                    let dy = (self.rng.next_range_usize(3) as i32) - 1;
                    let (fx, fy) = (self.objects[fidx].x, self.objects[fidx].y);
                    let nx = (fx as i32 + dx).clamp(0, self.width as i32 - 1) as usize;
                    let ny = (fy as i32 + dy).clamp(0, self.height as i32 - 1) as usize;
                    if nx != fx || ny != fy {
                        self.remove_object_from_tile(fidx);
                        self.objects[fidx].x = nx;
                        self.objects[fidx].y = ny;
                        let nti = self.tile_idx(nx, ny);
                        self.tiles[nti].objects.push(fidx);
                    }
                }
            }
            self.fauna_objects = alive_fauna;
        }

        // 6. Natural fauna reproduction so large/small fauna ecosystems persist without depletion.
        let fauna_cap = (self.width * self.height) / 55;
        if self.tick > 0
            && self.tick % (DAY_TICKS as u64 * 2) == 0
            && self.fauna_objects.len() < fauna_cap
        {
            let snapshot: Vec<(usize, usize, bool)> = self
                .fauna_objects
                .iter()
                .filter_map(|&fidx| {
                    let o = self.objects.get(fidx)?;
                    if o.alive && o.kind == MatterKind::Fauna {
                        Some((o.x, o.y, o.props.mass >= 1.4))
                    } else {
                        None
                    }
                })
                .collect();
            for (fx, fy, is_large) in snapshot {
                if self.fauna_objects.len() >= fauna_cap {
                    break;
                }
                let ti = self.tile_idx(fx, fy);
                if self.tiles[ti].soil_fertility < 0.45 {
                    continue;
                }
                let min_x = fx.saturating_sub(1);
                let max_x = (fx + 1).min(self.width - 1);
                let min_y = fy.saturating_sub(1);
                let max_y = (fy + 1).min(self.height - 1);
                let mut has_plant = false;
                for ny in min_y..=max_y {
                    for nx in min_x..=max_x {
                        if self.tiles[self.tile_idx(nx, ny)].plant_count > 0 {
                            has_plant = true;
                            break;
                        }
                    }
                    if has_plant {
                        break;
                    }
                }
                if !has_plant || self.rng.next_f32() >= 0.08 {
                    continue;
                }
                let props = MatterProps {
                    mass: if is_large {
                        self.rng.next_range_f32(1.55, 2.40)
                    } else {
                        self.rng.next_range_f32(0.35, 0.70)
                    },
                    hardness: if is_large { 0.35 } else { 0.18 },
                    sharpness: 0.15,
                    flexibility: 0.55,
                    moisture: 0.60,
                    nutrition: if is_large { 0.95 } else { 0.65 },
                    decay: 0.0,
                    temperature: 0.62,
                    viability: 0.0,
                    durability: if is_large { 0.85 } else { 0.45 },
                };
                self.spawn_object(fx, fy, props, MatterKind::Fauna);
            }
        }
    }

    fn step_bodies(&mut self) {
        self.rebuild_body_grid();
        let n_bodies = self.bodies.len();
        let positions: Vec<(u64, usize, usize, bool, bool, f32, f32, f32)> = self
            .bodies
            .iter()
            .map(|b| {
                let est_comfort = (b.energy * 0.35
                    + b.warmth * 0.30
                    + b.integrity * 0.25
                    + b.stamina * 0.10)
                    .clamp(0.0, 1.0);
                let relief = if (b.age_ticks < CHILDHOOD_TICKS || b.prev_comfort < 0.55)
                    && est_comfort > b.prev_comfort + 0.01
                {
                    ((est_comfort - b.prev_comfort) * 3.0).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                (
                    b.id,
                    b.x,
                    b.y,
                    b.alive,
                    b.age_ticks < CHILDHOOD_TICKS && b.feelings.comfort < 0.55,
                    b.energy,
                    b.warmth,
                    relief,
                )
            })
            .collect();

        let mut living_count = positions.iter().filter(|p| p.3).count();
        let mut nurse_transfers: Vec<(usize, usize, f32)> = Vec::new();
        let mut newly_dead: Vec<(usize, usize, usize)> = Vec::new();

        for i in 0..n_bodies {
            if !self.bodies[i].alive {
                continue;
            }
            let bx = self.bodies[i].x;
            let by = self.bodies[i].y;
            let ti = self.tile_idx(bx, by);
            let tile_temp = self.tiles[ti].temp;
            let shelter = self.tiles[ti].shelter;

            let (carried_warmth, carried_shelter) = self.bodies[i]
                .carrying
                .map(|c| {
                    let p = self.objects[c].props;
                    let w = (p.temperature - 0.55).max(0.0) * 0.65;
                    (w, p.shelter_factor() * 0.15)
                })
                .unwrap_or((0.0, 0.0));

            // Nearby body scan via coarse 4x4 spatial grid before mutably borrowing `bodies[i]`.
            let mut nearby_bodies = 0usize;
            let mut adj_warm_bodies = 0usize;
            let mut nearby_young_distressed = false;
            let mut nearby_distressed_relief = 0.0f32;
            self.for_each_body_near(bx, by, 3, |j| {
                if j == i {
                    return;
                }
                nearby_bodies += 1;
                let dist = positions[j].1.abs_diff(bx).max(positions[j].2.abs_diff(by));
                if dist <= 1 && positions[j].6 > 0.35 {
                    adj_warm_bodies += 1;
                }
                if dist <= 2 {
                    nearby_distressed_relief =
                        (nearby_distressed_relief + positions[j].7).min(1.0);
                }
                if positions[j].4 {
                    nearby_young_distressed = true;
                }
            });

            let b = &mut self.bodies[i];
            b.age_ticks += 1;
            if b.repro_cooldown > 0 {
                b.repro_cooldown -= 1;
            }

            // Childhood strength growth & malnutrition plasticity.
            if b.age_ticks < CHILDHOOD_TICKS {
                if b.energy < 0.35 {
                    b.childhood_malnutrition = (b.childhood_malnutrition + 0.004).min(1.0);
                }
                let stunting = 1.0 - b.childhood_malnutrition * 0.25;
                let frac = b.age_ticks as f32 / CHILDHOOD_TICKS as f32;
                let target_s = BASE_HUMAN_STRENGTH * b.dna.base_frame * stunting * (0.35 + 0.65 * frac);
                b.strength = b.strength.max(target_s);
            } else {
                // Old-age senescence gently caps strength above 80% of lifespan.
                let cap = b.adult_strength_ceiling();
                if b.strength > cap {
                    b.strength = (b.strength - 0.002).max(cap);
                }
            }

            // Mammalian infancy nursing & carrying check against living biological parents.
            if b.age_ticks < INFANCY_TICKS {
                let p0 = b.parent_ids[0];
                let p1 = b.parent_ids[1];
                if p0 != 0 || p1 != 0 {
                    let mut chosen: Option<(usize, usize, usize, f32, f32)> = None;
                    for (j, &(oid, ox, oy, oalive, _, oenergy, owarmth, _)) in
                        positions.iter().enumerate()
                    {
                        if j == i || !oalive {
                            continue;
                        }
                        if oid == p0 {
                            chosen = Some((j, ox, oy, oenergy, owarmth));
                            break;
                        } else if oid == p1 && chosen.is_none() {
                            chosen = Some((j, ox, oy, oenergy, owarmth));
                        }
                    }
                    if let Some((pj, px, py, penergy, pwarmth)) = chosen {
                        // Helpless infant stays physically carried with living parent.
                        b.x = px;
                        b.y = py;
                        if b.energy < 0.85 && penergy > 0.42 {
                            nurse_transfers.push((i, pj, pwarmth));
                        }
                    }
                }
            }

            // Thermal equilibrium with ambient tile, shelter, cold tolerance, acclimation, carried heat, and huddling.
            let cold_buffer = 0.18 * b.dna.cold_tolerance + b.cold_acclimation * 0.25 + carried_shelter;
            let huddle_warmth = if tile_temp < 0.50 {
                (adj_warm_bodies.min(3) as f32) * 0.045
            } else {
                0.0
            };
            let target_warmth =
                (tile_temp + cold_buffer + carried_warmth + shelter * 0.14 + huddle_warmth)
                    .clamp(0.0, 1.0);
            let rest_buf = if b.resting_this_tick { 0.65 } else { 1.0 };
            let delta_w = (target_warmth - b.warmth) * WARMTH_CONVERGENCE_RATE * rest_buf;
            b.warmth = (b.warmth + delta_w).clamp(0.0, 1.0);

            // Lifetime cold acclimation plasticity.
            if tile_temp < 0.35 && b.warmth > 0.20 {
                b.cold_acclimation = (b.cold_acclimation + COLD_ACCLIMATION_RATE).min(0.45);
            }

            // Metabolic burn (increases when shivering cold, decreases while resting).
            let cold_burn = 1.0 + (0.45 - b.warmth).max(0.0) * 1.4;
            let rest_mult = if b.resting_this_tick {
                ENERGY_BURN_REST_MULT
            } else {
                1.0
            };
            b.energy = (b.energy - ENERGY_BURN_BASE * b.dna.metabolism_rate * cold_burn * rest_mult)
                .max(0.0);

            // Stamina recovery.
            let rec = if b.resting_this_tick {
                REST_STAMINA_RECOVERY
            } else {
                PASSIVE_STAMINA_RECOVERY
            };
            b.stamina = (b.stamina + rec).min(1.0);

            // Hypothermia damage.
            if b.warmth < COLD_DAMAGE_THRESHOLD {
                let sev = (COLD_DAMAGE_THRESHOLD - b.warmth) / COLD_DAMAGE_THRESHOLD;
                let dmg = COLD_DAMAGE_MAX_RATE * sev;
                b.integrity = (b.integrity - dmg).max(0.0);
                b.harm_this_tick += dmg;
                b.total_cold_damage += dmg;
            } else if b.resting_this_tick && b.energy > 0.45 && b.warmth > 0.45 {
                b.integrity = (b.integrity + HEAL_RATE * (1.0 + shelter * 0.5)).min(1.0);
            }

            // Death checks.
            if b.energy <= 0.0 {
                b.alive = false;
                b.death_cause = DeathCause::Starvation;
            } else if b.warmth <= 0.0 {
                b.alive = false;
                b.death_cause = DeathCause::Hypothermia;
            } else if b.integrity <= 0.0 {
                b.alive = false;
                b.death_cause = DeathCause::Injury;
            } else if b.age_ticks >= b.max_lifespan {
                b.alive = false;
                b.death_cause = DeathCause::OldAge;
            }

            if !b.alive {
                if let Some(cidx) = b.carrying.take() {
                    let obj = &mut self.objects[cidx];
                    obj.carried_by = None;
                    obj.x = bx;
                    obj.y = by;
                    self.tiles[ti].objects.push(cidx);
                }
                newly_dead.push((i, bx, by));
                continue;
            }

            let novelty = ((self.tiles[ti].objects.len() as f32 * 0.25)
                + (if self.tick < (DAY_TICKS as u64 * 2) { 0.3 } else { 0.0 }))
                .min(1.0);

            let prev = b.prev_homeostasis;
            b.feelings = FeelingState::compute(
                &b.dna,
                b.energy,
                b.warmth,
                b.integrity,
                b.stamina,
                prev,
                b.harm_this_tick,
                nearby_bodies,
                nearby_young_distressed,
                nearby_distressed_relief,
                novelty,
            );
        }

        // Apply nursing energy/warmth transfers after main pass.
        for (infant_idx, parent_idx, parent_warmth) in nurse_transfers {
            if self.bodies[infant_idx].alive
                && self.bodies[parent_idx].alive
                && self.bodies[parent_idx].energy > 0.42
            {
                self.bodies[parent_idx].energy =
                    (self.bodies[parent_idx].energy - INFANT_NURSE_PARENT_COST).max(0.0);
                let inf = &mut self.bodies[infant_idx];
                inf.energy = (inf.energy + INFANT_NURSE_RATE).min(0.85);
                inf.warmth = (inf.warmth + (parent_warmth - inf.warmth).max(0.0) * 0.04).min(1.0);
            }
        }

        // Process deaths: recycle slots & return nutrients to soil.
        for (slot_idx, dx, dy) in newly_dead {
            self.total_deaths += 1;
            living_count = living_count.saturating_sub(1);
            let ti = self.tile_idx(dx, dy);
            self.tiles[ti].soil_fertility = (self.tiles[ti].soil_fertility + 0.05).min(1.0);
            if self.enable_reproduction {
                self.free_body_slots.push(slot_idx);
            }
        }

        // Biological reproduction (only when enabled in Layer 2+).
        if self.enable_reproduction && living_count < MAX_LIVING_BODIES {
            let max_scan = self.bodies.len();
            let mut eligible = Vec::new();
            let mut eligible_mask = vec![false; max_scan];
            for i in 0..max_scan {
                let b = &self.bodies[i];
                let max_repro_age = (b.max_lifespan * 82) / 100;
                if b.alive
                    && b.age_ticks >= REPRO_MIN_AGE
                    && b.age_ticks <= max_repro_age
                    && b.repro_cooldown == 0
                    && b.energy >= REPRO_MIN_ENERGY
                    && b.warmth >= REPRO_MIN_WARMTH
                    && b.integrity >= REPRO_MIN_INTEGRITY
                {
                    eligible.push(i);
                    eligible_mask[i] = true;
                }
            }

            let mut used = vec![false; max_scan];
            for &a in &eligible {
                if living_count >= MAX_LIVING_BODIES {
                    break;
                }
                if used[a] || !self.bodies[a].alive || self.bodies[a].repro_cooldown > 0 {
                    continue;
                }
                let (ax, ay) = (self.bodies[a].x, self.bodies[a].y);
                let mut partner_opt = None;
                self.for_each_body_near(ax, ay, 4, |j| {
                    if partner_opt.is_none()
                        && j != a
                        && j < max_scan
                        && eligible_mask[j]
                        && !used[j]
                        && self.bodies[j].repro_cooldown == 0
                    {
                        partner_opt = Some(j);
                    }
                });
                if let Some(b) = partner_opt {
                    used[a] = true;
                    used[b] = true;
                    let (dna_a, id_a, gen_a) = (
                        self.bodies[a].dna,
                        self.bodies[a].id,
                        self.bodies[a].generation,
                    );
                    let (dna_b, id_b, gen_b) = (
                        self.bodies[b].dna,
                        self.bodies[b].id,
                        self.bodies[b].generation,
                    );
                    self.bodies[a].energy =
                        (self.bodies[a].energy - REPRO_ENERGY_COST_PRIMARY).max(0.15);
                    self.bodies[a].repro_cooldown = REPRO_COOLDOWN_TICKS;
                    self.bodies[a].children_born += 1;

                    self.bodies[b].energy =
                        (self.bodies[b].energy - REPRO_ENERGY_COST_PARTNER).max(0.15);
                    self.bodies[b].repro_cooldown = REPRO_COOLDOWN_TICKS / 4;
                    self.bodies[b].children_born += 1;

                    let child_dna = Dna::inherit(&dna_a, &dna_b, &mut self.rng);
                    let child_gen = gen_a.max(gen_b) + 1;
                    if let Some(slot_idx) = self.spawn_body_with_lineage(
                        ax,
                        ay,
                        child_dna,
                        false,
                        child_gen,
                        [id_a, id_b],
                    ) {
                        let body_id = self.bodies[slot_idx].id;
                        self.births_this_tick.push(BirthEvent {
                            slot_idx,
                            body_id,
                            generation: child_gen,
                            parent_a_id: id_a,
                            parent_b_id: id_b,
                        });
                        self.total_births += 1;
                        living_count += 1;
                    }
                }
            }
        }
    }
}
