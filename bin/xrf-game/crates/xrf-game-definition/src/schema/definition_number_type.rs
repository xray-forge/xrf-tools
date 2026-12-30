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
    !matches!(self, Self::F32)
  }

  /// Returns whether the number is never below 0.
  pub const fn is_unsigned(self) -> bool {
    matches!(self, Self::U8 | Self::U16 | Self::U32)
  }
}
