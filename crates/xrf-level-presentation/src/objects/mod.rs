//! Level object model: every discrete thing placed in a level, with a stable id and kind, read once for the Outliner,
//! Inspector, map and helpers.

mod kind;
mod level_object;
mod level_object_id;
mod level_object_light;
mod level_object_sources;
mod level_object_spawn;
mod level_objects_description;
mod level_objects_description_helpers;
mod level_objects_description_placements;
mod path;
mod placement;
mod volume;

pub use kind::{
  LEVEL_OBJECT_KINDS, LEVEL_SOUND_EMITTERS_HELPER_KIND, LevelObjectGroup, LevelObjectKind, LevelObjectKindEntry,
};
pub use level_object::LevelObject;
pub use level_object_id::LevelObjectId;
pub(crate) use level_object_light::LevelObjectLight;
pub use level_object_sources::LevelObjectSources;
pub(crate) use level_object_spawn::LevelObjectSpawn;
pub use level_objects_description::LevelObjectsDescription;
pub use path::{LevelObjectPatrol, LevelObjectPatrolPoint, LevelPatrolLink};
pub use placement::{LevelObjectPlacement, LevelPlacementDetails, LevelPlacementFile, LevelSoundWindow};
pub use volume::{LevelObjectShape, LevelObjectVolume, LevelRestriction};
