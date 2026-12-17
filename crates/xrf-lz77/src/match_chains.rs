use std::iter;

/// The earlier positions a match may start at, linked where their next `LENGTH_MIN` bytes hash alike.
///
/// `WINDOW` is how far back a candidate may lie, a power of two of at most 65,536. `LENGTH_MIN` is the shortest match
/// the codec takes, 3 to 8 bytes: a candidate for less would only be turned down.
pub struct MatchChains<const WINDOW: usize, const LENGTH_MIN: usize = 3> {
  /// Latest position of each hash, counted from [`Self::base`]; anything below it is an earlier source's.
  heads: Box<[u32]>,
  /// How far before each position of the window the one before it in its chain lies; nought where none is in reach.
  steps: Box<[u16]>,
  /// What the current source's first position is recorded as.
  base: u32,
  /// Length of the current source.
  length: u32,
}

impl<const WINDOW: usize, const LENGTH_MIN: usize> MatchChains<WINDOW, LENGTH_MIN> {
  /// Bytes hashed together, so the shortest match the chains find.
  pub const MATCH_LENGTH_MIN: usize = LENGTH_MIN;

  const HASH_BITS: u32 = 15;

  /// Chains over no source yet; [`Self::start`] gives them one.
  pub fn new() -> Self {
    const {
      assert!(
        WINDOW.is_power_of_two() && WINDOW <= 1 << u16::BITS,
        "positions wrap by a mask, steps fit 16 bits"
      );
      assert!(
        LENGTH_MIN >= 3 && LENGTH_MIN <= size_of::<u64>(),
        "a hash reads 3 to 8 bytes"
      );
    }

    Self {
      heads: vec![0; 1 << Self::HASH_BITS].into_boxed_slice(),
      steps: vec![0; WINDOW].into_boxed_slice(),
      base: 1,
      length: 0,
    }
  }

  /// Forgets every position recorded and takes positions of `source` from here on.
  ///
  /// # Panics
  ///
  /// Panics on a source of 4 GiB or more, as positions are kept in 32 bits.
  pub fn start(&mut self, source: &[u8]) {
    let length: u32 = u32::try_from(source.len()).expect("a source's size fits 32 bits");

    // Positions go on counting from the last source's end, so its entries are told apart without clearing the table.
    self.base = self
      .base
      .checked_add(self.length)
      .filter(|base| base.checked_add(length).is_some())
      .unwrap_or_else(|| {
        self.heads.fill(0);

        1
      });
    self.length = length;
  }

  /// Records `position`, so later ones may match it. One too near the end to start a match is left out.
  #[inline]
  pub fn insert(&mut self, source: &[u8], position: usize) {
    let Some(hash) = Self::hash(source, position) else {
      return;
    };
    let recorded: u32 = self.base + position as u32;
    let step: u32 = match self.heads[hash] {
      head if head >= self.base => recorded - head,
      _ => 0,
    };

    self.steps[position & (WINDOW - 1)] = u16::try_from(step).unwrap_or(0);
    self.heads[hash] = recorded;
  }

  /// The recorded positions at most `WINDOW` before `position` whose next bytes hash as its own, newest first. Some may
  /// only share the hash, so each is still to be compared.
  #[inline]
  pub fn candidates(&self, source: &[u8], position: usize) -> impl Iterator<Item = usize> {
    let newest: Option<usize> = Self::hash(source, position)
      .and_then(|hash| self.heads[hash].checked_sub(self.base))
      .map(|start| start as usize);

    iter::successors(newest, |start| match self.steps[start & (WINDOW - 1)] {
      0 => None,
      step => start.checked_sub(usize::from(step)),
    })
    .take_while(move |start| position - start <= WINDOW)
  }

  #[inline]
  fn hash(source: &[u8], position: usize) -> Option<usize> {
    let bytes: &[u8; LENGTH_MIN] = source.get(position..)?.first_chunk()?;
    let mut key: [u8; size_of::<u64>()] = [0; _];

    key[size_of::<u64>() - LENGTH_MIN..].copy_from_slice(bytes);

    let key: u64 = u64::from_be_bytes(key);
    // Up to four bytes are their own key; what is above them is mixed in.
    let key: u32 = key as u32 ^ ((key >> u32::BITS) as u32).wrapping_mul(0x85EB_CA77);

    Some((key.wrapping_mul(0x9E37_79B1) >> (u32::BITS - Self::HASH_BITS)) as usize)
  }
}

impl<const WINDOW: usize, const LENGTH_MIN: usize> Default for MatchChains<WINDOW, LENGTH_MIN> {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::MatchChains;

  fn candidates(chains: &MatchChains<16>, source: &[u8], position: usize) -> Vec<usize> {
    chains.candidates(source, position).collect()
  }

  #[test]
  fn lists_the_positions_in_the_window_newest_first() {
    let source: &[u8] = b"abc.abc.abc.abc.abc.abc";
    let mut chains: MatchChains<16> = MatchChains::new();

    chains.start(source);

    for position in 0..20 {
      chains.insert(source, position);
    }

    assert_eq!(candidates(&chains, source, 20), [16, 12, 8, 4]);
  }

  #[test]
  fn passes_over_positions_that_agree_for_less_than_the_shortest_match() {
    let source: &[u8] = b"abcdef.abcxyz.abcdef";
    let mut three: MatchChains<16> = MatchChains::new();
    let mut six: MatchChains<16, 6> = MatchChains::new();

    three.start(source);
    six.start(source);

    for position in 0..14 {
      three.insert(source, position);
      six.insert(source, position);
    }

    assert_eq!(three.candidates(source, 14).collect::<Vec<usize>>(), [7, 0]);
    assert_eq!(six.candidates(source, 14).collect::<Vec<usize>>(), [0]);
    // Five bytes are left, too few for a match of six.
    assert_eq!(six.candidates(source, 15).count(), 0);
  }

  #[test]
  fn a_new_source_sees_nothing_of_the_one_before() {
    let mut chains: MatchChains<16> = MatchChains::new();

    chains.start(b"abcabc");
    chains.insert(b"abcabc", 0);
    chains.start(b"xyzabcabc");
    assert!(candidates(&chains, b"xyzabcabc", 3).is_empty());

    chains.insert(b"xyzabcabc", 3);
    assert_eq!(candidates(&chains, b"xyzabcabc", 6), [3]);
  }

  #[test]
  fn counting_past_32_bits_starts_over() {
    let mut chains: MatchChains<16> = MatchChains::new();

    chains.start(b"abcabc");
    chains.insert(b"abcabc", 0);
    chains.base = u32::MAX - 3;
    chains.heads.fill(chains.base);
    chains.start(b"abcabc");

    assert_eq!(chains.base, 1);
    assert!(candidates(&chains, b"abcabc", 3).is_empty());
  }

  #[test]
  fn a_position_without_three_bytes_after_it_matches_nothing() {
    let mut chains: MatchChains<16> = MatchChains::new();

    chains.start(b"aaaa");
    chains.insert(b"aaaa", 0);
    chains.insert(b"aaaa", 2);

    assert!(candidates(&chains, b"aaaa", 2).is_empty());
    assert_eq!(candidates(&chains, b"aaaa", 1), [0]);
  }
}
