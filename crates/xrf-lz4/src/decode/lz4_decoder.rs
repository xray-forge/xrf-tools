use xrf_error::{XrfError, XrfResult};
use xrf_lz77::MatchBytes;

use crate::lz4_constants::{MATCH_LENGTH_MIN, TOKEN_LENGTH_MAX};

/// Decodes an LZ4 block.
pub struct Lz4Decoder<'a> {
  source: &'a [u8],
  /// Next byte of the source to read.
  position: usize,
  target: &'a mut [u8],
  /// Bytes of the target produced so far.
  written: usize,
}

impl<'a> Lz4Decoder<'a> {
  /// Bytes a short copy writes whatever its length; later output overwrites the rest.
  const STEP: usize = 32;

  /// Parts a match's step is copied in. A part may be no wider than the match's distance, because it reads bytes the
  /// part before it wrote.
  const HALF: usize = Self::STEP / 2;
  const QUARTER: usize = Self::STEP / 4;

  /// Decompresses `source` into the start of `target` and returns the number of bytes produced. Bytes of `target` past
  /// them may be overwritten.
  ///
  /// # Errors
  ///
  /// Fails when the block ends early, refers to bytes before its first, or does not fit in `target`.
  pub fn decompress_into(source: &'a [u8], target: &'a mut [u8]) -> XrfResult<usize> {
    Self {
      source,
      position: 0,
      target,
      written: 0,
    }
    .decode()
  }

  fn decode(mut self) -> XrfResult<usize> {
    loop {
      let token: usize = usize::from(self.read_byte()?);
      let literals: usize = self.read_length(token >> 4)?;

      if !self.copy_short_literals(literals) {
        Self::copy_literals(
          self.source.get(self.position..self.position.saturating_add(literals)),
          self.target.get_mut(self.written..self.written.saturating_add(literals)),
        )?;
      }

      self.position += literals;
      self.written += literals;

      // Only the last sequence has no match.
      if self.position == self.source.len() {
        return Ok(self.written);
      }

      let distance: usize = usize::from(self.read_distance()?);
      let length: usize = self
        .read_length(token & TOKEN_LENGTH_MAX)?
        .saturating_add(MATCH_LENGTH_MIN);

      if !self.copy_short_match(distance, length) {
        Self::copy_match(self.target, self.written, distance, length)?;
      }

      self.written += length;
    }
  }

  /// Copies literals in one or two whole steps and returns whether it did. It refuses more literals than that, and
  /// either side ending within those steps.
  #[inline]
  fn copy_short_literals(&mut self, length: usize) -> bool {
    if length <= 2 * Self::STEP
      && let Some(from) = self.source.get(self.position..)
      && let Some(to) = self.target.get_mut(self.written..)
      && let Some((first, from)) = from.split_first_chunk::<{ Lz4Decoder::STEP }>()
      && let Some((to, after)) = to.split_first_chunk_mut()
    {
      *to = *first;

      if length <= Self::STEP {
        return true;
      }

      if let Some(second) = from.first_chunk::<{ Lz4Decoder::STEP }>()
        && let Some(to) = after.first_chunk_mut()
      {
        *to = *second;

        return true;
      }
    }

    false
  }

  /// Copies a match in one whole step and returns whether it did. It refuses a longer match, one less than eight bytes
  /// back or before the first byte, and a target that ends within the step.
  #[inline]
  fn copy_short_match(&mut self, distance: usize, length: usize) -> bool {
    if length <= Self::STEP
      && let Some(from) = self.written.checked_sub(distance)
      && let Some((before, after)) = self.target.split_at_mut_checked(self.written)
      && let Some(to) = after.first_chunk_mut::<{ Lz4Decoder::STEP }>()
    {
      // The second half may read bytes the first wrote.
      if let Some(half) = before[from..].first_chunk::<{ Lz4Decoder::HALF }>() {
        to[..Self::HALF].copy_from_slice(half);
        self
          .target
          .copy_within(from + Self::HALF..from + Self::STEP, self.written + Self::HALF);

        return true;
      }

      if distance >= Self::QUARTER {
        for at in (0..Self::STEP).step_by(Self::QUARTER) {
          self
            .target
            .copy_within(from + at..from + at + Self::QUARTER, self.written + at);
        }

        return true;
      }
    }

    false
  }

  #[inline]
  fn read_byte(&mut self) -> XrfResult<u8> {
    let Some(&byte) = self.source.get(self.position) else {
      return Err(Self::fail("ends early"));
    };

    self.position += 1;

    Ok(byte)
  }

  #[inline]
  fn read_distance(&mut self) -> XrfResult<u16> {
    let Some(&bytes) = self.source.get(self.position..).and_then(<[u8]>::first_chunk) else {
      return Err(Self::fail("ends early"));
    };

    self.position += size_of::<u16>();

    Ok(u16::from_le_bytes(bytes))
  }

  /// Returns the length whose token holds `short`, adding the bytes after it when `short` is the largest value a token
  /// holds.
  #[inline]
  fn read_length(&mut self, short: usize) -> XrfResult<usize> {
    let mut length: usize = short;

    if short == TOKEN_LENGTH_MAX {
      loop {
        let more: u8 = self.read_byte()?;

        length = length.saturating_add(usize::from(more));

        if more != u8::MAX {
          break;
        }
      }
    }

    Ok(length)
  }

  /// Copies any number of literals, or fails when either side does not hold them.
  #[inline(never)]
  fn copy_literals(from: Option<&[u8]>, to: Option<&mut [u8]>) -> XrfResult<()> {
    let Some(from) = from else {
      return Err(Self::fail("ends early"));
    };
    let Some(to) = to else {
      return Err(Self::fail("holds more than its declared size"));
    };

    to.copy_from_slice(from);

    Ok(())
  }

  /// Copies a match of any length and distance to `written`.
  #[inline(never)]
  fn copy_match(target: &mut [u8], written: usize, distance: usize, length: usize) -> XrfResult<()> {
    let Some(from) = written.checked_sub(distance).filter(|_| distance > 0) else {
      return Err(Self::fail("refers to bytes before its first"));
    };

    if length > target.len() - written {
      return Err(Self::fail("holds more than its declared size"));
    }

    MatchBytes::copy(target, from, written, length);

    Ok(())
  }

  #[cold]
  #[inline(never)]
  fn fail(what: &str) -> XrfError {
    XrfError::invalid(format!("LZ4 block {what}"))
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::Lz4Decoder;

  fn decompress(source: &[u8], size: usize) -> XrfResult<Vec<u8>> {
    let mut target: Vec<u8> = vec![0; size];
    let written: usize = Lz4Decoder::decompress_into(source, &mut target)?;

    target.truncate(written);

    Ok(target)
  }

  /// Blocks are written by hand from the format, so the decoder is not checked only against this crate's encoder.
  #[test]
  fn reads_every_part_of_a_sequence() {
    assert!(decompress(&[0], 0).unwrap().is_empty());
    // Four literals, four bytes from four back, then the last five.
    assert_eq!(decompress(b"\x40abcd\x04\x00\x50vwxyz", 13).unwrap(), b"abcdabcdvwxyz");
    // No literals before the second match.
    assert_eq!(
      decompress(b"\x40abcd\x04\x00\x01\x02\x00\x50vwxyz", 18).unwrap(),
      b"abcdabcdcdcdcvwxyz"
    );
    // A match of 4 + 15 + 255 + 2 at distance one, with the length continued in two bytes.
    assert_eq!(
      decompress(b"\x1fz\x01\x00\xff\x02\x50zzzzz", 282).unwrap(),
      vec![b'z'; 282]
    );
    // Fifteen literals, whose count continues in a zero byte.
    assert_eq!(decompress(b"\xf0\x00fifteen letters", 15).unwrap(), b"fifteen letters");
  }

  /// Lengths and distances around each copy width, with and without room for a whole one.
  #[test]
  fn copies_a_match_as_one_byte_after_another() {
    for distance in [1, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 64, 65] {
      for length in [4, 8, 18, 19, 31, 32, 33, 65] {
        for last in [5, 40] {
          let literals: Vec<u8> = (0..distance as u8).collect();
          let mut expected: Vec<u8> = literals.clone();
          let mut block: Vec<u8> = vec![((distance.min(15) << 4) | (length - 4).min(15)) as u8];

          if distance >= 15 {
            block.push((distance - 15) as u8);
          }

          block.extend_from_slice(&literals);
          block.extend((distance as u16).to_le_bytes());

          if length - 4 >= 15 {
            block.push((length - 4 - 15) as u8);
          }

          for _ in 0..length {
            expected.push(expected[expected.len() - distance]);
          }

          if last < 15 {
            block.push((last << 4) as u8);
          } else {
            block.extend([0xf0, (last - 15) as u8]);
          }

          block.extend(vec![0xee; last]);
          expected.extend(vec![0xee; last]);

          assert_eq!(
            decompress(&block, expected.len()).unwrap(),
            expected,
            "distance {distance}, length {length}, {last} after it"
          );
        }
      }
    }
  }

  #[test]
  fn refuses_a_malformed_block() {
    for (block, size, reason) in [
      (&b""[..], 4, "ends early"),
      (b"\x40ab", 4, "ends early"),
      (b"\xf0", 40, "ends early"),
      (b"\xf0\xff", 400, "ends early"),
      (b"\x10a\x01", 8, "ends early"),
      (b"\x1fa\x01\x00", 40, "ends early"),
      // A block ends in literals, not in a match.
      (b"\x10a\x01\x00", 8, "ends early"),
      (b"\x10a\x00\x00\x00", 8, "before its first"),
      (b"\x10a\x02\x00\x00", 64, "before its first"),
      (b"\x40abcd", 3, "more than its declared size"),
      (b"\x10a\x01\x00\x00", 4, "more than its declared size"),
      (b"\x1fa\x01\x00\xff\xff\x00\x00", 64, "more than its declared size"),
    ] {
      let error: String = decompress(block, size).unwrap_err().to_string();

      assert!(error.contains(reason), "{block:?}: {error}");
    }
  }
}
