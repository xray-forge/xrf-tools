/// Result of applying a command: taken, or refused with a one-line reason and no change. Refused commands still count
/// as taken by the tick, so recordings keep them and replays reach the same refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopOutcome<R> {
  Taken,
  Refused(R),
}

impl<R> LoopOutcome<R> {
  /// Maps the refusal with `map`, as a composed state wraps a system's refusal.
  pub fn map_refusal<T>(self, map: impl FnOnce(R) -> T) -> LoopOutcome<T> {
    match self {
      Self::Taken => LoopOutcome::Taken,
      Self::Refused(refusal) => LoopOutcome::Refused(map(refusal)),
    }
  }
}
