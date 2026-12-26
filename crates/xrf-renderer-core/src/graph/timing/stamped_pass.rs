use crate::graph::timing::timed_pass::TimedPass;

/// Pass with the query indices of its first and last stamp.
#[derive(Clone, Debug)]
pub(crate) struct StampedPass {
  pub pass: TimedPass,
  pub begin: u32,
  pub end: u32,
}
