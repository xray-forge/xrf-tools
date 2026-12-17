use xrf_lz77::{MatchBytes, MatchChains};

use crate::encode::SourceMatch;
use crate::lzhuf_constants::{MATCH_LENGTH_MAX, MATCH_LENGTH_THRESHOLD, RING_BUFFER_SIZE};

/// Candidates examined per position before settling for the best match found so far.
const MAX_CHAIN_DEPTH: usize = 128;

/// Finds the longest back-reference for a position, over chains of equal three-byte prefixes.
pub(crate) struct MatchFinder<'a> {
  source: &'a [u8],
  chains: MatchChains<RING_BUFFER_SIZE>,
}

impl<'a> MatchFinder<'a> {
  pub(crate) fn new(source: &'a [u8]) -> Self {
    let mut chains: MatchChains<RING_BUFFER_SIZE> = MatchChains::new();

    chains.start(source);

    Self { source, chains }
  }

  /// Record `position` so later positions can match against it.
  #[inline]
  pub(crate) fn insert(&mut self, position: usize) {
    self.chains.insert(self.source, position);
  }

  /// Find the longest codable match for `position`, or `None` when literals are the better deal.
  #[inline]
  pub(crate) fn find(&self, position: usize) -> Option<SourceMatch> {
    let limit: usize = MATCH_LENGTH_MAX.min(self.source.len() - position);
    let here: &[u8] = &self.source[position..position + limit];
    let mut best: Option<SourceMatch> = None;
    let mut best_length: usize = MATCH_LENGTH_THRESHOLD;

    for start in self.chains.candidates(self.source, position).take(MAX_CHAIN_DEPTH) {
      // `start + limit` may reach past `position`, which codes an overlapping run: the decoder produces those bytes
      // before it needs them.
      let there: &[u8] = &self.source[start..start + limit];

      // Only a longer match counts, and one is longer only if it agrees a byte further too.
      if there[best_length] != here[best_length] {
        continue;
      }

      let length: usize = MatchBytes::common_prefix(there, here);

      if length > best_length {
        best_length = length;
        best = Some(SourceMatch {
          length,
          distance: position - start - 1,
        });

        if length == limit {
          break;
        }
      }
    }

    best
  }
}

#[cfg(test)]
mod tests {
  use super::MatchFinder;
  use crate::lzhuf_constants::{MATCH_LENGTH_MAX, RING_BUFFER_SIZE};

  /// Record every position up to `position`, the way the encoder does as it advances.
  fn finder_primed_to(source: &[u8], position: usize) -> MatchFinder<'_> {
    let mut finder: MatchFinder<'_> = MatchFinder::new(source);

    for index in 0..position {
      finder.insert(index);
    }

    finder
  }

  #[test]
  fn finds_a_repeat_and_measures_the_distance_the_decoder_expects() {
    let source: &[u8] = b"abcdef__abcdef";
    let finder: MatchFinder<'_> = finder_primed_to(source, 8);
    let found = finder.find(8).expect("repeat of the opening bytes");

    assert_eq!(found.length, 6);
    // Distance 0 is the byte just produced, so a repeat eight bytes back is distance seven.
    assert_eq!(found.distance, 7);
  }

  #[test]
  fn ignores_repeats_too_short_to_code() {
    let source: &[u8] = b"ab_ab";
    let finder: MatchFinder<'_> = finder_primed_to(source, 3);

    assert!(finder.find(3).is_none(), "two bytes never beat the threshold");
  }

  #[test]
  fn codes_a_run_as_one_overlapping_match() {
    let source: Vec<u8> = vec![b'z'; 100];
    let finder: MatchFinder<'_> = finder_primed_to(&source, 1);
    let found = finder.find(1).expect("run of identical bytes");

    // The match reaches into bytes it produces itself, which is how a run costs one command.
    assert_eq!(found.distance, 0);
    assert_eq!(found.length, MATCH_LENGTH_MAX);
  }

  /// Lay out a phrase, filler, then the same phrase again, so its repeat sits at exactly `distance`.
  fn source_repeating_at_distance(distance: usize) -> Vec<u8> {
    let phrase: &[u8] = b"marker_bytes";
    let mut source: Vec<u8> = phrase.to_vec();

    source.extend(std::iter::repeat_n(b'.', distance + 1 - phrase.len()));
    source.extend_from_slice(phrase);

    source
  }

  #[test]
  fn finds_a_repeat_at_the_furthest_reachable_distance() {
    let distance: usize = RING_BUFFER_SIZE - 1;
    let source: Vec<u8> = source_repeating_at_distance(distance);
    let position: usize = distance + 1;
    let finder: MatchFinder<'_> = finder_primed_to(&source, position);
    let found = finder.find(position).expect("repeat still inside the window");

    assert_eq!(found.distance, distance);
  }

  #[test]
  fn never_reaches_past_the_window() {
    let distance: usize = RING_BUFFER_SIZE;
    let source: Vec<u8> = source_repeating_at_distance(distance);
    let position: usize = distance + 1;
    let finder: MatchFinder<'_> = finder_primed_to(&source, position);

    assert!(finder.find(position).is_none(), "one byte too far to reference");
  }

  #[test]
  fn finds_nothing_at_the_tail_of_the_source() {
    let source: &[u8] = b"aaaaaa";
    let finder: MatchFinder<'_> = finder_primed_to(source, source.len() - 1);

    assert!(finder.find(source.len() - 1).is_none(), "one byte left to code");
  }
}
