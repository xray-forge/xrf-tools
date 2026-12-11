use std::path::{Path, PathBuf};

/// One application's caches in the data directory the applications share: `cache/<application>`, each apart from the
/// others, since each prunes only its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataCache {
  /// The native game's: its renderer's pipeline cache among others.
  Game,
  /// The desktop app's.
  Editor,
}

impl DataCache {
  /// Every application's caches.
  pub const ALL: [Self; 2] = [Self::Game, Self::Editor];

  /// Directory within the data directory that every application's caches are in.
  const DIRECTORY: &'static str = "cache";

  /// Returns its directory within a data directory, such as `cache/game`.
  pub fn get_path(self) -> PathBuf {
    Path::new(Self::DIRECTORY).join(self.get_name())
  }

  /// Returns the caches that `relative`, a path within a data directory, lies in, and its path within them; `None` for
  /// a path in no application's caches.
  pub fn find(relative: &Path) -> Option<(Self, &Path)> {
    Self::ALL
      .into_iter()
      .find_map(|cache| Some((cache, relative.strip_prefix(cache.get_path()).ok()?)))
  }

  /// Returns its directory's name within [`Self::DIRECTORY`].
  fn get_name(self) -> &'static str {
    match self {
      Self::Game => "game",
      Self::Editor => "editor",
    }
  }
}
