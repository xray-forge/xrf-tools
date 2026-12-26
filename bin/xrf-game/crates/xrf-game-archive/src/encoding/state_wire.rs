use xrf_error::{XrfError, XrfResult};

/// Framing of a field's value, stored in the field's header so a reader can skip an unknown field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StateWire {
  /// Varint: an integer, a flag, or the name-table index of a key.
  Varint,
  /// Four bytes: the bits of an `f32`.
  Fixed32,
  /// Eight bytes: the bits of an `f64`.
  Fixed64,
  /// Varint byte length, then that many bytes: text, bytes, a struct, a sequence or a variant.
  Delimited,
}

impl StateWire {
  /// Number of low bits in a field header that hold the framing, below the name index.
  pub(crate) const BITS: u32 = 2;

  pub(crate) fn get_number(self) -> u64 {
    match self {
      Self::Varint => 0,
      Self::Fixed32 => 1,
      Self::Fixed64 => 2,
      Self::Delimited => 3,
    }
  }

  /// Returns the framing with the number `number`, from a field header's low bits.
  ///
  /// # Errors
  ///
  /// Returns an error when no framing has that number.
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
