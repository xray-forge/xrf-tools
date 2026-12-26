use std::fmt::{self, Display, Formatter};
use std::ops::{Bound, RangeBounds};

/// Range of numbers a field takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefinitionBounds {
  pub min: Bound<f64>,
  pub max: Bound<f64>,
}

impl DefinitionBounds {
  /// Bounds that allow every number.
  pub const UNBOUNDED: Self = Self {
    min: Bound::Unbounded,
    max: Bound::Unbounded,
  };

  pub(crate) fn contains(&self, number: f64) -> bool {
    (self.min, self.max).contains(&number)
  }
}

impl Display for DefinitionBounds {
  /// Writes the bounds as a phrase: `from 0 to 1`, `above 0`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    let min: Option<String> = match self.min {
      Bound::Included(min) => Some(format!("from {min}")),
      Bound::Excluded(min) => Some(format!("above {min}")),
      Bound::Unbounded => None,
    };
    let max: Option<String> = match self.max {
      Bound::Included(max) => Some(format!("to {max}")),
      Bound::Excluded(max) => Some(format!("below {max}")),
      Bound::Unbounded => None,
    };

    formatter.write_str(&min.into_iter().chain(max).collect::<Vec<String>>().join(" "))
  }
}
