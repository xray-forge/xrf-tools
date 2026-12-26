/// Reply to an accepted step, sent after the pace shows it: the loop ticks from `from` until `until` is published.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopStepTaken {
  /// Tick when the step was taken.
  pub from: u64,
  /// Tick it holds at again.
  pub until: u64,
}
