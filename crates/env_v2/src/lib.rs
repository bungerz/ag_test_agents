//! Universal multi-world testbed for Macro-Human v2 generalization.
//! Zero social rules — audited by `first_rule_static_audit_zero_social_code`.

pub mod alien_world;
pub mod coop_frontier;
pub mod crisis_world;
pub mod macro_arena;
pub mod simple_land;
pub mod wilderness;

pub use alien_world::{AlienChemistryEnv, AlienRegime};
pub use coop_frontier::{CoopBirthEvent, CoopFrontierEnv, CoopFrontierStats, MAX_COOP_POP};
pub use crisis_world::{CrisisBirthEvent, CrisisFrontierEnv, CrisisStats, MAX_CRISIS_POP};
pub use macro_arena::{ArenaBirthEvent, MacroArenaEnv, MacroArenaStats, MAX_ARENA_POP};
pub use wilderness::WildernessAdapter;
