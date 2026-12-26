use xrf_lz77::{MatchBytes, MatchChains};

use crate::encode::{InstructionWriter, LzoMatch};
use crate::lzo_constants::FAR_DISTANCE_MAX;

/// Encodes LZO1X streams, which the engine's `rtc_decompress` reads.
///
/// It keeps its tables between sources, so reuse one encoder per worker. A stream never depends on earlier sources.
pub struct LzoEncoder {
  chains: MatchChains<{ Self::WINDOW }>,
}

impl LzoEncoder {
  /// Positions the chains keep, the next power of two above [`FAR_DISTANCE_MAX`].
  const WINDOW: usize = 1 << 16;

  /// Earlier positions compared at each position. 16 times as many shrink game data to 0.99 of the size in 2.4 times
  /// the time.
  const CANDIDATES_MAX: usize = 32;

  /// Match length taken at once, without looking for a better match at the next byte.
  const LENGTH_ENOUGH: usize = 64;

  pub fn new() -> Self {
    Self {
      chains: MatchChains::new(),
    }
  }

  /// Compresses `source` into an LZO1X stream, which is longer than `source` when nothing repeats.
  ///
  /// # Panics
  ///
  /// Panics on a source of 4 GiB or more.
  pub fn compress(&mut self, source: &[u8]) -> Vec<u8> {
    let mut writer: InstructionWriter = InstructionWriter::new(source.len());
    // Start of the literals not written yet.
    let mut pending: usize = 0;
    let mut position: usize = 0;

    self.chains.start(source);

    while position < source.len() {
      let found: Option<LzoMatch> = self.find(source, position, position - pending);

      self.chains.insert(source, position);

      let Some(mut found) = found else {
        position += 1;

        continue;
      };

      // A match one byte later may save more; the byte here is then written as a literal.
      while found.length < Self::LENGTH_ENOUGH {
        let literals: usize = position - pending;

        match self.find(source, position + 1, literals + 1) {
          Some(next) if next.get_gain(literals + 1) > found.get_gain(literals) => {
            found = next;
            position += 1;
            self.chains.insert(source, position);
          }
          _ => break,
        }
      }

      writer.write_literals(&source[pending..position]);
      writer.write_match(found, position - pending);

      for covered in position + 1..position + found.length {
        self.chains.insert(source, covered);
      }

      position += found.length;
      pending = position;
    }

    writer.write_literals(&source[pending..]);
    writer.finish()
  }

  /// Returns the match at `position` that saves the most after `literals` literals, the nearest of equal ones.
  #[inline]
  fn find(&self, source: &[u8], position: usize, literals: usize) -> Option<LzoMatch> {
    let here: &[u8] = source.get(position..)?;
    let mut best: Option<LzoMatch> = None;
    let mut best_length: usize = 0;
    let mut best_gain: usize = 0;

    for start in self.chains.candidates(source, position).take(Self::CANDIDATES_MAX) {
      let distance: usize = position - start;

      if distance > FAR_DISTANCE_MAX || best_length == here.len() {
        break;
      }

      // Further back only a longer match can save more, and it must also agree at the next byte.
      if source[start + best_length] != here[best_length] {
        continue;
      }

      let length: usize = MatchBytes::common_prefix(&source[start..], here);

      if length < MatchChains::<{ Self::WINDOW }>::MATCH_LENGTH_MIN {
        continue;
      }

      let found: LzoMatch = LzoMatch { length, distance };
      let gain: usize = found.get_gain(literals);

      if gain > best_gain {
        best = Some(found);
        best_length = length;
        best_gain = gain;
      }
    }

    best
  }
}

impl Default for LzoEncoder {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::LzoEncoder;
  use crate::decode::LzoDecoder;

  fn assert_restored(encoder: &mut LzoEncoder, source: &[u8]) -> usize {
    let stream: Vec<u8> = encoder.compress(source);
    let mut target: Vec<u8> = vec![0; source.len()];

    assert_eq!(LzoDecoder::decompress_into(&stream, &mut target).unwrap(), source.len());
    assert!(target == source, "{} bytes come back as they were", source.len());

    stream.len()
  }

  fn noise(size: usize) -> Vec<u8> {
    let mut state: u32 = 0x9e37_79b9;

    (0..size)
      .map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        state as u8
      })
      .collect()
  }

  #[test]
  fn restores_sources_of_every_small_size() {
    let mut encoder: LzoEncoder = LzoEncoder::new();
    let noise: Vec<u8> = noise(600);

    for size in 0..600 {
      assert_restored(&mut encoder, &noise[..size]);
      assert_restored(&mut encoder, &vec![b'a'; size]);
      assert_restored(&mut encoder, &b"key = value\r\n".repeat(50)[..size]);
    }
  }

  #[test]
  fn restores_matches_at_every_reach() {
    let mut encoder: LzoEncoder = LzoEncoder::new();

    // A phrase repeated after noise, at each boundary between two instructions and past the last.
    for gap in [
      1, 2, 1_020, 2_040, 2_048, 3_072, 16_384, 16_390, 32_768, 49_140, 49_151, 49_160, 70_000,
    ] {
      for length in [3, 4, 8, 9, 33, 34, 300] {
        let phrase: Vec<u8> = (0..length).map(|index| (index * 37 % 251) as u8).collect();

        assert_restored(&mut encoder, &[&phrase[..], &noise(gap), &phrase, b"end"].concat());
      }
    }
  }

  #[test]
  fn a_stream_never_depends_on_the_sources_before_it() {
    let source: Vec<u8> = b"[section]\r\nkey = value\r\n".repeat(64);
    let mut encoder: LzoEncoder = LzoEncoder::new();
    let alone: Vec<u8> = encoder.compress(&source);

    encoder.compress(&source[7..]);
    encoder.compress(&noise(100_000));

    assert_eq!(encoder.compress(&source), alone);
  }

  #[test]
  fn repeated_text_shrinks_and_noise_barely_grows() {
    let mut encoder: LzoEncoder = LzoEncoder::new();

    assert!(assert_restored(&mut encoder, &b"[section]\r\nkey = value\r\n".repeat(64)) < 60);
    assert!(assert_restored(&mut encoder, &noise(100_000)) < 100_000 + 100_000 / 255 + 16);
  }
}
