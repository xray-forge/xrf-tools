use crate::digest::state_digest::StateDigest;

/// State digest hash: 64-bit FNV-1a over the written bytes, identical on every machine, build and run. Encoding rules
/// belong to [`StateDigest`]; this only folds bytes.
#[derive(Clone, Debug)]
pub struct StateHasher {
  hash: u64,
}

impl Default for StateHasher {
  /// Creates an empty hasher at FNV-1a's offset basis.
  fn default() -> Self {
    Self {
      hash: Self::OFFSET_BASIS,
    }
  }
}

impl StateHasher {
  /// FNV-1a 64-bit offset basis, the hash of nothing.
  pub const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

  /// FNV-1a 64-bit prime.
  const PRIME: u64 = 0x0000_0100_0000_01b3;

  /// Returns the hash of `value` alone.
  pub fn hash_of<T: StateDigest + ?Sized>(value: &T) -> u64 {
    let mut hasher: Self = Self::default();

    value.digest(&mut hasher);

    hasher.hash
  }

  /// Returns the hash so far.
  pub fn get_hash(&self) -> u64 {
    self.hash
  }

  /// Folds in `bytes` in order.
  pub fn write_bytes(&mut self, bytes: &[u8]) {
    let mut hash: u64 = self.hash;

    for byte in bytes {
      hash = (hash ^ u64::from(*byte)).wrapping_mul(Self::PRIME);
    }

    self.hash = hash;
  }

  /// Writes a length as a `u64`, so adjacent values cannot be split differently: `"ab", "c"` and `"a", "bc"` digest
  /// apart.
  pub fn write_length(&mut self, length: usize) {
    self.write_bytes(&(length as u64).to_le_bytes());
  }

  /// Writes an explicit variant tag chosen by the implementation, never the declaration index, so reordering variants
  /// changes no digest.
  pub fn write_tag(&mut self, tag: u8) {
    self.write_bytes(&[tag]);
  }
}
