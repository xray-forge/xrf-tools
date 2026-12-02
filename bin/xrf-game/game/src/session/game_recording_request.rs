use std::path::PathBuf;

/// Recording action requested for a loaded session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRecordingRequest {
  /// Record the session to this file, created anew.
  Record(PathBuf),
  /// Replay the session recorded in this file, then play on from its end.
  Replay(PathBuf),
}
