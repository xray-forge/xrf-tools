use std::num::NonZeroU64;
use std::path::PathBuf;

/// What a replay does beside stepping its recording again: compare its digests, record it anew, or compare them with
/// its state saved and loaded back along the way. A replay recorded again takes any digest, so its saves would prove
/// nothing: the two never go together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameReplayMode {
  /// Compares each digest with the recording's (no `--record`, no `--save-every`).
  Compare,
  /// Records the replay again into this file, a new one, with this build's digests, passing however they moved.
  RecordAgain(PathBuf),
  /// Compares each digest, saving the state and loading it back in memory every so many ticks to the replay's end.
  SaveEvery(NonZeroU64),
}
