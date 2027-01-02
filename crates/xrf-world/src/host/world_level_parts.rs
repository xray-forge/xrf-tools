use std::fmt::{Debug, Formatter, Result};

use crate::host::world_level_part::WorldLevelPart;

/// Set of a level's parts to reload.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub struct WorldLevelParts {
  bits: u16,
}

impl WorldLevelParts {
  /// Empty set.
  pub const NONE: Self = Self { bits: 0 };

  /// Returns the set with `part` added.
  pub fn with(self, part: WorldLevelPart) -> Self {
    Self {
      bits: self.bits | part.get_bit(),
    }
  }

  pub fn contains(self, part: WorldLevelPart) -> bool {
    self.bits & part.get_bit() != 0
  }

  pub fn is_empty(self) -> bool {
    self.bits == 0
  }

  /// Returns the parts of the set, in declaration order.
  pub fn iter(self) -> impl Iterator<Item = WorldLevelPart> {
    WorldLevelPart::ALL.into_iter().filter(move |part| self.contains(*part))
  }
}

impl FromIterator<WorldLevelPart> for WorldLevelParts {
  fn from_iter<T: IntoIterator<Item = WorldLevelPart>>(parts: T) -> Self {
    parts.into_iter().fold(Self::NONE, Self::with)
  }
}

/// Writes the names of the parts.
impl Debug for WorldLevelParts {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter
      .debug_set()
      .entries(self.iter().map(WorldLevelPart::get_name))
      .finish()
  }
}
