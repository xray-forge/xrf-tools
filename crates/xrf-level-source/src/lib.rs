#![doc = include_str!("../README.md")]

pub(crate) mod console;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod level;
pub(crate) mod parts;
pub(crate) mod report;
pub(crate) mod spawn;
#[cfg(test)]
mod tests;
pub(crate) mod visuals;
pub(crate) mod weather;

pub use crate::console::LevelConsoleDefaults;
pub use crate::level::{
  LevelBundle, LevelConfigs, LevelEntry, LevelSource, LevelSunDescription, OpenedLevel, SelectedLevel,
  SelectedLevelDescription, UnreadableLevelFile,
};
pub use crate::parts::{
  LevelCollision, LevelCollisionForm, LevelCollisionFormPart, LevelCollisionPart, LevelConsolePart, LevelDetailsPart,
  LevelEnvironment, LevelEnvironmentPart, LevelGeometryPart, LevelGraphPart, LevelLightsPart, LevelMapArea,
  LevelMapDescription, LevelMapPart, LevelObjectMotionsPart, LevelPlacements, LevelPlacementsPart, LevelSectionsPart,
  LevelSpawn, LevelSpawnPart, LevelSpawnVisualsPart, LevelStart, LevelStartOrigin, LevelStartPart, LevelSurfacesPart,
  LevelTextureReference, LevelTexturesPart, LevelWeatherPart, PackedLevelDetails, PackedLevelLights,
  PackedObjectLights,
};
pub use crate::report::LevelReport;
pub use crate::spawn::{LevelSpawnObjectDetails, LevelSpawnRelease};
pub use crate::visuals::{BindPoseVisual, SpawnVisual, SpawnVisualFiles, SpawnVisualReader, SpawnVisuals};
pub use crate::weather::{
  EnvironmentCycleEntry, LevelWeatherCycle, LevelWeatherDescription, LevelWeatherSource, LevelWeatherTexture,
};
