#![doc = include_str!("../README.md")]

pub(crate) mod helpers;
pub(crate) mod objects;
pub(crate) mod parts;
pub(crate) mod render;
pub(crate) mod report;
pub(crate) mod sound;
pub(crate) mod spawn;
#[cfg(test)]
mod tests;
pub(crate) mod weather;

pub use crate::helpers::{HelperColor, HelperLinkLines};
pub use crate::objects::{
  LEVEL_OBJECT_KINDS, LEVEL_SOUND_EMITTERS_HELPER_KIND, LevelObject, LevelObjectGroup, LevelObjectId, LevelObjectKind,
  LevelObjectKindEntry, LevelObjectPatrol, LevelObjectPatrolPoint, LevelObjectPlacement, LevelObjectShape,
  LevelObjectSources, LevelObjectVolume, LevelObjectsDescription, LevelPatrolLink, LevelPlacementDetails,
  LevelPlacementFile, LevelRestriction, LevelSoundWindow,
};
pub use crate::parts::{
  LevelAiMapPart, LevelHemiPart, LevelParticlesPart, LevelSpawnObjectHemi, NamedSpawnVisual, PackedLevelParticles,
};
pub use crate::render::{
  LevelAudio, LevelParticleCollider, LevelRenderParts, LevelRenderSource, convert_texture_reference,
};
pub use crate::report::LevelPresentationReport;
pub use crate::sound::{LevelSoundReport, SequenceSoundFrame, SequenceSoundTee};
pub use crate::spawn::LevelSpawnCategory;
