/// Outcome of a replay at its recording's end. The caller sets the exit code of a run that ends there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameReplayOutcome {
  /// Every digest matched, or the replay was recorded again, which expects mismatches.
  Passed,
  /// A digest differed, and the replay was not recorded again.
  Parted,
}
