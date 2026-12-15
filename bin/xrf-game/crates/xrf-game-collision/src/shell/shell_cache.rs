use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_job::ReadAhead;
use xrf_job::parallel::ThreadPool;
use xrf_physics::{ObstaclePart, ObstacleShape};

use crate::shell::shell_parts::ShellParts;
use crate::shell::shell_source::ShellSource;

/// The shell of every visual a prop has stood in, read through its source once, ahead on the game's pool when asked or
/// the first time one is needed, and kept for the game. A visual whose shell does not read keeps its error, said at
/// warning level as its read runs, ahead or not, so it is not read again. What it holds and counts follows from the
/// game's files and the visuals needed alone, never from a step or when a read ran, so it is never digested.
pub struct ShellCache {
  shells: ReadAhead<Result<ObstacleShape, String>>,
}

impl ShellCache {
  /// An empty cache reading shells through `source`, reading nothing ahead until given a pool.
  pub fn new(source: Arc<dyn ShellSource>) -> Self {
    Self {
      shells: ReadAhead::new(move |visual: &str| Self::read(&*source, visual)),
    }
  }

  /// The same cache reading ahead on `pool`.
  #[must_use]
  pub fn with_pool(self, pool: Arc<ThreadPool>) -> Self {
    Self {
      shells: self.shells.with_pool(pool),
    }
  }

  /// Returns the shell of `visual`, its read ahead's when that ended, else read now.
  ///
  /// # Errors
  ///
  /// Returns why the visual's shell does not read, as it was said when read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<&ObstacleShape, &str> {
    self.shells.find_or_read(visual).as_ref().map_err(String::as_str)
  }

  /// Reads every one of `visuals` not yet read, each once on the current thread pool, as a game opens with its online
  /// props known.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.shells.read_all(visuals);
  }

  /// Starts reading each of `visuals` not yet read on the cache's pool, for props soon to come online.
  pub fn read_ahead<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    self.shells.read_ahead(visuals);
  }

  /// Reads shells through `source` from here, forgetting every shell and read ahead of the source before and keeping
  /// the pool, as a new cache over `source` holds nothing.
  pub fn set_source(&mut self, source: Arc<dyn ShellSource>) {
    self.shells.set_read(move |visual: &str| Self::read(&*source, visual));
  }

  /// Forgets every shell read and every read ahead, keeping the source, as a new cache over it holds nothing.
  pub fn clear(&mut self) {
    self.shells.clear();
  }

  /// Returns how many visuals were needed, a shell or not.
  pub fn count_read(&self) -> usize {
    self.shells.len()
  }

  /// Returns how many of the visuals needed gave no shell.
  pub fn count_refused(&self) -> usize {
    self.shells.values().filter(|shell| shell.is_err()).count()
  }

  /// Reads the shell of `visual` through `source`: its bones' shapes when it has a skeleton holding any, else the box
  /// its file declares around it.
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

  /// Says once why `visual` stands as no shell, and returns it.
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
