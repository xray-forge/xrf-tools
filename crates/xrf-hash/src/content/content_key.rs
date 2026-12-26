use xxhash_rust::xxh3::xxh3_128;

use crate::content::content_key_hasher::ContentKeyHasher;

/// XXH3-128 of content, which names files, derived data and [`crate::ContentGuid`] values.
///
/// Content can be crafted to share a key, so a key never proves what it names: validate data read under a key as any
/// other read.
pub struct ContentKey;

impl ContentKey {
  /// Returns the 16 little-endian bytes of the XXH3-128 of `bytes`.
  pub fn of(bytes: &[u8]) -> [u8; 16] {
    xxh3_128(bytes).to_le_bytes()
  }

  /// Returns the key of several inputs together. Each is prefixed with its length, so moving bytes between parts
  /// changes the key.
  pub fn of_parts(parts: &[&[u8]]) -> [u8; 16] {
    let mut hasher: ContentKeyHasher = ContentKeyHasher::new();

    for part in parts {
      hasher.update(&(part.len() as u64).to_le_bytes());
      hasher.update(part);
    }

    hasher.finalize()
  }
}

#[cfg(test)]
mod tests {
  use super::ContentKey;
  use crate::content::content_key_hasher::ContentKeyHasher;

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

  #[test]
  fn keys_streamed_pieces_as_their_bytes_whole() {
    let mut hasher: ContentKeyHasher = ContentKeyHasher::new();

    hasher.update(b"ab");
    hasher.update(b"");
    hasher.update(b"c");

    assert_eq!(hasher.finalize(), ContentKey::of(b"abc"));
  }
}
