use std::path::PathBuf;

/// Recording action requested for a loaded session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRecordingRequest {
  /// Record the session to this file, created anew.
  Record(PathBuf),
  /// Replay the session recorded in `file`, then play on from its end; with `record`, recorded again to that file up to
  /// the replay's end, with this build's state digests.
  Replay { file: PathBuf, record: Option<PathBuf> },
}
