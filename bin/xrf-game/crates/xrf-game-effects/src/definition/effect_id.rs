use xrf_error::XrfResult;
use xrf_game_archive::{Archived, StateKey, StateReader, StateWriter};

/// An effect the game knows, an entry of its `EffectDefinitions`. Its index holds only within one game: a save names
/// the effect by its definition's name, and the digest takes that name too.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(StateKey);

impl Archived for EffectId {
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

  /// The effect `name` at `index` in its definitions.
  pub(crate) fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns its index in its definitions as stored.
  pub(crate) fn get_number(self) -> u32 {
    self.0.get_index()
  }

  /// Returns its index in its definitions.
  pub fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.get_number()).unwrap_or(usize::MAX)
  }
}
