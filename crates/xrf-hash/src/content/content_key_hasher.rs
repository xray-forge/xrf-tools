use xxhash_rust::xxh3::Xxh3;

/// Computes a [`crate::ContentKey`] over content streamed in pieces.
#[derive(Clone)]
pub struct ContentKeyHasher {
  hasher: Xxh3,
}

impl ContentKeyHasher {
  /// Creates a hasher with no content.
  pub fn new() -> Self {
    Self { hasher: Xxh3::new() }
  }

  /// Adds the next piece of the content.
  pub fn update(&mut self, bytes: &[u8]) {
    self.hasher.update(bytes);
  }

  /// Returns the same key [`crate::ContentKey::of`] gives for all pieces joined.
  pub fn finalize(self) -> [u8; 16] {
    self.hasher.digest128().to_le_bytes()
  }
}

impl Default for ContentKeyHasher {
  fn default() -> Self {
    Self::new()
  }
}
