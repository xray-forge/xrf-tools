use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_job::ReadAhead;

use crate::range::sound_range_source::SoundRangeSource;

/// Cache of the distance at which creatures hear each sound, kept for the whole game.
///
/// Each sound is read once, when prefetched or first played. One that does not read keeps its error, logged once as a
/// warning, and is not read again. The content depends only on the game's files and the sounds needed, never on when a
/// read ran, so it is not digested.
pub struct SoundRangeCache {
  ranges: ReadAhead<Result<f32, String>>,
}

impl SoundRangeCache {
  /// Creates an empty cache that reads through `source`.
  pub fn new(source: Arc<dyn SoundRangeSource>) -> Self {
    Self {
      ranges: ReadAhead::new(move |reference: &str| Self::read(&*source, reference)),
    }
  }

  /// Returns the distance in metres beyond which no creature hears sound `reference`, reading it when needed.
  ///
  /// # Errors
  ///
  /// Returns the reason, logged at the read, when the sound does not read.
  pub fn find_or_read(&mut self, reference: &str) -> Result<f32, &str> {
    self
      .ranges
      .find_or_read(reference)
      .as_ref()
      .copied()
      .map_err(String::as_str)
  }

  /// Reads each of `references` that is not read yet, once, on the current thread pool.
  pub fn prefetch<'a>(&mut self, references: impl IntoIterator<Item = &'a str>) {
    self.ranges.read_all(references);
  }

  /// Removes every sound and keeps the source.
  pub fn clear(&mut self) {
    self.ranges.clear();
  }

  /// Returns the number of sounds read, including those that failed.
  pub fn count_read(&self) -> usize {
    self.ranges.len()
  }

  /// Returns the number of sounds that did not read.
  pub fn count_refused(&self) -> usize {
    self.ranges.values().filter(|range| range.is_err()).count()
  }

  /// Reads the range of sound `reference` through `source`, with one warning when it does not read.
  fn read(source: &dyn SoundRangeSource, reference: &str) -> Result<f32, String> {
    source.read_range(reference).map_err(|error| {
      let reason: String = format!("Sound '{reference}' does not read, so no creature hears it: {error}");

      log::warn!("{reason}");

      reason
    })
  }
}

impl Debug for SoundRangeCache {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("SoundRangeCache")
      .field("ranges", &self.ranges)
      .finish()
  }
}
