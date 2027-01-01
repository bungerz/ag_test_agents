//! Completely world-agnostic autonomous mind crate.
//! Connects to any environment solely through the `AutonomousMind` interface.

pub mod baselines;
pub mod idea;
pub mod interface;
pub mod learner;
pub mod one;
pub mod v2;

pub use baselines::{RandomMind, SimpleReflexMind};
pub use idea::{ActionTemplate, Idea, IdeaBody, IdeaSource, MAX_IDEAS};
pub use interface::{
    Action, AgentView, AuditProvenance, AutonomousMind, FeelingSignals, HeardSignal, MatterView,
    MindTelemetry, Perception,
};
pub use learner::{GrowingIdeaMind, MindConfig};
