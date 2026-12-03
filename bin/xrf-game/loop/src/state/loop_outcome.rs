/// Result of applying a command: taken, or refused with a one-line reason and no change. Refused commands still count
/// as taken by the tick, so recordings keep them and replays reach the same refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopOutcome<R> {
  Taken,
  Refused(R),
}

impl<R> LoopOutcome<R> {
  /// Maps the error with `map`, as a composed state wraps a system's error.
  pub fn map_error<T>(self, map: impl FnOnce(R) -> T) -> LoopOutcome<T> {
    match self {
      Self::Taken => LoopOutcome::Taken,
      Self::Refused(error) => LoopOutcome::Refused(map(error)),
    }
  }
}
