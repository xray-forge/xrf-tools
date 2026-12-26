use xrf_error::{XrfError, XrfResult};
use xrf_lz77::MatchBytes;

use crate::lzo_constants::{
  FAR_LENGTH_BITS, FAR_MARKER, LENGTH_BASE, MIDDLE_DISTANCE_MAX, MIDDLE_LENGTH_BITS, MIDDLE_MARKER, NEAR_DISTANCE_MAX,
  NEAR_MARKER, OPENING_RUN_BASE, RUN_LENGTH_BASE, RUN_LENGTH_BITS, TRAILING_LITERALS_MAX,
};

/// Decodes an LZO1X stream, as the engine's `rtc_decompress` does.
pub struct LzoDecoder<'a> {
  source: &'a [u8],
  /// Next byte of the source to read.
  position: usize,
  target: &'a mut [u8],
  /// Bytes of the target produced so far.
  written: usize,
}

impl<'a> LzoDecoder<'a> {
  /// Bytes copied at once for a short run of literals, whatever its length.
  const LITERAL_STEP: usize = 16;

  /// Decompresses `source` into the start of `target` and returns the number of bytes produced. Bytes of `target` past
  /// them may be overwritten.
  ///
  /// # Errors
  ///
  /// Fails when the stream ends early, goes on past its end, refers to bytes before its first, or does not fit in
  /// `target`.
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
    let mut instruction: u8 = self.read_byte()?;
    // Literals copied since the last match, where any longer run counts as four. A low first byte depends on the count.
    let mut literals: usize = 0;

    if usize::from(instruction) > OPENING_RUN_BASE {
      let length: usize = usize::from(instruction) - OPENING_RUN_BASE;

      self.copy_literals(length)?;
      literals = length.min(TRAILING_LITERALS_MAX + 1);
      instruction = self.read_byte()?;
    }

    loop {
      let first: usize = usize::from(instruction);
      let distance: usize;
      let length: usize;

      if instruction >= NEAR_MARKER {
        distance = (usize::from(self.read_byte()?) << 3) + ((first >> 2) & 7) + 1;
        length = (first >> 5) + 1;
        literals = first & TRAILING_LITERALS_MAX;
      } else if instruction >= FAR_MARKER {
        let is_middle: bool = instruction >= MIDDLE_MARKER;
        let length_bits: usize = if is_middle { MIDDLE_LENGTH_BITS } else { FAR_LENGTH_BITS };

        length = self.read_length(first & length_bits, length_bits)? + LENGTH_BASE;

        let word: usize = usize::from(u16::from_le_bytes([self.read_byte()?, self.read_byte()?]));

        literals = word & TRAILING_LITERALS_MAX;

        if is_middle {
          distance = (word >> 2) + 1;
        } else {
          let beyond: usize = ((first & 8) << 11) + (word >> 2);

          if beyond == 0 {
            return self.finish(length);
          }

          distance = MIDDLE_DISTANCE_MAX + beyond;
        }
      } else if literals == 0 {
        let run: usize = self.read_length(first, RUN_LENGTH_BITS)? + RUN_LENGTH_BASE;

        self.copy_literals(run)?;
        literals = TRAILING_LITERALS_MAX + 1;
        instruction = self.read_byte()?;

        continue;
      } else {
        // After a few literals this is two bytes from close by. After a run it is three bytes from just past the near
        // reach.
        let is_after_run: bool = literals > TRAILING_LITERALS_MAX;
        let nearest: usize = if is_after_run { NEAR_DISTANCE_MAX + 1 } else { 1 };

        distance = (usize::from(self.read_byte()?) << 2) + (first >> 2) + nearest;
        length = LENGTH_BASE + usize::from(is_after_run);
        literals = first & TRAILING_LITERALS_MAX;
      }

      self.copy_match(distance, length)?;
      self.copy_literals(literals)?;
      instruction = self.read_byte()?;
    }
  }

  /// Returns the number of bytes produced, checking that the end instruction is well formed and ends the source.
  fn finish(self, length: usize) -> XrfResult<usize> {
    if length != LENGTH_BASE + 1 {
      return Err(Self::fail("ends in a malformed instruction"));
    }

    if self.position != self.source.len() {
      return Err(Self::fail("goes on past its end"));
    }

    Ok(self.written)
  }

  #[inline]
  fn read_byte(&mut self) -> XrfResult<u8> {
    let Some(&byte) = self.source.get(self.position) else {
      return Err(Self::fail("ends early"));
    };

    self.position += 1;

    Ok(byte)
  }

  /// Returns the length `short` that an instruction holds, or reads it from the next bytes when `short` is 0: each zero
  /// byte adds 255, and the first other byte adds its value and `base`.
  #[inline]
  fn read_length(&mut self, short: usize, base: usize) -> XrfResult<usize> {
    if short != 0 {
      return Ok(short);
    }

    let mut length: usize = base;

    loop {
      match self.read_byte()? {
        0 => length = length.saturating_add(255),
        last => return Ok(length.saturating_add(usize::from(last))),
      }
    }
  }

  #[inline]
  fn copy_literals(&mut self, length: usize) -> XrfResult<()> {
    let source: &[u8] = &self.source[self.position..];
    let target: &mut [u8] = &mut self.target[self.written..];

    // Most runs are a few bytes, so copy a whole step when both sides have one; later output overwrites the rest.
    if length <= Self::LITERAL_STEP
      && let (Some(from), Some(to)) = (
        source.first_chunk::<{ LzoDecoder::LITERAL_STEP }>(),
        target.first_chunk_mut::<{ LzoDecoder::LITERAL_STEP }>(),
      )
    {
      *to = *from;
    } else {
      let Some(from) = source.get(..length) else {
        return Err(Self::fail("ends early"));
      };
      let Some(to) = target.get_mut(..length) else {
        return Err(Self::fail("holds more than its declared size"));
      };

      to.copy_from_slice(from);
    }

    self.position += length;
    self.written += length;

    Ok(())
  }

  #[inline]
  fn copy_match(&mut self, distance: usize, length: usize) -> XrfResult<()> {
    let Some(from) = self.written.checked_sub(distance) else {
      return Err(Self::fail("refers to bytes before its first"));
    };

    if length > self.target.len() - self.written {
      return Err(Self::fail("holds more than its declared size"));
    }

    MatchBytes::copy(self.target, from, self.written, length);
    self.written += length;

    Ok(())
  }

  #[cold]
  fn fail(what: &str) -> XrfError {
    XrfError::invalid(format!("LZO stream {what}"))
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;

  use super::LzoDecoder;

  fn decompress(source: &[u8], size: usize) -> XrfResult<Vec<u8>> {
    let mut target: Vec<u8> = vec![0; size];
    let written: usize = LzoDecoder::decompress_into(source, &mut target)?;

    target.truncate(written);

    Ok(target)
  }

  /// Streams are written by hand from the format, so the decoder is not checked only against this crate's encoder.
  #[test]
  fn reads_every_instruction() {
    // Four literals, then four bytes from four back with one literal after them.
    assert_eq!(
      decompress(&[21, b'a', b'b', b'c', b'd', 0x6d, 0, b'!', 0x11, 0, 0], 9).unwrap(),
      b"abcdabcd!"
    );
    // One literal, then 33 + 2 + 4 bytes at distance one, with the length continued in the next byte.
    assert_eq!(
      decompress(&[18, b'z', 0x20, 6, 0, 0, 0x11, 0, 0], 40).unwrap(),
      vec![b'z'; 40]
    );
    // Two literals, then two bytes from two back.
    assert_eq!(decompress(&[19, b'x', b'y', 0x04, 0, 0x11, 0, 0], 4).unwrap(), b"xyxy");
    // A stream that opens with a run instruction.
    assert_eq!(
      decompress(&[1, b'l', b'o', b'n', b'g', 0x11, 0, 0], 4).unwrap(),
      b"long"
    );
    assert!(decompress(&[0x11, 0, 0], 0).unwrap().is_empty());
  }

  #[test]
  fn reads_a_far_match_and_one_just_past_a_near_ones_reach() {
    let filler: Vec<u8> = (0..20_000u32).map(|index| (index * 7 + index / 251) as u8).collect();
    // The filler's length: 0, then a zero byte per 255, then the rest.
    let rest: usize = filler.len() - 18;
    let mut stream: Vec<u8> = vec![0];

    stream.extend(vec![0; (rest - 1) / 255]);
    stream.push(((rest - 1) % 255 + 1) as u8);
    stream.extend_from_slice(&filler);

    // Three bytes from 2,049 + 5 back, which an instruction below 16 means only after a run, then five from 16,384 +
    // 100.
    stream.extend([1 << 2, 1, 0x10 | 3, (100 << 2) as u8, (100 >> 6) as u8, 0x11, 0, 0]);

    let decoded: Vec<u8> = decompress(&stream, filler.len() + 8).unwrap();
    let mut expected: Vec<u8> = filler;

    for (distance, length) in [(2_054, 3), (16_484, 5)] {
      for _ in 0..length {
        expected.push(expected[expected.len() - distance]);
      }
    }

    assert_eq!(decoded, expected);
  }

  #[test]
  fn refuses_a_malformed_stream() {
    for (stream, size, reason) in [
      (&[][..], 4, "ends early"),
      (&[21, b'a', b'b'], 4, "ends early"),
      (&[21, b'a', b'b', b'c', b'd'], 4, "ends early"),
      (&[18, b'a', 0x20, 0, 0], 4, "ends early"),
      (&[18, b'a', 0x6c, 0, 0x11, 0, 0], 8, "before its first"),
      (
        &[21, b'a', b'b', b'c', b'd', 0x11, 0, 0],
        3,
        "more than its declared size",
      ),
      (
        &[18, b'a', 0x20, 200, 0, 0, 0x11, 0, 0],
        8,
        "more than its declared size",
      ),
      (&[18, b'a', 0x12, 0, 0], 8, "malformed instruction"),
      (&[18, b'a', 0x11, 0, 0, 0], 8, "past its end"),
    ] {
      let error: String = decompress(stream, size).unwrap_err().to_string();

      assert!(error.contains(reason), "{stream:?}: {error}");
    }
  }
}
