use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// Body of a dead stalker waiting for its release (`IReleaseDescriptor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct Corpse {
  #[archived(required)]
  pub body: ObjectId,
  /// Loop tick at which the stalker died.
  pub died: u64,
}
