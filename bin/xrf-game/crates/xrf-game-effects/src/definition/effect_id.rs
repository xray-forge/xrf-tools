use xrf_game_objects::__private::XrfResult;
use xrf_game_objects::{Archived, StateDigest, StateHasher, StateReader, StateWriter};

/// An effect the game knows, an index into its `EffectDefinitions`. The index holds only within one game: a save names
/// the effect by its definition's key.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(u32);

impl StateDigest for EffectId {
  fn digest(&self, hasher: &mut StateHasher) {
    self.0.digest(hasher);
  }
}

impl Archived for EffectId {
  /// Writes its index in the effects' key space: the digest takes the index, a save the definition's key.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl EffectId {
  /// The key space effects are saved by.
  pub const SPACE: &'static str = "effects";

  /// The effect at `index` in its definitions.
  pub(crate) fn new(index: u32) -> Self {
    Self(index)
  }

  /// Returns its index in its definitions as stored.
  pub(crate) fn get_number(self) -> u32 {
    self.0
  }

  /// Returns its index in its definitions.
  pub fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.0).unwrap_or(usize::MAX)
  }
}
