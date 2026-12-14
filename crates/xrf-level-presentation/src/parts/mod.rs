//! Parts an open level reads beside its bundle that only drawing reads, each kept as a session part with its inputs:
//! the AI map and particles (`drawn`), and the spawned objects' hemi lighting (`spawn`). Each `LEVEL_*_PART` constant
//! is its part's `SessionPart::NAME` for the generated bindings.

mod drawn;
mod spawn;

pub use drawn::{LevelAiMapPart, LevelParticlesPart, PackedLevelParticles};
pub use spawn::{LevelHemiPart, LevelSpawnObjectHemi, NamedSpawnVisual};
