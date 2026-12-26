use serde::Serialize;
use xrf_game_definition::Definition;

/// How much a creature remembers by each sense, the oldest forgotten first.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct MemoryCapacity {
  /// The most creatures whose hits it remembers.
  #[field(default = 32)]
  pub hits: u16,
  /// The most sounds it remembers, of every kind together.
  #[field(default = 32)]
  pub sounds: u16,
}

impl Default for MemoryCapacity {
  /// Enough that a step pushes no shot out of a fight.
  fn default() -> Self {
    Self { hits: 32, sounds: 32 }
  }
}
