use xrf_error::XrfResult;
use xrf_game_definition::DefinitionId;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a rule in the game's `RuleDefinitions`. The index holds only within one game, so saves and digests use the
/// name of the rule.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuleId(StateKey);

impl DefinitionId for RuleId {
  const SPACE: &'static str = "rules";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}

impl StateSerialize for RuleId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl RuleId {
  /// Returns the index in its definitions, as stored.
  pub(crate) fn get_number(self) -> u32 {
    self.0.get_index()
  }

  /// Returns the index in its definitions.
  pub(crate) fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.get_number()).unwrap_or(usize::MAX)
  }
}
