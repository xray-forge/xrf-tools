/// Writes big-endian bit runs into a growing byte buffer.
pub(crate) struct BitWriter {
  target: Vec<u8>,
  /// Bits waiting for four full bytes, right-aligned, with the lowest `count` of them valid.
  buffer: u64,
  count: u32,
}

impl BitWriter {
  pub(crate) fn with_capacity(capacity: usize) -> Self {
    Self {
      target: Vec::with_capacity(capacity),
      buffer: 0,
      count: 0,
    }
  }

  /// Appends the low `count` bits of `value`, at most 32, most significant first. Higher bits of `value` must be zero.
  #[inline]
  pub(crate) fn write_bits(&mut self, value: u32, count: u32) {
    debug_assert!(
      count <= u32::BITS && u64::from(value) >> count == 0,
      "a run is its low bits alone"
    );

    // At most 31 bits are pending, so a full-width write still fits.
    self.buffer = (self.buffer << count) | u64::from(value);
    self.count += count;

    if self.count >= u32::BITS {
      self.count -= u32::BITS;
      self
        .target
        .extend_from_slice(&((self.buffer >> self.count) as u32).to_be_bytes());
    }
  }

  /// Flushes any partial byte and returns the stream.
  ///
  /// The last byte is padded with zero bits, as `PutFlush` in `LzHuf.cpp` pads it. A decoder stops at its output size
  /// and never reads the padding.
  pub(crate) fn finish(mut self) -> Vec<u8> {
    let pending: [u8; 4] = (((self.buffer << u32::BITS) >> self.count) as u32).to_be_bytes();

    self
      .target
      .extend_from_slice(&pending[..self.count.div_ceil(8) as usize]);

    self.target
  }
}

#[cfg(test)]
mod tests {
  use super::BitWriter;
  use crate::bits::BitReader;

  #[test]
  fn writes_bits_most_significant_first() {
    let mut writer: BitWriter = BitWriter::with_capacity(0);

    writer.write_bits(0b1, 1);
    writer.write_bits(0b011, 3);
    writer.write_bits(0b0010, 4);

    assert_eq!(writer.finish(), vec![0b1011_0010]);
  }

  #[test]
  fn pads_the_final_byte_with_zeroes() {
    let mut writer: BitWriter = BitWriter::with_capacity(0);

    writer.write_bits(0b11, 2);

    assert_eq!(writer.finish(), vec![0b1100_0000]);
  }

  #[test]
  fn round_trips_wide_runs_through_the_reader() {
    let runs: [(u32, u32); 6] = [(0x1234_5678, 32), (0b101, 3), (0, 9), (0xffff, 16), (1, 1), (0x3f, 6)];
    let mut writer: BitWriter = BitWriter::with_capacity(0);

    for (value, count) in runs {
      writer.write_bits(value, count);
    }

    let written: Vec<u8> = writer.finish();
    let mut reader: BitReader<'_> = BitReader::new(&written);

    for (value, count) in runs {
      // The reader takes at most sixteen bits, so a wide run is read in halves.
      let read: u32 = if count > 16 {
        let high: u32 = u32::from(reader.read_bits(count - 16).expect("high bits"));

        (high << 16) | u32::from(reader.read_bits(16).expect("low bits"))
      } else {
        u32::from(reader.read_bits(count).expect("bits"))
      };

      assert_eq!(read, value, "run of {count} bits");
    }
  }
}
