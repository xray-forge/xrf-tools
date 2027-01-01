use std::time::Duration;

use xrf_collections::VecDeque;

/// Times a repeated piece of work took over its last runs.
#[derive(Debug, Default)]
pub(crate) struct RecentTimes {
  times: VecDeque<Duration>,
}

impl RecentTimes {
  /// Number of runs kept, a second or two of frames.
  pub(crate) const KEPT: usize = 120;
  /// Number of the slowest runs left out of a full window, so that a lone hitch changes nothing.
  pub(crate) const LEFT_OUT: usize = 1;

  /// Adds the time of the latest run and forgets the oldest past `KEPT`.
  pub(crate) fn push(&mut self, time: Duration) {
    if self.times.len() == Self::KEPT {
      self.times.pop_front();
    }

    self.times.push_back(time);
  }

  /// Returns the time nearly every recent run stayed within, or `None` before the first.
  pub(crate) fn get_slowest(&self) -> Option<Duration> {
    let mut times: Vec<Duration> = self.times.iter().copied().collect();
    let last: usize = times.len().checked_sub(1)?;
    let index: usize = last - times.len() * Self::LEFT_OUT / Self::KEPT;

    Some(*times.select_nth_unstable(index).1)
  }
}
