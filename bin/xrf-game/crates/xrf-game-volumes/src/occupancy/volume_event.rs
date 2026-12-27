use xrf_game_objects::ObjectId;

use crate::occupancy::volume_event_kind::VolumeEventKind;

/// Creature entering or exiting a volume.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VolumeEvent {
  pub creature: ObjectId,
  /// Object the volume belongs to.
  pub volume: ObjectId,
  pub kind: VolumeEventKind,
}
