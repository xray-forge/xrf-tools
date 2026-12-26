use crate::encode::LzoMatch;
use crate::lzo_constants::{
  END_OF_STREAM, FAR_LENGTH_BITS, FAR_MARKER, LENGTH_BASE, MIDDLE_DISTANCE_MAX, MIDDLE_LENGTH_BITS, MIDDLE_MARKER,
  NEAR_DISTANCE_MAX, OPENING_RUN_BASE, OPENING_RUN_MAX, RUN_LENGTH_BASE, RUN_LENGTH_BITS, TRAILING_LITERALS_MAX,
};

/// Writes literals and matches as LZO1X instructions.
pub(crate) struct InstructionWriter {
  stream: Vec<u8>,
}

impl InstructionWriter {
  /// Creates a writer with room for the longest stream `size` source bytes can give.
  pub(crate) fn new(size: usize) -> Self {
    Self {
      stream: Vec::with_capacity(size + size / 255 + 16),
    }
  }

  /// Writes the literals before a match or the end, if any.
  pub(crate) fn write_literals(&mut self, literals: &[u8]) {
    let length: usize = literals.len();

    if length == 0 {
      return;
    }

    if self.stream.is_empty() && length <= OPENING_RUN_MAX {
      self.stream.push((length + OPENING_RUN_BASE) as u8);
    } else if length > TRAILING_LITERALS_MAX {
      self.write_length(0, length - RUN_LENGTH_BASE, RUN_LENGTH_BITS);
    } else {
      // Every match instruction keeps the count of literals after it in its second to last byte.
      let count: usize = self.stream.len() - 2;

      self.stream[count] |= length as u8;
    }

    self.stream.extend_from_slice(literals);
  }

  /// Writes a match that follows `literals` literals.
  pub(crate) fn write_match(&mut self, found: LzoMatch, literals: usize) {
    let LzoMatch { length, distance } = found;

    if found.is_near() {
      let offset: usize = distance - 1;

      self
        .stream
        .extend([(((length - 1) << 5) | ((offset & 7) << 2)) as u8, (offset >> 3) as u8]);
    } else if found.is_after_run(literals) {
      let offset: usize = distance - NEAR_DISTANCE_MAX - 1;

      self.stream.extend([((offset & 3) << 2) as u8, (offset >> 2) as u8]);
    } else if distance <= MIDDLE_DISTANCE_MAX {
      self.write_length(MIDDLE_MARKER, length - LENGTH_BASE, MIDDLE_LENGTH_BITS);
      self.write_offset(distance - 1);
    } else {
      let offset: usize = distance - MIDDLE_DISTANCE_MAX;

      self.write_length(
        FAR_MARKER | ((offset >> 11) & 8) as u8,
        length - LENGTH_BASE,
        FAR_LENGTH_BITS,
      );
      self.write_offset(offset);
    }
  }

  /// Ends the stream and returns it.
  pub(crate) fn finish(mut self) -> Vec<u8> {
    self.stream.extend(END_OF_STREAM);

    self.stream
  }

  /// Writes an instruction's first byte with `length` in it, or in the bytes after it when `length` is above `limit`.
  fn write_length(&mut self, marker: u8, length: usize, limit: usize) {
    if length <= limit {
      self.stream.push(marker | length as u8);

      return;
    }

    let rest: usize = length - limit - 1;

    self.stream.push(marker);
    self.stream.resize(self.stream.len() + rest / 255, 0);
    self.stream.push((rest % 255 + 1) as u8);
  }

  /// Writes the low 14 bits of an offset, above the two bits that count the literals to come.
  fn write_offset(&mut self, offset: usize) {
    self.stream.extend([(offset << 2) as u8, (offset >> 6) as u8]);
  }
}
