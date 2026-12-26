/// Result of applying a command.
///
/// A refused command changes nothing but still counts as taken by the tick, so recordings keep it and replays refuse it
/// too.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopOutcome<R> {
  Taken,
  Refused(R),
}

impl<R> LoopOutcome<R> {
  /// Maps the refusal with `map`, such as wrapping a system's error in the composed state's.
  pub fn map_error<T>(self, map: impl FnOnce(R) -> T) -> LoopOutcome<T> {
    match self {
      Self::Taken => LoopOutcome::Taken,
      Self::Refused(error) => LoopOutcome::Refused(map(error)),
    }
  }
}
