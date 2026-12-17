/// Where a replay finds a logged command: in the log, or at whoever runs the loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LoopLoggedSource<C> {
  Logged(C),
  /// Too large to keep in the log: supplied by whoever runs the loop, asked for by this name, once its tick is due.
  Awaited(String),
}
