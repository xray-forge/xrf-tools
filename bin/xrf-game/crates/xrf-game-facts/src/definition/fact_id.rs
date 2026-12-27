use xrf_error::XrfResult;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a fact in the game's `FactDefinitions`. The index holds only within one game, so saves and digests use the
/// name of the fact.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FactId(StateKey);

impl StateSerialize for FactId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl FactId {
  /// Key space under which facts are saved.
  pub const SPACE: &'static str = "facts";

  /// Creates the id of the fact `name` at `index` of its definitions.
  pub(crate) fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns the number that conditions know the fact by, its index in its definitions.
  pub fn get_number(self) -> u32 {
    self.0.get_index()
  }

  /// Returns the index in its definitions.
  pub(crate) fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.get_number()).unwrap_or(usize::MAX)
  }
}
