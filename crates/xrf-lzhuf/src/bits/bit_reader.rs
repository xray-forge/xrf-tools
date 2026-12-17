use xrf_error::{XrfError, XrfResult};

/// Bits the reader may invent past the end of the stream before it calls the stream truncated.
const PHANTOM_BIT_BUDGET: usize = 32;

/// Reads big-endian bit runs out of an in-memory LZHUF stream.
pub(crate) struct BitReader<'a> {
  source: &'a [u8],
  /// Bytes pulled into `window`, those invented past the end of `source` among them.
  position: usize,
  /// Bits pending consumption from the highest down, `count` of them counted. Those below are zero, or already the
  /// stream's next.
  window: u64,
  count: u32,
}

impl<'a> BitReader<'a> {
  /// Bits [`Self::peek`] answers at least, more than any one run of the codec.
  pub(crate) const PEEK_BITS: u32 = 56;

  pub(crate) fn new(source: &'a [u8]) -> Self {
    Self {
      source,
      position: 0,
      window: 0,
      count: 0,
    }
  }

  /// Read the next `count` bits, at most sixteen, most significant first.
  ///
  /// Returns an invalid error once the stream runs out by more than [`PHANTOM_BIT_BUDGET`].
  #[inline]
  pub(crate) fn read_bits(&mut self, count: u32) -> XrfResult<u16> {
    debug_assert!(count <= u16::BITS, "codec never reads more than sixteen bits");

    // Shifted twice, as a shift by the whole width for no bits at all would overflow.
    let value: u64 = (self.peek() >> 1) >> (u64::BITS - 1 - count);

    self.consume(count)?;

    Ok(value as u16)
  }

  /// The next [`Self::PEEK_BITS`] bits or more, from the highest down, with zeros past the stream's end.
  #[inline]
  pub(crate) fn peek(&mut self) -> u64 {
    if self.count < Self::PEEK_BITS {
      self.refill();
    }

    self.window
  }

  /// Take `count` of the bits just peeked.
  ///
  /// Returns an invalid error once the stream runs out by more than [`PHANTOM_BIT_BUDGET`].
  #[inline]
  pub(crate) fn consume(&mut self, count: u32) -> XrfResult<()> {
    debug_assert!(count <= self.count, "only peeked bits are consumed");

    self.window <<= count;
    self.count -= count;

    if self.position > self.source.len() {
      return self.ensure_in_budget();
    }

    Ok(())
  }

  #[inline]
  fn refill(&mut self) {
    if let Some(next) = self.source.get(self.position..).and_then(|rest| rest.first_chunk()) {
      // Whole bytes alone count. Bits of the next one slip in below them, the same ones it brings later.
      let bytes: u32 = (u64::BITS - 1 - self.count) / 8;

      self.window |= u64::from_be_bytes(*next) >> self.count;
      self.position += bytes as usize;
      self.count += bytes * 8;

      return;
    }

    while self.count <= u64::BITS - 8 {
      let byte: u8 = self.source.get(self.position).copied().unwrap_or(0);

      self.window |= u64::from(byte) << (u64::BITS - 8 - self.count);
      self.position += 1;
      self.count += 8;
    }
  }

  #[cold]
  fn ensure_in_budget(&self) -> XrfResult<()> {
    if self.position * 8 - self.count as usize > self.source.len() * 8 + PHANTOM_BIT_BUDGET {
      return Err(XrfError::invalid(format!(
        "LZHUF stream of {} byte(s) ended while more data was still expected",
        self.source.len()
      )));
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::{BitReader, PHANTOM_BIT_BUDGET};

  #[test]
  fn reads_bits_most_significant_first() {
    let mut reader: BitReader<'_> = BitReader::new(&[0b1011_0010, 0b0100_0001]);

    assert_eq!(reader.read_bits(1).expect("bit"), 0b1);
    assert_eq!(reader.read_bits(3).expect("bits"), 0b011);
    assert_eq!(reader.read_bits(4).expect("bits"), 0b0010);
    assert_eq!(reader.read_bits(8).expect("bits"), 0b0100_0001);
  }

  #[test]
  fn reads_runs_that_span_byte_boundaries() {
    let mut reader: BitReader<'_> = BitReader::new(&[0b1111_0000, 0b1010_1010]);

    assert_eq!(reader.read_bits(6).expect("bits"), 0b111100);
    // Two bits left in the first byte, then the whole second byte, taken most significant first.
    assert_eq!(reader.read_bits(9).expect("bits"), 0b0_0101_0101);
  }

  #[test]
  fn peeks_without_consuming_and_takes_what_it_is_told() {
    let source: Vec<u8> = (1..=40).collect();
    let mut reader: BitReader<'_> = BitReader::new(&source);
    let mut taken: usize = 0;

    // Steps of every size, so refills start at every bit of a byte.
    for step in (0..).map(|index| index % 13) {
      if taken + 64 > source.len() * 8 {
        break;
      }

      let first: usize = taken / 8;
      let expected: u128 = source[first..]
        .iter()
        .chain(&[0; 16])
        .take(16)
        .fold(0, |bits, byte| (bits << 8) | u128::from(*byte));
      let expected: u64 = ((expected << (taken % 8)) >> 64) as u64;

      assert_eq!(reader.peek() >> 8, expected >> 8, "after {taken} bits");
      reader.consume(step).expect("bits");
      taken += step as usize;
    }
  }

  #[test]
  fn zero_bit_read_yields_zero_without_consuming() {
    let mut reader: BitReader<'_> = BitReader::new(&[0b1000_0000]);

    assert_eq!(reader.read_bits(0).expect("bits"), 0);
    assert_eq!(reader.read_bits(1).expect("bit"), 1);
  }

  #[test]
  fn pads_a_short_tail_the_way_the_engine_does() {
    let mut reader: BitReader<'_> = BitReader::new(&[0b1100_0000]);

    assert_eq!(reader.read_bits(2).expect("bits"), 0b11);
    assert_eq!(reader.read_bits(16).expect("padded bits"), 0);
  }

  #[test]
  fn rejects_a_stream_that_runs_out_for_good() {
    let mut reader: BitReader<'_> = BitReader::new(&[]);

    for _ in 0..(PHANTOM_BIT_BUDGET / 8) {
      assert_eq!(reader.read_bits(8).expect("padded bits"), 0);
    }

    assert!(reader.read_bits(8).is_err(), "budget exhausted");
  }
}
