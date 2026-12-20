use xxhash_rust::xxh3::xxh3_128;

/// The XXH3-128 of content, which a cache names data derived from it by. It takes about 0.09 of
/// [`super::ContentHash`]'s time, but unlike it, content can be crafted to share a key, so a key is never trusted as proof of what it names: what a
/// cache returns under it is checked as any other read.
pub struct ContentKey;

impl ContentKey {
  /// The 16 bytes of the XXH3-128 of `bytes`, little-endian.
  pub fn of(bytes: &[u8]) -> [u8; 16] {
    xxh3_128(bytes).to_le_bytes()
  }
}

#[cfg(test)]
mod tests {
  use super::ContentKey;

  #[test]
  fn keys_content_by_its_xxh3_128() {
    // The reference implementation's XXH3-128 of no bytes, 99aa06d3014798d8 6001c324468d497f.
    assert_eq!(
      ContentKey::of(b""),
      0x99aa_06d3_0147_98d8_6001_c324_468d_497f_u128.to_le_bytes()
    );
    assert_ne!(ContentKey::of(b"a"), ContentKey::of(b"b"));
  }
}
