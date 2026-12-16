use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_job::ReadAhead;

use crate::range::sound_range_source::SoundRangeSource;

/// How far each sound creatures may hear carries to them, read through its source once, at the game's start or the
/// first time it is made, and kept for the game: a sound reads the same on every level. One that does not read keeps
/// its error, said at warning level as its read runs, so it is not read again. What it holds and counts follows from
/// the game's files and the sounds needed alone, never from a step or when a read ran, so it is never digested.
pub struct SoundRangeCache {
  ranges: ReadAhead<Result<f32, String>>,
}

impl SoundRangeCache {
  /// An empty cache reading through `source`.
  pub fn new(source: Arc<dyn SoundRangeSource>) -> Self {
    Self {
      ranges: ReadAhead::new(move |reference: &str| Self::read(&*source, reference)),
    }
  }

  /// Returns the metres past which no creature hears sound `reference`, read now when it was not yet.
  ///
  /// # Errors
  ///
  /// Returns why the sound does not read, as it was said when read.
  pub fn find_or_read(&mut self, reference: &str) -> Result<f32, &str> {
    self
      .ranges
      .find_or_read(reference)
      .as_ref()
      .copied()
      .map_err(String::as_str)
  }

  /// Reads every one of `references` not yet read, each once on the current thread pool, as a game opens with the
  /// sounds its configs name known.
  pub fn prefetch<'a>(&mut self, references: impl IntoIterator<Item = &'a str>) {
    self.ranges.read_all(references);
  }

  /// Forgets every sound read, keeping the source, as a new cache over it holds nothing.
  pub fn clear(&mut self) {
    self.ranges.clear();
  }

  /// Returns how many sounds were needed, read or not.
  pub fn count_read(&self) -> usize {
    self.ranges.len()
  }

  /// Returns how many of the sounds needed did not read.
  pub fn count_refused(&self) -> usize {
    self.ranges.values().filter(|range| range.is_err()).count()
  }

  /// Reads how far sound `reference` carries through `source`, saying once why it does not read.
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
