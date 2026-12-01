/// What the state made of a command it was handed: taken, its change made, or refused for a reason it can say to a
/// person in one line, nothing changed. A refused command is still a command the tick took: a recording keeps it, and a
/// replay reaches the same refusal from the same state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopOutcome<R> {
  Taken,
  Refused(R),
}

impl<R> LoopOutcome<R> {
  /// The same outcome with its refusal made another by `map`, as a composed state says a system's refusal as its own.
  pub fn map_refusal<T>(self, map: impl FnOnce(R) -> T) -> LoopOutcome<T> {
    match self {
      Self::Taken => LoopOutcome::Taken,
      Self::Refused(refusal) => LoopOutcome::Refused(map(refusal)),
    }
  }
}
