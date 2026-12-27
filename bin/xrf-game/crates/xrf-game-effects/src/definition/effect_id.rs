use xrf_error::XrfResult;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of an effect in the game's `EffectDefinitions`. The index holds only within one game, so saves and digests use
/// the name of the effect.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(StateKey);

impl StateSerialize for EffectId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl EffectId {
  /// Key space under which effects are saved.
  pub const SPACE: &'static str = "effects";

  /// Creates the id of the effect `name` at `index` of its definitions.
  pub(crate) fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns the index in its definitions as stored.
  pub(crate) fn get_number(self) -> u32 {
    self.0.get_index()
  }

  /// Returns the index in its definitions.
  pub fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.get_number()).unwrap_or(usize::MAX)
  }
}
