use std::fmt::{Debug, Formatter, Result};

use crate::host::level::part::level_part::LevelPart;

/// Set of a level's parts, such as those to reload or those already finished.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub struct LevelParts {
  bits: u16,
}

impl LevelParts {
  /// Empty set.
  pub const NONE: Self = Self { bits: 0 };

  /// Returns the set with `part` added.
  pub fn with(self, part: LevelPart) -> Self {
    Self {
      bits: self.bits | part.get_bit(),
    }
  }

  /// Returns the set with `part` added when `is_in` is true.
  pub fn with_if(self, part: LevelPart, is_in: bool) -> Self {
    if is_in { self.with(part) } else { self }
  }

  pub fn contains(self, part: LevelPart) -> bool {
    self.bits & part.get_bit() != 0
  }

  /// Returns whether the set holds every one of `parts`.
  pub fn contains_all(self, parts: &[LevelPart]) -> bool {
    parts.iter().all(|part| self.contains(*part))
  }

  pub fn is_empty(self) -> bool {
    self.bits == 0
  }

  /// Returns the parts of the set, in declaration order.
  pub fn iter(self) -> impl Iterator<Item = LevelPart> {
    LevelPart::ALL.into_iter().filter(move |part| self.contains(*part))
  }
}

impl FromIterator<LevelPart> for LevelParts {
  fn from_iter<T: IntoIterator<Item = LevelPart>>(parts: T) -> Self {
    parts.into_iter().fold(Self::NONE, Self::with)
  }
}

/// Writes the names of the parts.
impl Debug for LevelParts {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    formatter
      .debug_set()
      .entries(self.iter().map(LevelPart::get_name))
      .finish()
  }
}
