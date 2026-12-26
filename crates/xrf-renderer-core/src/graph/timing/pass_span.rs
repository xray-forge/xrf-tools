use crate::graph::timing::stamped_pass::StampedPass;
use crate::graph::timing::timed_pass::TimedPass;

/// Share of a frame's GPU time that belongs to one pass, in timestamp ticks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PassSpan<'p> {
  pub pass: &'p TimedPass,
  pub begin: u64,
  pub end: u64,
}

impl<'p> PassSpan<'p> {
  /// Value Metal resolves for a stamp it failed to take.
  const UNTAKEN: u64 = u64::MAX;

  /// Returns the span of each pass from its frame's `stamps`, in recording order.
  ///
  /// A GPU can overlap passes, so a span starts only once every earlier pass has ended; the spans never overlap and add
  /// up to no more than the frame. A pass that ends before an earlier one, or whose ticks run backwards, costs nothing.
  /// A pass with a missing stamp has no span.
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
