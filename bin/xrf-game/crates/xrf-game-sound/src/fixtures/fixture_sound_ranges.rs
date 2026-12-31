use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::range::sound_range_source::SoundRangeSource;

/// Fixed sound ranges for the tests of dependent crates, with a count of the reads. A missing sound does not read.
#[derive(Default)]
pub struct FixtureSoundRanges {
  definitions: BTreeMap<String, f32>,
  paths: BTreeMap<String, f32>,
  reads: AtomicUsize,
}

impl FixtureSoundRanges {
  /// Creates the source from `definitions`, each a definition's name and its range in metres.
  pub fn new<const N: usize>(definitions: [(&str, f32); N]) -> Self {
    Self {
      definitions: definitions.map(|(name, range)| (String::from(name), range)).into(),
      ..Self::default()
    }
  }

  /// Adds the recordings `paths`, each a path and its range in metres.
  #[must_use]
  pub fn with_paths<const N: usize>(mut self, paths: [(&str, f32); N]) -> Self {
    self.paths = paths.map(|(path, range)| (String::from(path), range)).into();
    self
  }

  pub fn count_reads(&self) -> usize {
    self.reads.load(Ordering::Relaxed)
  }

  fn read(&self, ranges: &BTreeMap<String, f32>, sound: &str) -> XrfResult<f32> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    ranges
      .get(sound)
      .copied()
      .ok_or_else(|| XrfError::not_found(format!("no sound '{sound}'")))
  }
}

impl SoundRangeSource for FixtureSoundRanges {
  fn read_definition_range(&self, name: &str) -> XrfResult<f32> {
    self.read(&self.definitions, name)
  }

  fn read_path_range(&self, path: &str) -> XrfResult<f32> {
    self.read(&self.paths, path)
  }
}
