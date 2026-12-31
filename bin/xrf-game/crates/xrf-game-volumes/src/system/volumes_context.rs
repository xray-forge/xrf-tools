use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::level::volume_index::VolumeIndex;
use crate::occupancy::volume_event::VolumeEvent;
use crate::occupancy::volume_occupants::VolumeOccupants;

/// State that the step of volumes reads and writes.
pub struct VolumesContext<'a> {
  pub index: &'a mut VolumeIndex,
  pub occupants: &'a mut VolumeOccupants,
  pub objects: &'a ObjectRegistry,
  /// Creatures that may be inside a volume: those online.
  pub creatures: &'a mut dyn Iterator<Item = ObjectId>,
  pub events: &'a mut Vec<VolumeEvent>,
}
