use std::path::PathBuf;

/// Recording a session writes or replays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameRecordingRequest {
  /// Records the session to this file, which is created anew.
  Record(PathBuf),
  /// Replays the recording in `file`, then plays on from its end. `record` writes the replay to another file with this
  /// build's digests. Fast forward steps the ticks back to back, and `save_every` saves and loads the state in memory
  /// at that period in ticks. The run may exit at the end with the verdict.
  Replay {
    file: PathBuf,
    record: Option<PathBuf>,
    is_fast_forward: bool,
    is_exit_at_end: bool,
    save_every: Option<u64>,
  },
}
