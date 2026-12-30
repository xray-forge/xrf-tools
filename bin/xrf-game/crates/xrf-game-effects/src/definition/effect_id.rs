use xrf_error::XrfResult;
use xrf_game_definition::DefinitionId;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of an effect in the game's `EffectDefinitions`. The index holds only within one game, so saves and digests use
/// the name of the effect.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(StateKey);

impl DefinitionId for EffectId {
  const SPACE: &'static str = "effects";

  fn from_key(key: StateKey) -> Self {
    Self(key)
  }

  fn get_key(self) -> StateKey {
    self.0
  }
}

impl StateSerialize for EffectId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}
