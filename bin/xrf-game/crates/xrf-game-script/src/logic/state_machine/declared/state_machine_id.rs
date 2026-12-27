use xrf_error::XrfResult;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a state machine in the game's `StateMachineDefinitions`. The index holds only within one game, so saves and
/// digests use the name of the state machine.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StateMachineId(StateKey);

impl StateSerialize for StateMachineId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl StateMachineId {
  /// Key space under which state machines are saved.
  pub(crate) const SPACE: &'static str = "state_machines";

  /// Creates the id of the state machine `name` at `index` of its definitions.
  pub(crate) fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns the index in its definitions.
  pub(crate) fn get_index(self) -> usize {
    // A `u32` index always fits the platforms the game builds for.
    usize::try_from(self.0.get_index()).unwrap_or(usize::MAX)
  }
}
