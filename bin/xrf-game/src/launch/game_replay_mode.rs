use std::num::NonZeroU64;
use std::path::PathBuf;

/// Work a replay does beside stepping its recording.
///
/// Recording again and saving never go together: a replay recorded again accepts any digest, so its loads would prove
/// nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameReplayMode {
  /// Compares each digest with the recording's (no `--record`, no `--save-every`).
  Compare,
  /// Records the replay again into this new file with this build's digests, and passes even when they differ.
  RecordAgain(PathBuf),
  /// Compares each digest, and saves the state and loads it back in memory every this many ticks until the replay ends.
  SaveEvery(NonZeroU64),
}
