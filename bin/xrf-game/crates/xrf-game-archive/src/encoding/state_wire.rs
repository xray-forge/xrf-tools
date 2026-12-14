use xrf_error::{XrfError, XrfResult};

/// How a save frames a field's value, kept in the field's header so a reader that does not know the field skips it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StateWire {
  /// An integer or a flag as a varint, or a key or variant name by its name-table index.
  Varint,
  /// Four bytes: an `f32`'s bits.
  Fixed32,
  /// Eight bytes: an `f64`'s bits.
  Fixed64,
  /// A varint byte length, then that many bytes: text, bytes, a struct, a sequence or a variant.
  Delimited,
}

impl StateWire {
  /// Bits of a field header the wire takes, below the field's name index.
  pub(crate) const BITS: u32 = 2;

  pub(crate) fn get_number(self) -> u64 {
    match self {
      Self::Varint => 0,
      Self::Fixed32 => 1,
      Self::Fixed64 => 2,
      Self::Delimited => 3,
    }
  }

  /// Reads the wire a field header's low bits name.
  ///
  /// # Errors
  ///
  /// On a number no wire has.
  pub(crate) fn from_number(number: u64) -> XrfResult<Self> {
    match number {
      0 => Ok(Self::Varint),
      1 => Ok(Self::Fixed32),
      2 => Ok(Self::Fixed64),
      3 => Ok(Self::Delimited),
      other => Err(XrfError::serialization(format!(
        "A save names wire {other}, which no field has"
      ))),
    }
  }
}
