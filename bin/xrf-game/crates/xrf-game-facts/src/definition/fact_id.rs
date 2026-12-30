use xrf_error::XrfResult;
use xrf_game_definition::DefinitionId;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a fact in the game's `FactDefinitions`. The index holds only within one game, so saves and digests use the
/// name of the fact.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FactId(StateKey);

impl DefinitionId for FactId {
  const SPACE: &'static str = "facts";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}

impl StateSerialize for FactId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl FactId {
  /// Returns the number that conditions know the fact by, its index in its definitions.
  pub fn get_number(self) -> u32 {
    self.0.get_index()
  }
}
