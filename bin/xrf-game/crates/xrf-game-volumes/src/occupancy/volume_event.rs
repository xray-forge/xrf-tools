use xrf_game_objects::{ObjectId, PlacementKey};

use crate::occupancy::volume_event_kind::VolumeEventKind;

/// Creature entering or exiting a volume.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VolumeEvent {
  pub creature: ObjectId,
  /// Object the volume belongs to. It is released already when the volume went with its level.
  pub volume: ObjectId,
  /// Placement of that object, which names the volume.
  pub placement: PlacementKey,
  pub kind: VolumeEventKind,
}
