use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Creature inside a volume.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub struct VolumeOccupant {
  #[state(required)]
  pub creature: ObjectId,
  /// Object the volume belongs to.
  #[state(required)]
  pub volume: ObjectId,
}
