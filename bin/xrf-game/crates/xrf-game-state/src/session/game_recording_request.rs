use std::path::PathBuf;

/// Recording action requested for a loaded session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRecordingRequest {
  /// Record the session to this file, created anew.
  Record(PathBuf),
  /// Replay the session recorded in `file`, then play on from its end; with `record`, recorded again to that file up to
  /// the replay's end, with this build's state digests; fast-forwarded, its ticks stepped back to back; exiting at its
  /// end with its verdict; with `save_every`, its state saved and loaded back in memory every so many ticks to its end.
  Replay {
    file: PathBuf,
    record: Option<PathBuf>,
    is_fast_forward: bool,
    is_exit_at_end: bool,
    save_every: Option<u64>,
  },
}
