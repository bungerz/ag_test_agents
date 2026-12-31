//! Pure material-attribute physical world and biological body engine.
//! Contains zero civilization or social abstractions.

pub mod body;
pub mod feelings;
pub mod matter;
pub mod physics;
pub mod rng;
pub mod scales;
pub mod world;

pub use body::{Body, DeathCause, Dna};
pub use feelings::FeelingState;
pub use matter::{MatterKind, MatterObject, MatterProps, SurfaceMarks};
pub use rng::SeededRng;
pub use world::{BirthEvent, PendingForce, Tile, World, WorldAction, WorldPreset};
