use xrf_error::XrfResult;
use xrf_game_serialization::{StateKey, StateReader, StateSerialize, StateWriter};

/// Id of a level in the game's `WorldGraph`. The index holds only within one game, so saves and digests use the name of
/// the level.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LevelId(StateKey);

impl StateSerialize for LevelId {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key(Self::SPACE, self.0);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_key(Self::SPACE).map(Self)
  }
}

impl LevelId {
  /// Key space under which levels are saved.
  pub const SPACE: &'static str = "levels";

  /// Creates the id of the level `name` at `index` of its graph, as `WorldGraphBuilder::add_level` numbers it.
  pub fn new(index: u32, name: &str) -> Self {
    Self(StateKey::named(index, name))
  }

  /// Returns the level's position in the graph's levels.
  pub fn get_index(self) -> usize {
    self.0.get_index() as usize
  }
}
