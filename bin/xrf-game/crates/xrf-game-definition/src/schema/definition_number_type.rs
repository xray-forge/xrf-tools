use std::ops::RangeInclusive;

/// Type that stores a number, and so the range that a file may write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionNumberType {
  F32,
  U8,
  U16,
  U32,
  I8,
  I32,
}

impl DefinitionNumberType {
  /// Returns whether the number has no fraction.
  pub const fn is_whole(self) -> bool {
    self.get_whole_range().is_some()
  }

  /// Returns the whole numbers it holds; `None` for a number with a fraction.
  pub const fn get_whole_range(self) -> Option<RangeInclusive<i64>> {
    match self {
      Self::F32 => None,
      Self::U8 => Some(0..=u8::MAX as i64),
      Self::U16 => Some(0..=u16::MAX as i64),
      Self::U32 => Some(0..=u32::MAX as i64),
      Self::I8 => Some(i8::MIN as i64..=i8::MAX as i64),
      Self::I32 => Some(i32::MIN as i64..=i32::MAX as i64),
    }
  }

  /// Returns whether the number is never below 0.
  pub const fn is_unsigned(self) -> bool {
    matches!(self, Self::U8 | Self::U16 | Self::U32)
  }
}
