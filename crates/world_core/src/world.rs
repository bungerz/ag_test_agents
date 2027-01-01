//! Spatial world terrain, 10 distinct geographic/climatic presets, and deterministic state.

use crate::body::{Body, Dna};
use crate::matter::{MatterKind, MatterObject, MatterProps};
use crate::rng::SeededRng;
use crate::scales::{MAX_WORLD_OBJECTS, SEASON_TICKS, YEAR_TICKS};

/// Ten varied physical environments for multi-world experiments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldPreset {
    TemperateValley,
    HarshWinter,
    PatchyHighlands,
    LushRiver,
    ColdSteppe,
    DryScrub,
    DenseWoods,
    MountainBasin,
    WindyCoast,
    MixedFrontier,
}

impl WorldPreset {
    pub const ALL: [WorldPreset; 10] = [
        WorldPreset::TemperateValley,
        WorldPreset::HarshWinter,
        WorldPreset::PatchyHighlands,
        WorldPreset::LushRiver,
        WorldPreset::ColdSteppe,
        WorldPreset::DryScrub,
        WorldPreset::DenseWoods,
        WorldPreset::MountainBasin,
        WorldPreset::WindyCoast,
        WorldPreset::MixedFrontier,
    ];

    pub fn name(self) -> &'static str {
        match self {
            WorldPreset::TemperateValley => "temperate_valley",
            WorldPreset::HarshWinter => "harsh_winter",
            WorldPreset::PatchyHighlands => "patchy_highlands",
            WorldPreset::LushRiver => "lush_river",
            WorldPreset::ColdSteppe => "cold_steppe",
            WorldPreset::DryScrub => "dry_scrub",
            WorldPreset::DenseWoods => "dense_woods",
            WorldPreset::MountainBasin => "mountain_basin",
            WorldPreset::WindyCoast => "windy_coast",
            WorldPreset::MixedFrontier => "mixed_frontier",
        }
    }

    /// (base_temp, seasonal_swing, moisture_bias, plant_density, stone_density, fauna_density)
    pub fn climate_params(self) -> (f32, f32, f32, f32, f32, f32) {
        match self {
            WorldPreset::TemperateValley => (0.50, 0.30, 0.58, 1.00, 0.90, 0.85),
            WorldPreset::HarshWinter => (0.39, 0.38, 0.52, 0.85, 1.00, 0.90),
            WorldPreset::PatchyHighlands => (0.45, 0.34, 0.48, 0.78, 1.30, 0.80),
            WorldPreset::LushRiver => (0.53, 0.27, 0.72, 1.25, 0.75, 0.95),
            WorldPreset::ColdSteppe => (0.41, 0.36, 0.42, 0.72, 0.95, 1.10),
            WorldPreset::DryScrub => (0.56, 0.32, 0.36, 0.68, 1.15, 0.80),
            WorldPreset::DenseWoods => (0.48, 0.29, 0.66, 1.30, 0.80, 0.90),
            WorldPreset::MountainBasin => (0.43, 0.35, 0.55, 0.80, 1.35, 0.75),
            WorldPreset::WindyCoast => (0.49, 0.28, 0.68, 0.92, 0.90, 1.05),
            WorldPreset::MixedFrontier => (0.46, 0.33, 0.54, 0.95, 1.05, 1.00),
        }
    }
}

/// Physical action submitted by a body to the world.
#[derive(Clone, Copy, Debug)]
pub enum WorldAction {
    Idle,
    Move(i8, i8),
    PickUp(usize),
    Drop,
    PlaceCarried,
    Eat(Option<usize>),
    ApplyForceMatter(usize),
    ApplyForceAgent(usize),
    Bind(usize),
    Rest,
    EmitSignal([u8; 4], u8),
    MarkSurface(usize, [u8; 4], u8),
    GiveCarried(usize),
}

/// One cell of the 2D landscape.
#[derive(Clone, Debug, Default)]
pub struct Tile {
    pub elevation: f32,
    pub soil_moisture: f32,
    pub soil_fertility: f32,
    pub base_temp_offset: f32,
    /// Worn track density [0.0, 1.0] created by footsteps.
    pub wear: f32,
    /// Current ambient temperature [0.0, 1.0] including season, day, and fire.
    pub temp: f32,
    /// Fire heat boost added directly this tick.
    pub fire_heat: f32,
    /// Thermal/wind buffering from nearby placed heavy durable matter [0.0, 1.0].
    pub shelter: f32,
    /// Indices of uncarried objects physically resting on this tile.
    pub objects: Vec<usize>,
    /// Cached plant count on tile to avoid repeated scanning.
    pub plant_count: u8,
}

/// Pending unified physical force directed at a matter object within the current tick.
#[derive(Clone, Copy, Debug)]
pub struct PendingForce {
    pub actor_idx: usize,
    pub target_obj_idx: usize,
    pub striker_obj_idx: Option<usize>,
    pub force_mag: f32,
    pub striker_hardness: f32,
    pub striker_sharpness: f32,
    pub striker_dry_woody: bool,
    pub striker_mass: f32,
}

/// Record emitted whenever a biological birth occurs during a tick.
#[derive(Clone, Copy, Debug)]
pub struct BirthEvent {
    pub slot_idx: usize,
    pub body_id: u64,
    pub generation: u32,
    pub parent_a_id: u64,
    pub parent_b_id: u64,
}

/// Complete physical simulation state.
pub struct World {
    pub width: usize,
    pub height: usize,
    pub preset: WorldPreset,
    pub tick: u64,
    pub rng: SeededRng,
    pub tiles: Vec<Tile>,
    pub objects: Vec<MatterObject>,
    pub free_object_slots: Vec<usize>,
    pub burning_objects: Vec<usize>,
    pub fauna_objects: Vec<usize>,
    pub bodies: Vec<Body>,
    pub free_body_slots: Vec<usize>,
    /// Coarse 4x4-tile spatial bucket grid for O(1) nearby-body queries.
    pub cells_w: usize,
    pub cells_h: usize,
    pub body_cells: Vec<Vec<usize>>,
    pub births_this_tick: Vec<BirthEvent>,
    pub enable_reproduction: bool,
    /// Toggle for Layer 3 no_combined_force control (default true).
    pub enable_combined_force: bool,
    /// Toggles for Layer 4 no_signals / no_marks controls (default true).
    pub enable_signals: bool,
    pub enable_marks: bool,
    /// Toggle for Layer 5 no_give control (default true).
    pub enable_give: bool,
    /// Toggle for the no_eyes control: whether bodies can see how full a plant is (default true).
    pub enable_fullness_sight: bool,
    pub total_births: u64,
    pub total_deaths: u64,
    pub max_generation: u32,
    /// Probability that newly shed/harvested food is hard-shelled (0.0 preserves Layer 1).
    pub hard_nut_ratio: f32,
    /// Optional mild-climate override for physical regime-shift experiments.
    pub mild_climate_override: bool,
    pub pending_forces: Vec<PendingForce>,
    pub next_entity_id: u64,
    /// Aggregate world-level physical event counters for experiment reporting.
    pub total_fire_starts: u64,
    pub total_shape_events: u64,
    pub total_bind_events: u64,
    pub total_shelter_placements: u64,
    pub total_germinations: u64,
    pub total_combined_force_hits: u64,
    pub total_large_fauna_coop_kills: u64,
    pub total_heavy_boulder_coop_moves: u64,
    pub total_signals_emitted: u64,
    pub total_marks_made: u64,
    pub total_gives: u64,
    pub total_food_gives: u64,
    pub total_give_to_distressed: u64,
}

impl World {
    pub fn new(width: usize, height: usize, preset: WorldPreset, seed: u64) -> Self {
        let mut rng = SeededRng::from_seed(seed);
        let (_, _, moisture_bias, plant_density, stone_density, fauna_density) =
            preset.climate_params();

        let mut tiles = Vec::with_capacity(width * height);
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let max_dist = (cx * cx + cy * cy).sqrt().max(1.0);

        for y in 0..height {
            for x in 0..width {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let dist_norm = (dx * dx + dy * dy).sqrt() / max_dist;

                // Gentle wave elevation rising subtly toward the outer frontier.
                let wave = ((x as f32 * 0.21).sin() * (y as f32 * 0.19).cos()) * 0.22
                    + ((x as f32 * 0.08 + y as f32 * 0.11).sin()) * 0.14;
                let elevation = (0.18 + dist_norm * 0.48 + wave + rng.next_range_f32(-0.04, 0.04))
                    .clamp(0.0, 1.0);

                // Forgiving starting basin is slightly warmer and moister.
                let basin_bonus = (1.0 - dist_norm * 1.4).max(0.0);
                let river_band = ((y as f32 - cy + (x as f32 * 0.14).sin() * 4.0).abs() / 6.0)
                    .min(1.0);
                let moisture = (moisture_bias + basin_bonus * 0.18 + (1.0 - river_band) * 0.22
                    - elevation * 0.22
                    + rng.next_range_f32(-0.08, 0.08))
                    .clamp(0.05, 1.0);

                let fertility = (0.45 + moisture * 0.42 + basin_bonus * 0.16 - elevation * 0.28)
                    .clamp(0.08, 1.0);

                let base_temp_offset = basin_bonus * 0.09 - elevation * 0.16;

                tiles.push(Tile {
                    elevation,
                    soil_moisture: moisture,
                    soil_fertility: fertility,
                    base_temp_offset,
                    wear: 0.0,
                    temp: 0.50,
                    fire_heat: 0.0,
                    shelter: 0.0,
                    objects: Vec::new(),
                    plant_count: 0,
                });
            }
        }

        let cells_w = (width + 3) / 4;
        let cells_h = (height + 3) / 4;
        let mut world = Self {
            width,
            height,
            preset,
            tick: 0,
            rng,
            tiles,
            objects: Vec::with_capacity(MAX_WORLD_OBJECTS),
            free_object_slots: Vec::new(),
            burning_objects: Vec::new(),
            fauna_objects: Vec::new(),
            bodies: Vec::new(),
            free_body_slots: Vec::new(),
            cells_w,
            cells_h,
            body_cells: vec![Vec::new(); cells_w * cells_h],
            births_this_tick: Vec::new(),
            enable_reproduction: false,
            enable_combined_force: true,
            enable_signals: true,
            enable_marks: true,
            enable_give: true,
            enable_fullness_sight: true,
            total_births: 0,
            total_deaths: 0,
            max_generation: 0,
            hard_nut_ratio: 0.0,
            mild_climate_override: false,
            pending_forces: Vec::new(),
            next_entity_id: 1,
            total_fire_starts: 0,
            total_shape_events: 0,
            total_bind_events: 0,
            total_shelter_placements: 0,
            total_germinations: 0,
            total_combined_force_hits: 0,
            total_large_fauna_coop_kills: 0,
            total_heavy_boulder_coop_moves: 0,
            total_signals_emitted: 0,
            total_marks_made: 0,
            total_gives: 0,
            total_food_gives: 0,
            total_give_to_distressed: 0,
        };

        world.populate_initial_nature(plant_density, stone_density, fauna_density);
        world.recompute_all_temperatures();
        world
    }

    /// Rebuilds the coarse 4x4 spatial bucket grid for living bodies.
    pub fn rebuild_body_grid(&mut self) {
        for cell in &mut self.body_cells {
            cell.clear();
        }
        let cw = self.cells_w;
        for (i, b) in self.bodies.iter().enumerate() {
            if !b.alive {
                continue;
            }
            let cx = (b.x / 4).min(cw - 1);
            let cy = (b.y / 4).min(self.cells_h - 1);
            self.body_cells[cy * cw + cx].push(i);
        }
    }

    /// Iterates living body indices whose 4x4 cell overlaps `[x-radius..=x+radius, y-radius..=y+radius]`.
    pub fn for_each_body_near(&self, x: usize, y: usize, radius: usize, mut f: impl FnMut(usize)) {
        if self.body_cells.is_empty() {
            return;
        }
        let min_cx = (x.saturating_sub(radius)) / 4;
        let max_cx = ((x + radius).min(self.width - 1) / 4).min(self.cells_w - 1);
        let min_cy = (y.saturating_sub(radius)) / 4;
        let max_cy = ((y + radius).min(self.height - 1) / 4).min(self.cells_h - 1);
        for cy in min_cy..=max_cy {
            let row = cy * self.cells_w;
            for cx in min_cx..=max_cx {
                for &idx in &self.body_cells[row + cx] {
                    let b = &self.bodies[idx];
                    if b.alive && b.x.abs_diff(x) <= radius && b.y.abs_diff(y) <= radius {
                        f(idx);
                    }
                }
            }
        }
    }

    #[inline]
    pub fn tile_idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    /// 0.0..=1.0 seasonal phase (0.0 spring, 0.25 summer peak, 0.5 autumn, 0.75 winter trough).
    #[inline]
    pub fn season_phase(&self) -> f32 {
        ((self.tick % YEAR_TICKS as u64) as f32) / (YEAR_TICKS as f32)
    }

    /// 0 = spring, 1 = summer, 2 = autumn, 3 = winter.
    #[inline]
    pub fn season_index(&self) -> u32 {
        ((self.tick % YEAR_TICKS as u64) as u32) / SEASON_TICKS
    }

    #[inline]
    pub fn year_index(&self) -> u32 {
        (self.tick / YEAR_TICKS as u64) as u32
    }

    /// Global ambient base temperature curve for the current tick.
    #[inline]
    pub fn global_ambient_temp(&self) -> f32 {
        if self.mild_climate_override {
            return 0.60;
        }
        let (base, swing, _, _, _, _) = self.preset.climate_params();
        let season_wave = (std::f32::consts::TAU * self.season_phase()).sin();
        let day_phase = ((self.tick % crate::scales::DAY_TICKS as u64) as f32)
            / (crate::scales::DAY_TICKS as f32);
        let day_wave = (std::f32::consts::TAU * day_phase).sin();
        (base + season_wave * swing + day_wave * 0.06).clamp(0.0, 1.0)
    }

    pub fn spawn_object(
        &mut self,
        x: usize,
        y: usize,
        props: MatterProps,
        kind: MatterKind,
    ) -> Option<usize> {
        let x = x.min(self.width - 1);
        let y = y.min(self.height - 1);
        let id = self.next_entity_id;
        self.next_entity_id += 1;

        let obj = MatterObject::new(id, x, y, props, kind);
        let idx = if let Some(slot) = self.free_object_slots.pop() {
            self.objects[slot] = obj;
            slot
        } else if self.objects.len() < MAX_WORLD_OBJECTS {
            let slot = self.objects.len();
            self.objects.push(obj);
            slot
        } else {
            return None;
        };

        let ti = self.tile_idx(x, y);
        self.tiles[ti].objects.push(idx);
        if kind == MatterKind::LivingPlant {
            self.tiles[ti].plant_count = self.tiles[ti].plant_count.saturating_add(1);
        } else if kind == MatterKind::Fauna {
            self.fauna_objects.push(idx);
        }
        if self.objects[idx].props.is_burning() {
            self.burning_objects.push(idx);
        }
        Some(idx)
    }

    pub fn remove_object_from_tile(&mut self, obj_idx: usize) {
        let (x, y, kind) = {
            let o = &self.objects[obj_idx];
            (o.x, o.y, o.kind)
        };
        let ti = self.tile_idx(x, y);
        if let Some(pos) = self.tiles[ti].objects.iter().position(|&i| i == obj_idx) {
            self.tiles[ti].objects.swap_remove(pos);
        }
        if kind == MatterKind::LivingPlant {
            self.tiles[ti].plant_count = self.tiles[ti].plant_count.saturating_sub(1);
        }
    }

    pub fn destroy_object(&mut self, obj_idx: usize) {
        if !self.objects[obj_idx].alive {
            return;
        }
        let was_placed = self.objects[obj_idx].is_placed;
        let x = self.objects[obj_idx].x;
        let y = self.objects[obj_idx].y;
        if let Some(holder) = self.objects[obj_idx].carried_by {
            if self.bodies[holder].carrying == Some(obj_idx) {
                self.bodies[holder].carrying = None;
            }
        } else {
            self.remove_object_from_tile(obj_idx);
        }
        self.objects[obj_idx].alive = false;
        self.objects[obj_idx].carried_by = None;
        self.objects[obj_idx].is_placed = false;
        self.free_object_slots.push(obj_idx);
        if was_placed {
            self.recompute_shelter_around(x, y);
        }
    }

    pub fn spawn_body(&mut self, x: usize, y: usize, dna: Dna, start_adult: bool) -> usize {
        self.spawn_body_with_lineage(x, y, dna, start_adult, 0, [0, 0])
            .expect("MAX_LIVING_BODIES exceeded in spawn_body")
    }

    pub fn spawn_body_with_lineage(
        &mut self,
        x: usize,
        y: usize,
        dna: Dna,
        start_adult: bool,
        generation: u32,
        parent_ids: [u64; 2],
    ) -> Option<usize> {
        let id = self.next_entity_id;
        let body = Body::new_with_lineage(
            id,
            dna,
            x.min(self.width - 1),
            y.min(self.height - 1),
            start_adult,
            generation,
            parent_ids,
        );
        let idx = if let Some(slot) = self.free_body_slots.pop() {
            self.bodies[slot] = body;
            slot
        } else if self.bodies.len() < crate::scales::MAX_LIVING_BODIES {
            let slot = self.bodies.len();
            self.bodies.push(body);
            slot
        } else {
            return None;
        };
        self.next_entity_id += 1;
        if generation > self.max_generation {
            self.max_generation = generation;
        }
        Some(idx)
    }

    /// Shifts physical nature regime (hard-shelled food share and seasonal cold).
    /// Pure environment change — never touches living minds.
    pub fn shift_resource_regime(&mut self, hard_nuts_present: bool, mild_climate: bool) {
        self.hard_nut_ratio = if hard_nuts_present { 0.45 } else { 0.0 };
        self.mild_climate_override = mild_climate;
        if !hard_nuts_present {
            for obj in &mut self.objects {
                if obj.alive
                    && (obj.kind == MatterKind::RawMatter || obj.kind == MatterKind::Composite)
                    && obj.props.nutrition >= 0.25
                    && obj.props.hardness >= 0.35
                {
                    obj.props.hardness = 0.14;
                }
            }
        } else {
            // Seed a fresh batch of hard-shelled nuts across existing mature plants.
            let mut coords = Vec::new();
            for obj in &self.objects {
                if obj.alive && obj.kind == MatterKind::LivingPlant {
                    coords.push((obj.x, obj.y));
                    if coords.len() >= 120 {
                        break;
                    }
                }
            }
            for (x, y) in coords {
                if self.rng.next_f32() < 0.65 {
                    let nut = MatterProps {
                        mass: self.rng.next_range_f32(0.14, 0.28),
                        hardness: self.rng.next_range_f32(0.58, 0.80),
                        sharpness: 0.0,
                        flexibility: 0.10,
                        moisture: 0.20,
                        nutrition: self.rng.next_range_f32(0.68, 0.92),
                        decay: 0.0,
                        temperature: self.tiles[self.tile_idx(x, y)].temp,
                        viability: 0.72,
                        durability: 0.45,
                    };
                    self.spawn_object(x, y, nut, MatterKind::RawMatter);
                }
            }
        }
        // Humid warm era dampens loose woody fuel; cold dry era dries it back out.
        for obj in &mut self.objects {
            if obj.alive
                && obj.carried_by.is_none()
                && obj.kind == MatterKind::RawMatter
                && obj.props.nutrition <= 0.02
                && obj.props.hardness >= 0.20
                && obj.props.hardness <= 0.68
            {
                if mild_climate {
                    obj.props.moisture = obj.props.moisture.max(0.45);
                } else {
                    obj.props.moisture = obj.props.moisture.min(0.18);
                }
            }
        }
        self.recompute_all_temperatures();
    }

    pub fn recompute_shelter_around(&mut self, cx: usize, cy: usize) {
        let min_x = cx.saturating_sub(1);
        let max_x = (cx + 1).min(self.width - 1);
        let min_y = cy.saturating_sub(1);
        let max_y = (cy + 1).min(self.height - 1);
        for ty in min_y..=max_y {
            for tx in min_x..=max_x {
                let mut total = 0.0f32;
                let s_min_x = tx.saturating_sub(1);
                let s_max_x = (tx + 1).min(self.width - 1);
                let s_min_y = ty.saturating_sub(1);
                let s_max_y = (ty + 1).min(self.height - 1);
                for sy in s_min_y..=s_max_y {
                    for sx in s_min_x..=s_max_x {
                        let weight = if sx == tx && sy == ty { 1.0 } else { 0.45 };
                        let si = self.tile_idx(sx, sy);
                        for &oidx in &self.tiles[si].objects {
                            let obj = &self.objects[oidx];
                            if obj.alive && obj.is_placed {
                                total += obj.props.shelter_factor() * weight;
                            }
                        }
                    }
                }
                let ti = self.tile_idx(tx, ty);
                self.tiles[ti].shelter = total.clamp(0.0, 1.0);
            }
        }
    }

    pub fn recompute_all_temperatures(&mut self) {
        let g = self.global_ambient_temp();
        for tile in &mut self.tiles {
            let raw = (g + tile.base_temp_offset).clamp(0.0, 1.0);
            // Shelter buffers cold swings toward mild 0.56.
            let buffered = raw + (0.56 - raw).max(0.0) * tile.shelter * 0.65;
            tile.temp = (buffered + tile.fire_heat).clamp(0.0, 1.0);
        }
    }

    fn populate_initial_nature(
        &mut self,
        plant_density: f32,
        stone_density: f32,
        fauna_density: f32,
    ) {
        let area = self.width * self.height;
        let cx = self.width / 2;
        let cy = self.height / 2;
        let ambient = self.global_ambient_temp();

        // 1. Living fruit/seed/fiber plants (denser in fertile moist areas).
        let target_plants = ((area as f32 * 0.115) * plant_density).round() as usize;
        let mut spawned = 0usize;
        for _ in 0..(target_plants * 4) {
            if spawned >= target_plants {
                break;
            }
            let x = self.rng.next_range_usize(self.width);
            let y = self.rng.next_range_usize(self.height);
            let ti = self.tile_idx(x, y);
            if self.tiles[ti].plant_count > 0 {
                continue;
            }
            let fert = self.tiles[ti].soil_fertility;
            if self.rng.next_f32() < fert * 1.15 {
                let props = MatterProps {
                    mass: self.rng.next_range_f32(1.4, 2.8),
                    hardness: self.rng.next_range_f32(0.35, 0.58),
                    sharpness: 0.05,
                    flexibility: self.rng.next_range_f32(0.25, 0.55),
                    moisture: self.rng.next_range_f32(0.45, 0.72),
                    nutrition: self.rng.next_range_f32(0.20, 0.45),
                    decay: 0.0,
                    temperature: ambient,
                    viability: self.rng.next_range_f32(0.55, 0.90),
                    durability: self.rng.next_range_f32(0.60, 0.90),
                };
                if let Some(idx) = self.spawn_object(x, y, props, MatterKind::LivingPlant) {
                    self.objects[idx].growth = self.rng.next_range_f32(0.55, 1.0);
                    spawned += 1;
                }
            }
        }

        // 2. Edible loose fruits/nuts scattered naturally, extra near the forgiving basin.
        let target_food = ((area as f32 * 0.08) * plant_density).round() as usize;
        for i in 0..target_food {
            let (x, y) = if i < target_food / 3 {
                let rx = (cx as i32 + self.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, self.width as i32 - 1) as usize;
                let ry = (cy as i32 + self.rng.next_range_usize(17) as i32 - 8)
                    .clamp(0, self.height as i32 - 1) as usize;
                (rx, ry)
            } else {
                (
                    self.rng.next_range_usize(self.width),
                    self.rng.next_range_usize(self.height),
                )
            };
            let hard_nut = self.rng.next_f32() < 0.30;
            let props = MatterProps {
                mass: self.rng.next_range_f32(0.12, 0.30),
                hardness: if hard_nut {
                    self.rng.next_range_f32(0.55, 0.78)
                } else {
                    self.rng.next_range_f32(0.08, 0.28)
                },
                sharpness: 0.0,
                flexibility: 0.12,
                moisture: if hard_nut { 0.22 } else { 0.62 },
                nutrition: if hard_nut {
                    self.rng.next_range_f32(0.65, 0.92)
                } else {
                    self.rng.next_range_f32(0.45, 0.75)
                },
                decay: self.rng.next_range_f32(0.0, 0.10),
                temperature: ambient,
                viability: self.rng.next_range_f32(0.55, 0.92),
                durability: self.rng.next_range_f32(0.28, 0.52),
            };
            self.spawn_object(x, y, props, MatterKind::RawMatter);
        }

        // 3. Dry woody branches / fuel.
        let target_wood = ((area as f32 * 0.055) * plant_density).round() as usize;
        for _ in 0..target_wood {
            let x = self.rng.next_range_usize(self.width);
            let y = self.rng.next_range_usize(self.height);
            let props = MatterProps {
                mass: self.rng.next_range_f32(0.35, 0.85),
                hardness: self.rng.next_range_f32(0.36, 0.56),
                sharpness: self.rng.next_range_f32(0.05, 0.18),
                flexibility: self.rng.next_range_f32(0.15, 0.35),
                moisture: self.rng.next_range_f32(0.08, 0.28),
                nutrition: 0.0,
                decay: 0.0,
                temperature: ambient,
                viability: 0.0,
                durability: self.rng.next_range_f32(0.50, 0.80),
            };
            self.spawn_object(x, y, props, MatterKind::RawMatter);
        }

        // 4. Flexible plant fibers/vines.
        let target_fiber = ((area as f32 * 0.04) * plant_density).round() as usize;
        for _ in 0..target_fiber {
            let x = self.rng.next_range_usize(self.width);
            let y = self.rng.next_range_usize(self.height);
            let props = MatterProps {
                mass: self.rng.next_range_f32(0.10, 0.25),
                hardness: self.rng.next_range_f32(0.08, 0.22),
                sharpness: 0.0,
                flexibility: self.rng.next_range_f32(0.68, 0.96),
                moisture: self.rng.next_range_f32(0.15, 0.35),
                nutrition: 0.02,
                decay: 0.0,
                temperature: ambient,
                viability: 0.0,
                durability: self.rng.next_range_f32(0.45, 0.78),
            };
            self.spawn_object(x, y, props, MatterKind::RawMatter);
        }

        // 5. Stones (small portable stones + heavy boulders impossible for 1 person to lift).
        let target_stones = ((area as f32 * 0.055) * stone_density).round() as usize;
        for i in 0..target_stones {
            let x = self.rng.next_range_usize(self.width);
            let y = self.rng.next_range_usize(self.height);
            let heavy = i % 4 == 0;
            let props = MatterProps {
                mass: if heavy {
                    self.rng.next_range_f32(1.45, 2.60)
                } else {
                    self.rng.next_range_f32(0.38, 0.92)
                },
                hardness: self.rng.next_range_f32(0.75, 0.98),
                sharpness: self.rng.next_range_f32(0.05, 0.25),
                flexibility: 0.02,
                moisture: 0.02,
                nutrition: 0.0,
                decay: 0.0,
                temperature: ambient,
                viability: 0.0,
                durability: self.rng.next_range_f32(0.85, 1.0),
            };
            self.spawn_object(x, y, props, MatterKind::RawMatter);
        }

        // 6. Small and large fauna (large fauna exceeds solo comfortable hunting mass).
        let target_fauna = ((area as f32 * 0.015) * fauna_density).round() as usize;
        for i in 0..target_fauna {
            let x = self.rng.next_range_usize(self.width);
            let y = self.rng.next_range_usize(self.height);
            let large = i % 2 == 0;
            let props = MatterProps {
                mass: if large {
                    self.rng.next_range_f32(1.55, 2.40)
                } else {
                    self.rng.next_range_f32(0.35, 0.70)
                },
                hardness: if large { 0.35 } else { 0.18 },
                sharpness: 0.15,
                flexibility: 0.55,
                moisture: 0.60,
                nutrition: if large { 0.95 } else { 0.65 },
                decay: 0.0,
                temperature: 0.62,
                viability: 0.0,
                durability: if large { 0.85 } else { 0.45 },
            };
            self.spawn_object(x, y, props, MatterKind::Fauna);
        }
    }

    /// Deterministic cryptographic-style state digest for replay verification.
    pub fn state_hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        mix(&mut h, self.tick);
        mix(&mut h, self.rng.state_digest());
        for t in &self.tiles {
            mix(&mut h, t.wear.to_bits() as u64);
            mix(&mut h, t.temp.to_bits() as u64);
            mix(&mut h, t.shelter.to_bits() as u64);
            mix(&mut h, t.soil_fertility.to_bits() as u64);
        }
        for o in &self.objects {
            if o.alive {
                o.digest(&mut h);
            }
        }
        for b in &self.bodies {
            b.digest(&mut h);
        }
        h
    }
}
