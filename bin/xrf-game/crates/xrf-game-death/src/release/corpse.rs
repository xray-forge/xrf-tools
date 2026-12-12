use xrf_game_objects::{ObjectId, StateDigest, StateHasher};

/// A dead stalker's body waiting to be released, and the tick it died at (`IReleaseDescriptor`, whose death time saves
/// keep here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corpse {
  pub body: ObjectId,
  /// The loop tick the body died at.
  pub died: u64,
}

impl StateDigest for Corpse {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { body, died } = self;

    body.digest(hasher);
    died.digest(hasher);
  }
}
