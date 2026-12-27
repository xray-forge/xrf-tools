use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// Creature inside a volume.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Archived)]
pub struct VolumeOccupant {
  #[archived(required)]
  pub creature: ObjectId,
  /// Object the volume belongs to.
  #[archived(required)]
  pub volume: ObjectId,
}
