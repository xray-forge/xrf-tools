use serde::Serialize;
use xrf_game_definition::Definition;

/// Limits of a creature's memory for each sense. The oldest memory is forgotten first.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct MemoryCapacity {
  /// Most creatures whose hits are remembered.
  #[field(default = 32)]
  pub hits: u16,
  /// Most sounds remembered, over all kinds together.
  #[field(default = 32)]
  pub sounds: u16,
}

impl Default for MemoryCapacity {
  /// Creates limits high enough that steps push no shot out of memory in a fight.
  fn default() -> Self {
    Self { hits: 32, sounds: 32 }
  }
}
