/// Whether a replay passed its recording by the recording's end, the game's own fact; what a run ending there exits with
/// is the caller's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameReplayOutcome {
  /// Every digest matched, or the replay was recorded again, its partings expected.
  Passed,
  /// The replay parted from its recording and was not recorded again.
  Parted,
}
