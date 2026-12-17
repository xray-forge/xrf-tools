use xrf_lz77::{MatchBytes, MatchChains};

use crate::encode::{Lz4Match, SequenceWriter};
use crate::lz4_constants::{DISTANCE_MAX, LAST_LITERALS_MIN, LAST_MATCH_MARGIN};

/// Encodes LZ4 blocks, which any LZ4 decoder reads.
///
/// Keeps its tables between sources, so one encoder per worker serves any number of them. A source's block never
/// depends on the ones before it.
pub struct Lz4Encoder {
  chains: MatchChains<{ Self::WINDOW }, { Self::LENGTH_MIN }>,
}

impl Lz4Encoder {
  /// Positions the chains keep, the power of two above [`DISTANCE_MAX`].
  const WINDOW: usize = 1 << 16;

  /// Earlier places with the same first bytes tried at a position. 4 times as many save at most 0.002 of the source and
  /// take up to 1.6 times as long.
  const CANDIDATES_MAX: usize = 32;

  /// Shortest match worth taking, above the format's own: a shorter one saves a byte or two and costs its reader a
  /// whole sequence. Taking 4 brings a texture to 0.94 of the size and 0.55 of the reading speed.
  const LENGTH_MIN: usize = 6;

  /// A match this long is taken at once, without looking for a longer one at the next byte.
  const LENGTH_ENOUGH: usize = 64;

  pub fn new() -> Self {
    Self {
      chains: MatchChains::new(),
    }
  }

  /// Compress `source` into an LZ4 block, which is longer than it where nothing repeats.
  ///
  /// # Panics
  ///
  /// Panics on a source of 4 GiB or more.
  pub fn compress(&mut self, source: &[u8]) -> Vec<u8> {
    let mut writer: SequenceWriter = SequenceWriter::new(source.len());
    // Where the last match may start, and where the literals not written yet start.
    let end: usize = (source.len() + 1).saturating_sub(LAST_MATCH_MARGIN);
    let mut pending: usize = 0;
    let mut position: usize = 0;

    self.chains.start(source);

    while position < end {
      let found: Option<Lz4Match> = self.find(source, position);

      self.chains.insert(source, position);

      let Some(mut found) = found else {
        position += 1;

        continue;
      };

      // One byte later may start a longer match, the byte here then being written as it is.
      while found.length < Self::LENGTH_ENOUGH && position + 1 < end {
        match self.find(source, position + 1) {
          Some(next) if next.length > found.length => {
            found = next;
            position += 1;
            self.chains.insert(source, position);
          }
          _ => break,
        }
      }

      writer.write(&source[pending..position], found);

      for covered in position + 1..position + found.length {
        self.chains.insert(source, covered);
      }

      position += found.length;
      pending = position;
    }

    writer.finish(&source[pending..])
  }

  /// The longest match at `position`, the nearest of equal ones.
  #[inline]
  fn find(&self, source: &[u8], position: usize) -> Option<Lz4Match> {
    let here: &[u8] = &source[position..source.len() - LAST_LITERALS_MIN];
    let mut best: Option<Lz4Match> = None;
    let mut best_length: usize = Self::LENGTH_MIN - 1;

    for start in self.chains.candidates(source, position).take(Self::CANDIDATES_MAX) {
      let distance: usize = position - start;

      if distance > DISTANCE_MAX || best_length >= here.len() {
        break;
      }

      // A longer one agrees a byte further too.
      if source[start + best_length] != here[best_length] {
        continue;
      }

      let length: usize = MatchBytes::common_prefix(&source[start..], here);

      if length > best_length {
        best = Some(Lz4Match { length, distance });
        best_length = length;
      }
    }

    best
  }
}

impl Default for Lz4Encoder {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::Lz4Encoder;
  use crate::decode::Lz4Decoder;

  /// Bytes in which nothing repeats for long.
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

  fn assert_restores(encoder: &mut Lz4Encoder, source: &[u8]) -> usize {
    let block: Vec<u8> = encoder.compress(source);
    let mut target: Vec<u8> = vec![0; source.len()];

    assert_eq!(Lz4Decoder::decompress_into(&block, &mut target).unwrap(), source.len());
    assert_eq!(target, source);

    block.len()
  }

  /// Other decoders copy past a match's end, so they count on the bytes a block must end with.
  #[test]
  fn leaves_the_end_of_a_block_as_literals() {
    let mut encoder: Lz4Encoder = Lz4Encoder::new();

    assert_eq!(encoder.compress(b""), b"\x00");
    assert_eq!(encoder.compress(&[b'a'; 12]), b"\xc0aaaaaaaaaaaa");
    assert_eq!(encoder.compress(&[b'a'; 13]), b"\x13a\x01\x00\x50aaaaa");
    assert_eq!(encoder.compress(&[b'a'; 20]), b"\x1aa\x01\x00\x50aaaaa");
  }

  #[test]
  fn restores_what_repeats_near_far_and_never() {
    let mut encoder: Lz4Encoder = Lz4Encoder::new();
    let text: Vec<u8> = b"[wpn_ak74]\r\nclass = WP_AK74\r\n".repeat(400);
    let filler: Vec<u8> = noise(0xffff);
    let near: Vec<u8> = [&filler[..], &filler[..1_000]].concat();
    let far: Vec<u8> = [&filler[..], b"!", &filler[..1_000]].concat();

    assert!(assert_restores(&mut encoder, &text) < 150);
    assert!(assert_restores(&mut encoder, &near) < near.len() - 500);
    // One byte past what a distance can say.
    assert!(assert_restores(&mut encoder, &far) > far.len());
  }

  #[test]
  fn a_block_does_not_depend_on_the_ones_before_it() {
    let source: Vec<u8> = b"visual = dynamics\\weapons\\wpn_ak74\r\n".repeat(20);
    let expected: Vec<u8> = Lz4Encoder::new().compress(&source);
    let mut encoder: Lz4Encoder = Lz4Encoder::new();

    encoder.compress(&noise(100_000));
    encoder.compress(&source[7..]);

    assert_eq!(encoder.compress(&source), expected);
  }
}
