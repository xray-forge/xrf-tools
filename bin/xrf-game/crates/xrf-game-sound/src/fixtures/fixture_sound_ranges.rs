use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::range::sound_range_source::SoundRangeSource;

/// Fixed sound ranges by reference for the tests of dependent crates, with a count of the reads. A missing sound does
/// not read.
#[derive(Default)]
pub struct FixtureSoundRanges {
  pub ranges: BTreeMap<String, f32>,
  reads: AtomicUsize,
}

impl FixtureSoundRanges {
  /// Creates the source from `ranges`, each a sound's reference and its range in metres.
  pub fn new<const N: usize>(ranges: [(&str, f32); N]) -> Self {
    Self {
      ranges: ranges.map(|(reference, range)| (String::from(reference), range)).into(),
      reads: AtomicUsize::new(0),
    }
  }

  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
  }
}

impl SoundRangeSource for FixtureSoundRanges {
  fn read_range(&self, reference: &str) -> XrfResult<f32> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    self
      .ranges
      .get(reference)
      .copied()
      .ok_or_else(|| XrfError::not_found(format!("no sound '{reference}'")))
  }
}
