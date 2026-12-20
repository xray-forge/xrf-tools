/// The CRC-32 (IEEE 802.3) of content, as the engine's formats record beside the bytes they check: an archive's
/// entries, an object's motion keys. Streamed content takes a [`crate::Crc32Hasher`].
pub struct Crc32;

impl Crc32 {
  /// The CRC-32 of `bytes`.
  pub fn of(bytes: &[u8]) -> u32 {
    crc32fast::hash(bytes)
  }
}

#[cfg(test)]
mod tests {
  use super::Crc32;
  use crate::Crc32Hasher;

  #[test]
  fn checks_content_by_its_crc32() {
    // The standard check value, the CRC-32 of "123456789".
    assert_eq!(Crc32::of(b"123456789"), 0xCBF4_3926);

    let mut streamed: Crc32Hasher = Crc32Hasher::new();

    streamed.update(b"1234");
    streamed.update(b"56789");

    assert_eq!(streamed.finalize(), 0xCBF4_3926);
  }
}
