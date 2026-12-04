use xrf_game_objects::{StateDigest, StateHasher};

/// Step sound an object played last, which its next step on the same material never repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LastStepSound {
  pub material: u16,
  /// Index into the material's step sounds.
  pub sound: usize,
}

impl StateDigest for LastStepSound {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { material, sound } = self;

    material.digest(hasher);
    sound.digest(hasher);
  }
}
