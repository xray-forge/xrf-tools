use xxhash_rust::xxh3::{Xxh3, xxh3_128};

/// The XXH3-128 of content, which a cache names data derived from it by. It takes about 0.09 of
/// [`super::ContentHash`]'s time, but unlike it, content can be crafted to share a key, so a key is never trusted as proof of what it names: what a
/// cache returns under it is checked as any other read.
pub struct ContentKey;

impl ContentKey {
  /// The 16 bytes of the XXH3-128 of `bytes`, little-endian.
  pub fn of(bytes: &[u8]) -> [u8; 16] {
    xxh3_128(bytes).to_le_bytes()
  }

  /// The key of several inputs taken together, each led by its length, so no two lists of parts share a key by moving
  /// bytes from one part into the next: what data derived from all of them, a revision among them, is named by.
  pub fn of_parts(parts: &[&[u8]]) -> [u8; 16] {
    let mut hasher: Xxh3 = Xxh3::new();

    for part in parts {
      hasher.update(&(part.len() as u64).to_le_bytes());
      hasher.update(part);
    }

    hasher.digest128().to_le_bytes()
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

  #[test]
  fn keys_parts_by_where_each_ends() {
    assert_eq!(
      ContentKey::of_parts(&[b"ab", b"c"]),
      ContentKey::of_parts(&[b"ab", b"c"])
    );
    assert_ne!(
      ContentKey::of_parts(&[b"ab", b"c"]),
      ContentKey::of_parts(&[b"a", b"bc"])
    );
    assert_ne!(ContentKey::of_parts(&[b"abc"]), ContentKey::of(b"abc"));
  }
}
