use crate::graph::timing::stamped_pass::StampedPass;
use crate::graph::timing::timed_pass::TimedPass;

/// The part of a frame's GPU time that is one pass's, in the timestamps' ticks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PassSpan<'p> {
  pub pass: &'p TimedPass,
  pub begin: u64,
  pub end: u64,
}

impl<'p> PassSpan<'p> {
  /// What Metal resolves a stamp it failed to take to.
  const UNTAKEN: u64 = u64::MAX;

  /// Each pass's span by its frame's `stamps`, in the order they were recorded.
  ///
  /// A GPU runs passes over each other where it can, so a pass's span starts only once every earlier one has ended: the
  /// spans never overlap and add up to no more than the frame. One done before an earlier pass ends costs nothing, as
  /// does one a driver's ticks run backwards across. A pass a stamp of which was not taken has no span.
  pub(crate) fn list(passes: &'p [StampedPass], stamps: &[u64]) -> Vec<Self> {
    let mut latest: u64 = 0;

    passes
      .iter()
      .filter_map(|StampedPass { pass, begin, end }| {
        let (begin, end): (u64, u64) = (stamps[*begin as usize], stamps[*end as usize]);

        if begin == Self::UNTAKEN || end == Self::UNTAKEN {
          return None;
        }

        let begin: u64 = begin.max(latest);
        let end: u64 = end.max(begin);

        latest = end;

        Some(Self { pass, begin, end })
      })
      .collect()
  }
}
