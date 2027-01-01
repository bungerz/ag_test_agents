//! Phase 2 domain-agnostic Macro-Human Mind modules.
//! Strictly zero dependency on Phase 1 `idea.rs` predicates or templates.

pub mod concepts;
pub mod macro_mind;
pub mod protocol;

pub use concepts::{ConceptSpace, EntityConcept, FeatureSalience, SelfProto, MAX_CONCEPTS, MAX_SELF_PROTOS};
pub use macro_mind::{
    lifespan_plasticity, MacroHumanMind, MacroMindConfig, MAX_CUE_ASSOC, MAX_FACES, MAX_HABITS,
    MAX_MODELS, MAX_ROUTINES,
};
pub use protocol::{
    mix64, ActionOption, PerceivedEntity, UniversalMind, UniversalMindTelemetry,
    UniversalObservation, UniversalRandomMind, CUE_DIM, ENTITY_FEAT_DIM, SELF_FEAT_DIM, SIGNAL_DIM,
};
