use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

/// Body of a dead stalker waiting for its release (`IReleaseDescriptor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct Corpse {
  #[state(required)]
  pub body: ObjectId,
  /// Loop tick at which the stalker died.
  pub died: u64,
}
