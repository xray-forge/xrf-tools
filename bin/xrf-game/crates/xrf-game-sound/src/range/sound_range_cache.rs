use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_contract::SoundReference;
use xrf_job::ReadAhead;

use crate::range::sound_range_source::SoundRangeSource;

/// Cache of the distance at which creatures hear each sound, kept for the whole game.
///
/// Each sound is read once, when prefetched or first played. One that does not read keeps its error, logged once as a
/// warning, and is not read again. The content depends only on the game's files and the sounds needed, never on when a
/// read ran, so it is not digested.
pub struct SoundRangeCache {
  /// Ranges of sound definitions, by name.
  definitions: ReadAhead<Result<f32, String>>,
  /// Ranges of recordings, by path.
  paths: ReadAhead<Result<f32, String>>,
}

impl SoundRangeCache {
  /// Creates an empty cache that reads through `source`.
  pub fn new(source: Arc<dyn SoundRangeSource>) -> Self {
    let paths: Arc<dyn SoundRangeSource> = Arc::clone(&source);

    Self {
      definitions: ReadAhead::new(move |name: &str| Self::note_failure(name, source.read_definition_range(name))),
      paths: ReadAhead::new(move |path: &str| Self::note_failure(path, paths.read_path_range(path))),
    }
  }

  /// Returns the distance in metres beyond which no creature hears the sound `reference`, reading it when needed.
  ///
  /// # Errors
  ///
  /// Returns the reason, logged at the read, when the sound does not read.
  pub fn find_or_read(&mut self, reference: &SoundReference) -> Result<f32, &str> {
    match reference {
      SoundReference::Definition(name) => self.definitions.find_or_read(name),
      SoundReference::Path(path) => self.paths.find_or_read(path),
    }
    .as_ref()
    .copied()
    .map_err(String::as_str)
  }

  /// Reads the sound definitions `names` and the recordings at `paths` that are not read yet, each once, on the current
  /// thread pool.
  pub fn prefetch<'a>(&mut self, names: impl IntoIterator<Item = &'a str>, paths: impl IntoIterator<Item = &'a str>) {
    self.definitions.read_all(names);
    self.paths.read_all(paths);
  }

  /// Removes every sound and keeps the source.
  pub fn clear(&mut self) {
    self.definitions.clear();
    self.paths.clear();
  }

  /// Returns the number of sounds read, including those that failed.
  pub fn count_read(&self) -> usize {
    self.definitions.len() + self.paths.len()
  }

  /// Returns the number of sounds that did not read.
  pub fn count_refused(&self) -> usize {
    self
      .definitions
      .values()
      .chain(self.paths.values())
      .filter(|range| range.is_err())
      .count()
  }

  /// Returns the `range` read of `sound`, with one warning when it did not read.
  fn note_failure(sound: &str, range: XrfResult<f32>) -> Result<f32, String> {
    range.map_err(|error| {
      let reason: String = format!("Sound '{sound}' does not read, so no creature hears it: {error}");

      log::warn!("{reason}");

      reason
    })
  }
}

impl Debug for SoundRangeCache {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("SoundRangeCache")
      .field("definitions", &self.definitions)
      .field("paths", &self.paths)
      .finish()
  }
}
