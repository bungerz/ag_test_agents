//! Continuous-attribute physical matter, composites, and durable surface marks.

/// Ten continuous physical quantities describing any piece of matter.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatterProps {
    /// Physical weight in [0.05, 5.0]. Items above strength * 1.15 cannot be lifted alone.
    pub mass: f32,
    /// Resistance to deformation/shaping in [0.0, 1.0]. Harder matter shapes softer matter.
    pub hardness: f32,
    /// Edge acuity in [0.0, 1.0]. Amplifies force concentration.
    pub sharpness: f32,
    /// Pliability in [0.0, 1.0]. Sufficiently flexible matter can bind two pieces together.
    pub flexibility: f32,
    /// Water content in [0.0, 1.0]. Slows ignition, accelerates rot.
    pub moisture: f32,
    /// Digestible caloric density in [0.0, 1.0].
    pub nutrition: f32,
    /// Spoilage fraction in [0.0, 1.0]. Reduces usable nutrition.
    pub decay: f32,
    /// Thermal state in [0.0, 1.0] (0.0 freezing, 0.5 mild, 0.68+ hot/cooked, 0.85+ burning).
    pub temperature: f32,
    /// Biological germination potential in [0.0, 1.0].
    pub viability: f32,
    /// Structural integrity / wear resistance in [0.0, 1.0].
    pub durability: f32,
}

impl MatterProps {
    #[inline]
    pub fn clamp_all(&mut self) {
        self.mass = self.mass.clamp(0.05, 5.0);
        self.hardness = self.hardness.clamp(0.0, 1.0);
        self.sharpness = self.sharpness.clamp(0.0, 1.0);
        self.flexibility = self.flexibility.clamp(0.0, 1.0);
        self.moisture = self.moisture.clamp(0.0, 1.0);
        self.nutrition = self.nutrition.clamp(0.0, 1.0);
        self.decay = self.decay.clamp(0.0, 1.0);
        self.temperature = self.temperature.clamp(0.0, 1.0);
        self.viability = self.viability.clamp(0.0, 1.0);
        self.durability = self.durability.clamp(0.0, 1.0);
    }

    #[inline]
    pub fn is_dry_fuel(&self) -> bool {
        self.hardness >= 0.2 && self.hardness <= 0.68 && self.moisture <= 0.35 && self.durability >= 0.15
    }

    #[inline]
    pub fn is_burning(&self) -> bool {
        self.temperature >= crate::scales::IGNITION_TEMP && self.durability > 0.02
    }

    #[inline]
    pub fn shelter_factor(&self) -> f32 {
        (self.mass / crate::scales::SHELTER_MASS_REF).min(1.0)
            * self.hardness.clamp(0.0, 1.0)
            * self.durability.clamp(0.0, 1.0)
    }

    #[inline]
    pub fn usable_nutrition(&self) -> f32 {
        let fresh = (1.0 - self.decay).clamp(0.0, 1.0);
        // Harder raw matter is harder to digest unless softened by heat or crushing.
        let digestibility = (1.0 - self.hardness * 0.65).clamp(0.25, 1.0);
        self.nutrition * fresh * digestibility
    }
}

/// Durable arbitrary mark sequence impressed onto a physical surface.
#[derive(Clone, Copy, Debug, Default)]
pub struct SurfaceMarks {
    pub tokens: [u8; 4],
    pub len: u8,
    pub clarity: f32,
}

impl SurfaceMarks {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0 || self.clarity <= 0.01
    }
}

/// Broad physical ecology class only (never tool/building names).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MatterKind {
    RawMatter = 0,
    LivingPlant = 1,
    Fauna = 2,
    Composite = 3,
}

/// Any physical entity resting on, growing in, moving across, or carried inside the world.
#[derive(Clone, Debug)]
pub struct MatterObject {
    pub id: u64,
    pub x: usize,
    pub y: usize,
    pub props: MatterProps,
    pub kind: MatterKind,
    /// Number of bound physical components (1 for raw matter, >1 for composites).
    pub part_count: u8,
    /// Compressed summary of constituent properties [avg_hardness, max_sharpness, avg_flex, avg_durability].
    pub part_summary: [f32; 4],
    /// Optional durable marks impressed on this object's surface.
    pub marks: SurfaceMarks,
    /// Placed firmly onto terrain (contributes to tile shelter if heavy/hard/durable).
    pub is_placed: bool,
    /// Growth phase in [0.0, 1.0] for living plants.
    pub growth: f32,
    /// Remaining vitality/energy for fauna.
    pub fauna_energy: f32,
    /// Index into `World::bodies` if currently carried.
    pub carried_by: Option<usize>,
    /// Invisible provenance ID for experiment auditing (never exposed to minds).
    pub origin_lineage: u64,
    /// Tracks whether this slot represents an existing physical object.
    pub alive: bool,
    /// Physical momentum from a recent unabsorbed force on this object (enables multi-tick flanking).
    pub recent_force: f32,
    /// Entity ID of the body that applied the recent force (0 = none).
    pub recent_force_actor: u64,
    /// Remaining ticks of physical stagger window.
    pub recent_force_ttl: u8,
}

impl MatterObject {
    pub fn new(id: u64, x: usize, y: usize, props: MatterProps, kind: MatterKind) -> Self {
        let mut p = props;
        p.clamp_all();
        Self {
            id,
            x,
            y,
            part_summary: [p.hardness, p.sharpness, p.flexibility, p.durability],
            props: p,
            kind,
            part_count: 1,
            marks: SurfaceMarks::default(),
            is_placed: false,
            growth: if kind == MatterKind::LivingPlant { 0.85 } else { 0.0 },
            fauna_energy: if kind == MatterKind::Fauna { 1.0 } else { 0.0 },
            carried_by: None,
            origin_lineage: id,
            alive: true,
            recent_force: 0.0,
            recent_force_actor: 0,
            recent_force_ttl: 0,
        }
    }

    #[inline]
    pub fn digest(&self, h: &mut u64) {
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        mix(h, self.id);
        mix(h, self.x as u64);
        mix(h, self.y as u64);
        mix(h, self.kind as u64);
        mix(h, self.part_count as u64);
        mix(h, self.is_placed as u64);
        mix(h, self.alive as u64);
        mix(h, self.carried_by.map(|v| v as u64 + 1).unwrap_or(0));
        mix(h, self.props.mass.to_bits() as u64);
        mix(h, self.props.hardness.to_bits() as u64);
        mix(h, self.props.sharpness.to_bits() as u64);
        mix(h, self.props.flexibility.to_bits() as u64);
        mix(h, self.props.moisture.to_bits() as u64);
        mix(h, self.props.nutrition.to_bits() as u64);
        mix(h, self.props.decay.to_bits() as u64);
        mix(h, self.props.temperature.to_bits() as u64);
        mix(h, self.props.viability.to_bits() as u64);
        mix(h, self.props.durability.to_bits() as u64);
        mix(h, self.growth.to_bits() as u64);
        mix(h, self.fauna_energy.to_bits() as u64);
        mix(h, self.marks.len as u64);
        mix(h, self.marks.clarity.to_bits() as u64);
        mix(h, self.recent_force_ttl as u64);
    }
}
