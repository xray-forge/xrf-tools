use xrf_game_objects::{StateDigest, StateHasher};

/// An effect the game knows, an index into its `EffectDefinitions`. The index holds only within one game: a save names
/// the effect by its definition's key.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(u32);

impl StateDigest for EffectId {
  fn digest(&self, hasher: &mut StateHasher) {
    self.0.digest(hasher);
  }
}

impl EffectId {
  /// The effect at `index` in its definitions.
  pub(crate) fn new(index: u32) -> Self {
    Self(index)
  }

  /// Returns its index in its definitions.
  pub fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.0).unwrap_or(usize::MAX)
  }
}
