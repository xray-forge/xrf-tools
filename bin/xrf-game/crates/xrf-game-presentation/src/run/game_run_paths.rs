use std::path::PathBuf;

/// Files and directories of a run; each is `None` where the run has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameRunPaths {
  /// Root of the game tree.
  pub tree: Option<PathBuf>,
  /// Log file; `None` when the run logs to the console alone.
  pub log: Option<PathBuf>,
  /// Settings file, which may not exist yet.
  pub settings: Option<PathBuf>,
  /// Directory of the saves.
  pub saves: Option<PathBuf>,
  /// Directory of the player's screenshots.
  pub screenshots: Option<PathBuf>,
  /// Directory of the crash reports.
  pub crashes: Option<PathBuf>,
  /// Directory of the caches, which a run with caching off neither reads nor writes.
  pub cache: Option<PathBuf>,
}
