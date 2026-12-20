use std::fmt::{Display, Formatter, Result};

/// A digest written as lowercase hexadecimal digits, two to a byte, as a cache entry, a record or a log names it by:
/// `format!("{}.bin", DigestHex(&ContentKey::of(bytes)))`.
pub struct DigestHex<'a>(pub &'a [u8]);

impl Display for DigestHex<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
    self.0.iter().try_for_each(|byte| write!(formatter, "{byte:02x}"))
  }
}

#[cfg(test)]
mod tests {
  use super::DigestHex;

  #[test]
  fn writes_each_byte_as_two_lowercase_digits() {
    assert_eq!(DigestHex(&[0x00, 0x0f, 0xab, 0xff]).to_string(), "000fabff");
    assert_eq!(DigestHex(&[]).to_string(), "");
  }
}
