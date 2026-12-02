/// Accepted step: from tick `from` the loop ticks at its rate until `until` is published, then holds. The pace shows
/// stepping before this reply.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopStepTaken {
  /// Tick when the step was taken.
  pub from: u64,
  /// Tick it holds at again once published.
  pub until: u64,
}
