use xrf_game_objects::{ObjectId, PlacementKey};
use xrf_game_serialization::StateSerialize;

/// Creature inside a volume.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub struct VolumeOccupant {
  #[state(required)]
  pub creature: ObjectId,
  /// Object the volume belongs to.
  #[state(required)]
  pub volume: ObjectId,
  /// Placement of that object, which names the volume even once the object is released.
  #[state(required)]
  pub placement: PlacementKey,
}
