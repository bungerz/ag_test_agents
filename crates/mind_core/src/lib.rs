//! Completely world-agnostic autonomous mind crate.
//! Connects to any environment solely through the `AutonomousMind` interface.

pub mod baselines;
pub mod idea;
pub mod interface;
pub mod learner;

pub use baselines::{RandomMind, SimpleReflexMind};
pub use idea::{ActionTemplate, Idea, IdeaBody, MAX_IDEAS};
pub use interface::{
    Action, AgentView, AutonomousMind, FeelingSignals, MatterView, MindTelemetry, Perception,
};
pub use learner::GrowingIdeaMind;
