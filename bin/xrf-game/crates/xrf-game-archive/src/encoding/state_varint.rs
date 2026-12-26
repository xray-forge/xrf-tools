use xrf_error::{XrfError, XrfResult};

/// LEB128 varints of a save's counts, integers and indexes: seven bits a byte, low first, the top bit set on all but
/// the last.
///
/// Signed values are zigzagged first, so small negatives stay short.
pub(crate) struct StateVarint;

impl StateVarint {
  /// Most bytes a `u64` takes.
  const MAX_BYTES: usize = 10;

  pub(crate) fn write(bytes: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
      bytes.push((value as u8) | 0x80);
      value >>= 7;
    }

    bytes.push(value as u8);
  }

  pub(crate) fn zigzag(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)).cast_unsigned()
  }

  pub(crate) fn unzigzag(value: u64) -> i64 {
    (value >> 1).cast_signed() ^ -((value & 1).cast_signed())
  }

  /// Reads the varint at `bytes[*position..]` and moves `position` past it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes end inside the varint or it exceeds a `u64`.
  pub(crate) fn read(bytes: &[u8], position: &mut usize) -> XrfResult<u64> {
    let mut value: u64 = 0;

    for byte_index in 0..Self::MAX_BYTES {
      let Some(&byte) = bytes.get(*position) else {
        return Err(XrfError::serialization("A save ends inside a varint"));
      };

      *position += 1;

      let low: u64 = u64::from(byte & 0x7f);

      // The tenth byte holds only the top bit of a `u64`.
      if byte_index == Self::MAX_BYTES - 1 && low > 1 {
        break;
      }

      value |= low << (7 * byte_index);

      if byte & 0x80 == 0 {
        return Ok(value);
      }
    }

    Err(XrfError::serialization("A save's varint runs past 64 bits"))
  }
}
