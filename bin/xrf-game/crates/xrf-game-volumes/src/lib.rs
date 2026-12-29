#![doc = include_str!("../README.md")]

pub(crate) mod definition;
pub(crate) mod level;
pub(crate) mod occupancy;
pub(crate) mod part;
pub(crate) mod shape;
pub(crate) mod system;

#[cfg(test)]
mod tests;

pub use crate::definition::volume_definition::VolumeDefinition;
pub use crate::definition::volume_shape_definition::VolumeShapeDefinition;
pub use crate::level::level_volume::LevelVolume;
pub use crate::level::level_volumes::LevelVolumes;
pub use crate::level::spawn_volumes::SpawnVolumes;
pub use crate::level::volume_index::VolumeIndex;
pub use crate::occupancy::volume_event::VolumeEvent;
pub use crate::occupancy::volume_event_kind::VolumeEventKind;
pub use crate::occupancy::volume_occupant::VolumeOccupant;
pub use crate::occupancy::volume_occupants::VolumeOccupants;
pub use crate::part::volume_part::VolumePart;
pub use crate::part::volume_part_shape::VolumePartShape;
pub use crate::shape::volume_shape::VolumeShape;
pub use crate::system::volumes::Volumes;
pub use crate::system::volumes_context::VolumesContext;
