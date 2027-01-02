//! Phase 2 domain-agnostic Macro-Human Mind modules.
//! Strictly zero dependency on Phase 1 `idea.rs` predicates or templates.

pub mod concepts;
pub mod cues;
pub mod macro_mind;
pub mod protocol;
pub mod results;
pub mod routines;
pub mod scales;
pub mod watching;

pub use concepts::{ConceptSpace, EntityConcept, FeatureSalience, SelfProto, MAX_CONCEPTS, MAX_SELF_PROTOS};
pub use cues::MAX_CUE_ACTIONS;
pub use macro_mind::{
    lifespan_plasticity, MacroHumanMind, MacroMindConfig, MAX_FACES, MAX_HABITS, MAX_MODELS,
};
pub use routines::MAX_ROUTINES;
pub use protocol::{
    mix64, ActionOption, PerceivedEntity, Remembered, UniversalMind, UniversalMindTelemetry,
    UniversalObservation, UniversalRandomMind, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM, SIGNAL_DIM,
};
