/// Source of a logged command in a replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LoopLoggedSource<C> {
  Logged(C),
  /// Command too large for the log, supplied under this name by the loop's runner once its tick is due.
  Awaited(String),
}
