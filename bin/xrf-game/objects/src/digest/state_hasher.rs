use crate::digest::state_digest::StateDigest;

/// The hash a state's values are fed into for a digest: 64-bit FNV-1a over the bytes they write, the same on every
/// machine, build and run. It reads nothing of the platform: an integer is written as its little-endian bytes and a
/// length as a `u64`'s, whatever the width of `usize`, so two states that agree give the same number everywhere.
///
/// How each kind of value is written is [`StateDigest`]'s, stated there; this only folds bytes into the hash.
#[derive(Clone, Debug)]
pub struct StateHasher {
  hash: u64,
}

impl Default for StateHasher {
  /// A hasher fed nothing yet, holding FNV-1a's offset basis.
  fn default() -> Self {
    Self {
      hash: Self::OFFSET_BASIS,
    }
  }
}

impl StateHasher {
  /// FNV-1a's 64-bit offset basis, the hash of nothing.
  pub const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

  /// FNV-1a's 64-bit prime.
  const PRIME: u64 = 0x0000_0100_0000_01b3;

  /// The hash of `value` alone, fed into a new hasher.
  pub fn hash_of<T: StateDigest + ?Sized>(value: &T) -> u64 {
    let mut hasher: Self = Self::default();

    value.digest(&mut hasher);

    hasher.hash
  }

  /// The hash of everything fed so far.
  pub fn get_hash(&self) -> u64 {
    self.hash
  }

  /// Folds `bytes` in, each in turn.
  pub fn write_bytes(&mut self, bytes: &[u8]) {
    let mut hash: u64 = self.hash;

    for byte in bytes {
      hash = (hash ^ u64::from(*byte)).wrapping_mul(Self::PRIME);
    }

    self.hash = hash;
  }

  /// Writes how many bytes or items follow, as a `u64`, so the values written after it cannot be read as split
  /// elsewhere: `"ab", "c"` and `"a", "bc"` digest apart.
  pub fn write_length(&mut self, length: usize) {
    self.write_bytes(&(length as u64).to_le_bytes());
  }

  /// Writes the number an enum's implementation names for its variant, or an `Option`'s for none or some: a value the
  /// implementation writes out, never the variant's place in its declaration, so reordering variants moves no digest.
  pub fn write_tag(&mut self, tag: u8) {
    self.write_bytes(&[tag]);
  }
}
