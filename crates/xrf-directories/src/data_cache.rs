use std::path::{Path, PathBuf};

/// Caches of one application, `cache/<application>` in the shared data directory. They are separate because each
/// application prunes only its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCache {
  /// Caches of the native game, such as its renderer's pipeline cache.
  Game,
  /// Caches of the desktop app.
  Editor,
}

impl DataCache {
  /// Every application's caches.
  pub const ALL: [Self; 2] = [Self::Game, Self::Editor];

  /// Parent of every application's caches within the data directory.
  const DIRECTORY: &'static str = "cache";

  /// Returns the directory within a data directory, such as `cache/game`.
  pub fn get_path(self) -> PathBuf {
    Path::new(Self::DIRECTORY).join(self.get_name())
  }

  /// Finds the caches holding `relative`, a path within a data directory, and the path within them.
  pub fn find(relative: &Path) -> Option<(Self, &Path)> {
    Self::ALL
      .into_iter()
      .find_map(|cache| Some((cache, relative.strip_prefix(cache.get_path()).ok()?)))
  }

  /// Returns the directory's name within [`Self::DIRECTORY`].
  fn get_name(self) -> &'static str {
    match self {
      Self::Game => "game",
      Self::Editor => "editor",
    }
  }
}
