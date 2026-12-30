use std::fmt::{self, Display, Formatter};
use std::ops::{Bound, RangeBounds};

use crate::value::ltx_schema_scalar::LtxSchemaScalar;

/// Range of numbers a value takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LtxSchemaBounds {
  pub min: Bound<f64>,
  pub max: Bound<f64>,
}

impl LtxSchemaBounds {
  /// Bounds that allow every number.
  pub const UNBOUNDED: Self = Self {
    min: Bound::Unbounded,
    max: Bound::Unbounded,
  };

  /// Returns whether each bound is a number that a file can write.
  pub(crate) fn is_finite(&self) -> bool {
    [self.min, self.max].into_iter().all(|bound| match bound {
      Bound::Included(number) | Bound::Excluded(number) => number.is_finite(),
      Bound::Unbounded => true,
    })
  }

  /// Returns whether the bounds hold no value of the type `scalar`.
  pub(crate) fn is_empty_for(&self, scalar: LtxSchemaScalar) -> bool {
    let Some((least, greatest)) = scalar.get_whole_range() else {
      let is_crossed: bool = match (self.min, self.max) {
        (Bound::Included(min), Bound::Included(max)) => min > max,
        (Bound::Included(min) | Bound::Excluded(min), Bound::Included(max) | Bound::Excluded(max)) => min >= max,
        _ => false,
      };

      return is_crossed || !self.contains_any_stored();
    };
    #[expect(clippy::cast_precision_loss, reason = "every number of 32 bits is exact")]
    let (least, greatest) = (least as f64, greatest as f64);
    let first: f64 = match self.min {
      Bound::Included(min) => min.ceil().max(least),
      Bound::Excluded(min) => (min.floor() + 1.0).max(least),
      Bound::Unbounded => least,
    };
    let last: f64 = match self.max {
      Bound::Included(max) => max.floor().min(greatest),
      Bound::Excluded(max) => (max.ceil() - 1.0).min(greatest),
      Bound::Unbounded => greatest,
    };

    first > last
  }

  /// Returns whether an `f32` may be within the bounds, which could lie past its range.
  fn contains_any_stored(&self) -> bool {
    let is_low: bool = matches!(self.max, Bound::Included(max) | Bound::Excluded(max) if max < f64::from(f32::MIN));
    let is_high: bool = matches!(self.min, Bound::Included(min) | Bound::Excluded(min) if min > f64::from(f32::MAX));

    !is_low && !is_high
  }

  pub(crate) fn contains(&self, number: f64) -> bool {
    (self.min, self.max).contains(&number)
  }

  /// Returns whether the bounds hold `number` as a reader stores it. They are rounded as it is, so the `f32` nearest to
  /// 0.1 is within a bound of 0.1.
  pub(crate) fn contains_stored(&self, number: f32) -> bool {
    #[expect(clippy::cast_possible_truncation, reason = "a bound is rounded as the number was")]
    let round = |bound: Bound<f64>| -> Bound<f32> { bound.map(|bound| bound as f32) };

    (round(self.min), round(self.max)).contains(&number)
  }
}

impl Display for LtxSchemaBounds {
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
