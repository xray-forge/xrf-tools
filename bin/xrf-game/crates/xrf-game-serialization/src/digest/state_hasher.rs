use crate::digest::digest_writer::DigestWriter;
use crate::serialize::state_serialize::StateSerialize;

/// Hash of the state digest, the same on every machine, build and run. [`DigestWriter`] fixes the encoding of values.
///
/// Bytes are taken as little-endian words of eight, so the hash depends on the byte stream alone, not on how it was
/// split into writes. Each word is folded with one 64 by 64 to 128-bit multiply whose halves are XORed. The result also
/// folds the unfinished word, zero-padded, and the byte count, so trailing zeros count.
#[derive(Clone, Debug)]
pub struct StateHasher {
  /// Hash of every whole word so far.
  hash: u64,
  /// Unfinished word: its first `pending` bytes are written, the rest are zero.
  word: u64,
  /// Number of bytes written in `word`, below eight.
  pending: u32,
  /// Number of bytes written in total.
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
  /// Initial hash, and the operand of the last mix.
  const SEED: u64 = 0xa076_1d64_78bd_642f;

  /// Odd multiplier for each word, with its bits spread over both halves.
  const MULTIPLIER: u64 = 0xe703_7ed1_a0b4_28db;

  /// Returns the hash of `value` alone.
  pub fn hash_of<T: StateSerialize>(value: &T) -> u64 {
    let mut hasher: Self = Self::default();

    hasher.write_value(value);

    hasher.get_hash()
  }

  /// Writes `value` in its digest encoding.
  pub fn write_value<T: StateSerialize>(&mut self, value: &T) {
    value.write(&mut DigestWriter::new(self));
  }

  /// Returns the hash of the bytes so far. More can be written afterwards.
  pub fn get_hash(&self) -> u64 {
    let hash: u64 = if self.pending > 0 {
      Self::fold(self.hash, self.word)
    } else {
      self.hash
    };

    Self::fold(Self::fold(hash, self.length), Self::SEED)
  }

  /// Writes `bytes` in order. It is inlined so values of fixed size resolve to the short path at compile time.
  #[inline]
  pub fn write_bytes(&mut self, bytes: &[u8]) {
    self.length = self.length.wrapping_add(bytes.len() as u64);

    let (words, rest): (&[[u8; 8]], &[u8]) = bytes.as_chunks::<8>();

    for word in words {
      self.absorb(u64::from_le_bytes(*word), 8);
    }

    self.absorb(Self::load(rest), rest.len() as u32);
  }

  /// Writes a length as a `u64`, so `"ab", "c"` and `"a", "bc"` have different digests.
  pub fn write_length(&mut self, length: usize) {
    self.write_bytes(&(length as u64).to_le_bytes());
  }

  /// Writes a variant's tag, an explicit number that stays the same when variants are reordered.
  pub fn write_tag(&mut self, tag: u8) {
    self.write_bytes(&[tag]);
  }

  /// Appends the `count` bytes in `value`, little-endian, to the unfinished word, and folds the word once it is full.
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

  /// Returns up to eight bytes as a little-endian word, zero above them, without a copy of variable length.
  ///
  /// Four bytes or more are two four-byte reads that may overlap. Fewer are the first, middle and last byte, which
  /// cover them all.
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

  /// Folds `word` into `hash`: multiplies their XOR by the multiplier and XORs the halves of the product.
  #[inline]
  fn fold(hash: u64, word: u64) -> u64 {
    let product: u128 = u128::from(hash ^ word) * u128::from(Self::MULTIPLIER);

    (product as u64) ^ ((product >> 64) as u64)
  }
}
