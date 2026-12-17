use crate::record::loop_logged_source::LoopLoggedSource;

/// Command and the tick that took it: the loop's tick when it was applied, before that tick's step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoopLoggedCommand<C> {
  pub(crate) tick: u64,
  pub(crate) source: LoopLoggedSource<C>,
}
