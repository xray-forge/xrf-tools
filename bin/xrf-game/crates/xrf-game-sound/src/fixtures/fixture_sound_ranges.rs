use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::{XrfError, XrfResult};

use crate::range::sound_range_source::SoundRangeSource;

/// How far sounds carry by reference for a dependent crate's tests, counting every read; a sound it lacks does not
/// read.
#[derive(Default)]
pub struct FixtureSoundRanges {
  pub ranges: BTreeMap<String, f32>,
  reads: AtomicUsize,
}

impl FixtureSoundRanges {
  /// Holds each of `ranges`: a sound's reference and its range in metres.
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
