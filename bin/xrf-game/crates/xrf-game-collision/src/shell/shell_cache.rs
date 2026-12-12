use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_job::parallel::prelude::{IntoParallelIterator, ParallelIterator};
use xrf_physics::{ObstaclePart, ObstacleShape};

use crate::shell::shell_parts::ShellParts;
use crate::shell::shell_source::ShellSource;

/// The shell of every visual a prop has stood in, read through its source the first time one is asked for and kept for
/// the game. A visual whose shell does not read keeps its error, said once at warning level, so it is not read again.
/// What it holds follows from the game's files alone, never from a step, so it is never digested.
pub struct ShellCache {
  source: Arc<dyn ShellSource>,
  shells: BTreeMap<String, Result<ObstacleShape, String>>,
}

impl ShellCache {
  /// An empty cache reading shells through `source`.
  pub fn new(source: Arc<dyn ShellSource>) -> Self {
    Self {
      source,
      shells: BTreeMap::new(),
    }
  }

  /// Returns the shell of `visual`, read now when it was not yet.
  ///
  /// # Errors
  ///
  /// Returns why the visual's shell does not read, as it was said when first read.
  pub fn find_or_read(&mut self, visual: &str) -> Result<&ObstacleShape, &str> {
    if !self.shells.contains_key(visual) {
      let read: Result<ObstacleShape, String> = Self::read(&*self.source, visual);

      self.shells.insert(String::from(visual), read);
    }

    self.shells[visual].as_ref().map_err(String::as_str)
  }

  /// Reads every one of `visuals` not yet read, each once on the current thread pool, as a game opens with its online
  /// props known.
  pub fn prefetch<'a>(&mut self, visuals: impl IntoIterator<Item = &'a str>) {
    let unread: BTreeSet<&str> = visuals
      .into_iter()
      .filter(|visual| !self.shells.contains_key(*visual))
      .collect();
    let source: &dyn ShellSource = &*self.source;
    let read: Vec<(String, Result<ObstacleShape, String>)> = unread
      .into_par_iter()
      .map(|visual| (String::from(visual), Self::read(source, visual)))
      .collect();

    self.shells.extend(read);
  }

  /// Returns how many visuals were read, a shell or not.
  pub fn count_read(&self) -> usize {
    self.shells.len()
  }

  /// Returns how many of the visuals read gave no shell.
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
      .field("shells", &self.shells.len())
      .finish_non_exhaustive()
  }
}
