use crate::archived::archived::Archived;
use crate::digest::digest_writer::DigestWriter;

/// State digest hash, identical on every machine, build and run. Encoding rules belong to [`DigestWriter`]; this only
/// folds bytes.
///
/// Bytes are taken eight at a time as little-endian words, whatever writes they arrive in, so the hash is of the byte
/// stream alone. Each word is folded with one 64 by 64 to 128-bit multiply whose halves are XORed together. The hash
/// read out folds the unfinished word zero-padded, then the count of bytes written, so a trailing zero is not lost, and
/// mixes once more.
#[derive(Clone, Debug)]
pub struct StateHasher {
  /// Hash of every whole word so far.
  hash: u64,
  /// The unfinished word, its first `pending` bytes written and the rest zero.
  word: u64,
  /// How many bytes of `word` are written, below eight.
  pending: u32,
  /// Bytes written in all.
  length: u64,
}

impl Default for StateHasher {
  /// Creates an empty hasher.
  fn default() -> Self {
    Self {
      hash: Self::SEED,
      word: 0,
      pending: 0,
      length: 0,
    }
  }
}

impl StateHasher {
  /// Starting hash, before any word, and the last mix's operand.
  const SEED: u64 = 0xa076_1d64_78bd_642f;

  /// Multiplier each word is folded with: odd, with its bits spread over both halves.
  const MULTIPLIER: u64 = 0xe703_7ed1_a0b4_28db;

  /// Returns the hash of `value` alone.
  pub fn hash_of<T: Archived>(value: &T) -> u64 {
    let mut hasher: Self = Self::default();

    hasher.write_value(value);

    hasher.get_hash()
  }

  /// Feeds `value` in, written as its digest: what it saves, in order, names and shape left out.
  pub fn write_value<T: Archived>(&mut self, value: &T) {
    value.write(&mut DigestWriter::new(self));
  }

  /// Returns the hash of the bytes so far; writing may go on after.
  pub fn get_hash(&self) -> u64 {
    let hash: u64 = if self.pending > 0 {
      Self::fold(self.hash, self.word)
    } else {
      self.hash
    };

    Self::fold(Self::fold(hash, self.length), Self::SEED)
  }

  /// Folds in `bytes` in order. Inlined, so a value's fixed-size bytes take the short path at compile time.
  #[inline]
  pub fn write_bytes(&mut self, bytes: &[u8]) {
    self.length = self.length.wrapping_add(bytes.len() as u64);

    let (words, rest): (&[[u8; 8]], &[u8]) = bytes.as_chunks::<8>();

    for word in words {
      self.absorb(u64::from_le_bytes(*word), 8);
    }

    self.absorb(Self::load(rest), rest.len() as u32);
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

  /// Appends `count` bytes, held little-endian in `value`, to the unfinished word, folding it once it is whole.
  #[inline]
  fn absorb(&mut self, value: u64, count: u32) {
    let joined: u128 = u128::from(self.word) | (u128::from(value) << (self.pending * 8));
    let filled: u32 = self.pending + count;

    if filled >= 8 {
      self.hash = Self::fold(self.hash, joined as u64);
      self.word = (joined >> 64) as u64;
      self.pending = filled - 8;
    } else {
      self.word = joined as u64;
      self.pending = filled;
    }
  }

  /// Returns up to eight bytes as a little-endian word, zero above them, without a copy of variable length: from four
  /// bytes on, two four-byte reads that may overlap; below, the first, middle and last byte, which cover them all.
  #[inline]
  fn load(bytes: &[u8]) -> u64 {
    let count: usize = bytes.len();

    if count >= 4 {
      let low: u64 = u64::from(u32::from_le_bytes(bytes[..4].try_into().expect("four bytes")));
      let high: u64 = u64::from(u32::from_le_bytes(bytes[count - 4..].try_into().expect("four bytes")));

      low | (high << ((count - 4) * 8))
    } else if count > 0 {
      u64::from(bytes[0])
        | (u64::from(bytes[count / 2]) << (count / 2 * 8))
        | (u64::from(bytes[count - 1]) << ((count - 1) * 8))
    } else {
      0
    }
  }

  /// Folds `word` into `hash`: their XOR times the multiplier, the product's halves XORed.
  #[inline]
  fn fold(hash: u64, word: u64) -> u64 {
    let product: u128 = u128::from(hash ^ word) * u128::from(Self::MULTIPLIER);

    (product as u64) ^ ((product >> 64) as u64)
  }
}
