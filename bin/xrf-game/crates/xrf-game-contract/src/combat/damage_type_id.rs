use xrf_error::XrfResult;
use xrf_game_definition::DefinitionId;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a damage type in the game's [`DamageTypes`](crate::DamageTypes). The index holds only within one game, so
/// saves and digests use the name of the type.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DamageTypeId(StateKey);

impl DefinitionId for DamageTypeId {
  const SPACE: &'static str = "damage_types";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}

impl StateSerialize for DamageTypeId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl DamageTypeId {
  /// Creates the id of the type `name` at `index` of its table.
  pub(crate) fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns the place of the type in its table, by which systems keep what they know of each type.
  pub fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.0.get_index()).unwrap_or(usize::MAX)
  }
}
