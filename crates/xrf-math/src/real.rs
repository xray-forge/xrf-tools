use std::fmt::{Debug, Display};
use std::ops::{Add, Div, Mul, Neg, Sub};
use std::str::FromStr;

/// A float the vectors compute in: `f32`, as the engine stores and computes them, or `f64`, where a tool needs the
/// headroom. Sealed: the math assumes IEEE floats.
pub trait Real:
  Copy
  + Debug
  + Display
  + FromStr
  + PartialOrd
  + Add<Output = Self>
  + Sub<Output = Self>
  + Mul<Output = Self>
  + Div<Output = Self>
  + Neg<Output = Self>
  + sealed::Sealed
{
  const ZERO: Self;
  const ONE: Self;
  const HALF: Self;
  /// The least positive normal value, the bound `normalize_safe` divides above.
  const MIN_POSITIVE: Self;

  fn sqrt(self) -> Self;

  fn abs(self) -> Self;

  fn min(self, other: Self) -> Self;

  fn max(self, other: Self) -> Self;
}

mod sealed {
  pub trait Sealed {}

  impl Sealed for f32 {}

  impl Sealed for f64 {}
}

macro_rules! impl_real {
  ($float:ty) => {
    impl Real for $float {
      const ZERO: Self = 0.0;
      const ONE: Self = 1.0;
      const HALF: Self = 0.5;
      const MIN_POSITIVE: Self = <$float>::MIN_POSITIVE;

      #[inline]
      fn sqrt(self) -> Self {
        <$float>::sqrt(self)
      }

      #[inline]
      fn abs(self) -> Self {
        <$float>::abs(self)
      }

      #[inline]
      fn min(self, other: Self) -> Self {
        <$float>::min(self, other)
      }

      #[inline]
      fn max(self, other: Self) -> Self {
        <$float>::max(self, other)
      }
    }
  };
}

impl_real!(f32);
impl_real!(f64);
