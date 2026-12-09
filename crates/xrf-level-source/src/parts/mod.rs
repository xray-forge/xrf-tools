//! Data an open level reads beside its bundle, each kept as a session part with its inputs, so a change updates only
//! that part. Parts are grouped by source: `level`, `spawn`, `drawn`, `environment` and `console`. Each `LEVEL_*_PART`
//! constant is its part's `SessionPart::NAME` for the generated bindings.

mod console;
mod drawn;
mod environment;
mod level;
mod spawn;

pub use console::LevelConsolePart;
pub use drawn::{
  LevelAiMapPart, LevelDetailsPart, LevelLightsPart, LevelObjectMotionsPart, LevelParticlesPart, PackedLevelDetails,
  PackedLevelLights, PackedLevelParticles,
};
pub use environment::{LevelEnvironment, LevelEnvironmentPart, LevelWeatherPart};
pub use level::{
  LevelCollisionPart, LevelGeometryPart, LevelMapArea, LevelMapDescription, LevelMapPart, LevelPlacements,
  LevelPlacementsPart, LevelSurfacesPart, LevelTextureReference, LevelTexturesPart,
};
pub use spawn::{
  LevelGraphPart, LevelHemiPart, LevelSectionsPart, LevelSpawn, LevelSpawnObjectHemi, LevelSpawnPart,
  LevelSpawnVisualsPart, LevelStart, LevelStartOrigin, LevelStartPart, NamedSpawnVisual,
};
pub(crate) use spawn::{LevelSpawnChunks, LevelStartCandidate, ResolvedConfigs};
