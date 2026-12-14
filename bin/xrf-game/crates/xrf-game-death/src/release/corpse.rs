use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

/// A dead stalker's body waiting to be released, and the tick it died at (`IReleaseDescriptor`, whose death time saves
/// keep here).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct Corpse {
  #[archived(required)]
  pub body: ObjectId,
  /// The loop tick the body died at.
  pub died: u64,
}
