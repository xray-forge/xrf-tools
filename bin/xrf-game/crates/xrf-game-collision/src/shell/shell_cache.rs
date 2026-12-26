use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_job::ReadAhead;
use xrf_job::parallel::ThreadPool;
use xrf_physics::{ObstaclePart, ObstacleShape};

use crate::shell::shell_parts::ShellParts;
use crate::shell::shell_source::ShellSource;

/// Shell of every visual a prop has used, read once through a source and kept for the game.
///
/// A shell is read ahead on the game's pool or when first needed. A visual that fails to read keeps its error, logged
/// once as a warning, and is not read again. The contents depend only on the game's files and the visuals needed, so
/// they are never digested.
pub struct ShellCache {
  shells: ReadAhead<Result<ObstacleShape, String>>,
}

impl ShellCache {
  /// Creates an empty cache that reads through `source`, and reads nothing ahead until it has a pool.
  pub fn new(source: Arc<dyn ShellSource>) -> Self {
    Self {
      shells: ReadAhead::new(move |visual: &str| Self::read(&*source, visual)),
    }
  }

  /// Returns the cache reading ahead on `pool`.
  #[must_use]
  pub fn with_pool(self, pool: Arc<ThreadPool>) -> Self {
    Self {
      shells: self.shells.with_pool(pool),
    }
  }

  /// Returns the shell of `visual`, reading it now unless it was read before or ahead.
  ///
  /// # Errors
  ///
  /// Returns the logged reason when the visual has no shell.
  pub fn find_or_read(&mut self, visual: &str) -> Result<&ObstacleShape, &str> {
    self.shells.find_or_read(visual).as_ref().map_err(String::as_str)
  }

  /// Reads each of `visuals` not yet read, once, on the current thread pool.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.shells.read_all(visuals);
  }

  /// Starts reading each of `visuals` not yet read on the cache's pool, for props about to come online.
  pub fn read_ahead<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.shells.read_ahead(visuals);
  }

  /// Replaces the source, dropping every shell and pending read of the old one and keeping the pool.
  pub fn set_source(&mut self, source: Arc<dyn ShellSource>) {
    self.shells.set_read(move |visual: &str| Self::read(&*source, visual));
  }

  /// Drops every shell and pending read, keeping the source.
  pub fn clear(&mut self) {
    self.shells.clear();
  }

  /// Returns the number of visuals needed so far, with or without a shell.
  pub fn count_read(&self) -> usize {
    self.shells.len()
  }

  /// Returns the number of needed visuals without a shell.
  pub fn count_refused(&self) -> usize {
    self.shells.values().filter(|shell| shell.is_err()).count()
  }

  /// Reads the shell of `visual`: the shapes of its bones when its skeleton has any, else the box its file declares.
  fn read(source: &dyn ShellSource, visual: &str) -> Result<ObstacleShape, String> {
    let bones: Vec<ObstaclePart> = source
      .read_skeleton(visual)
      .map(|skeleton| ShellParts::of_skeleton(&skeleton))
      .unwrap_or_default();
    let parts: Vec<ObstaclePart> = if bones.is_empty() {
      vec![ShellParts::of_bounds(
        &source
          .read_bounds(visual)
          .map_err(|error| Self::refuse(visual, &error))?,
      )]
    } else {
      bones
    };

    ObstacleShape::new(&parts).map_err(|error| Self::refuse(visual, &error))
  }

  /// Logs why `visual` has no shell and returns the message.
  fn refuse(visual: &str, error: &dyn fmt::Display) -> String {
    let reason: String = format!("Visual '{visual}' has no shell, so props wearing it are passed through: {error}");

    log::warn!("{reason}");

    reason
  }
}

impl Debug for ShellCache {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ShellCache")
      .field("shells", &self.shells)
      .finish()
  }
}
