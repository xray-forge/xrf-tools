use xxhash_rust::xxh3::Xxh3;

/// The [`super::ContentKey`] of content streamed in pieces, as [`crate::Crc32Hasher`] streams a CRC-32: the pieces
/// taken together key as their bytes laid end to end do whole, so content built piece by piece needs no buffer of its
/// own.
#[derive(Clone)]
pub struct ContentKeyHasher {
  hasher: Xxh3,
}

impl ContentKeyHasher {
  /// A hasher of no content yet.
  pub fn new() -> Self {
    Self { hasher: Xxh3::new() }
  }

  /// Takes the next piece of the content.
  pub fn update(&mut self, bytes: &[u8]) {
    self.hasher.update(bytes);
  }

  /// The key of every piece taken, as [`super::ContentKey::of`] gives it.
  pub fn finalize(self) -> [u8; 16] {
    self.hasher.digest128().to_le_bytes()
  }
}

impl Default for ContentKeyHasher {
  fn default() -> Self {
    Self::new()
  }
}
