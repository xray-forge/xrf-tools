use crate::encode::Lz4Match;
use crate::lz4_constants::{MATCH_LENGTH_MIN, TOKEN_LENGTH_MAX};

/// Writes literals and matches as LZ4 sequences.
pub(crate) struct SequenceWriter {
  block: Vec<u8>,
}

impl SequenceWriter {
  /// Creates a writer with room for the longest block `size` source bytes can give.
  pub(crate) fn new(size: usize) -> Self {
    Self {
      block: Vec::with_capacity(size + size / 255 + 16),
    }
  }

  /// Writes a match and the literals before it.
  pub(crate) fn write(&mut self, literals: &[u8], found: Lz4Match) {
    let length: usize = found.length - MATCH_LENGTH_MIN;

    self.write_literals(literals, length);
    self.block.extend((found.distance as u16).to_le_bytes());
    self.write_rest(length);
  }

  /// Ends the block with the literals after its last match, which may be none, and returns it.
  pub(crate) fn finish(mut self, literals: &[u8]) -> Vec<u8> {
    self.write_literals(literals, 0);

    self.block
  }

  /// Writes the token of a sequence whose match holds `length`, then its literals.
  fn write_literals(&mut self, literals: &[u8], length: usize) {
    let (high, low): (usize, usize) = (literals.len().min(TOKEN_LENGTH_MAX), length.min(TOKEN_LENGTH_MAX));

    self.block.push(((high << 4) | low) as u8);
    self.write_rest(literals.len());
    self.block.extend_from_slice(literals);
  }

  /// Writes the part of `length` that does not fit in a token, if any.
  fn write_rest(&mut self, length: usize) {
    if let Some(rest) = length.checked_sub(TOKEN_LENGTH_MAX) {
      self.block.resize(self.block.len() + rest / 255, u8::MAX);
      self.block.push((rest % 255) as u8);
    }
  }
}
