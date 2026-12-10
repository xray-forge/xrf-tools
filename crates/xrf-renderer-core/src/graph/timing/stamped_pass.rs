use crate::graph::timing::timed_pass::TimedPass;

/// A pass and the two of its frame's stamps it lies between.
#[derive(Clone, Debug)]
pub(crate) struct StampedPass {
  pub pass: TimedPass,
  pub begin: u32,
  pub end: u32,
}
