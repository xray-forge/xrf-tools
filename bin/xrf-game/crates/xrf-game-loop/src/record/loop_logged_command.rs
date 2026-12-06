/// Command and the tick that took it: the loop's tick when it was applied, before that tick's step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopLoggedCommand<C> {
  pub tick: u64,
  pub command: C,
}
