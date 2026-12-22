use std::sync::Arc;

use xrf_game_archive::Archived;

/// How a body gets up: over which ticks and by which motion.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct KnockdownRise {
  pub since: u64,
  pub until: u64,
  /// The motion it plays from `since`; `None` for one that has none and straightens up into its stand.
  pub motion: Option<Arc<str>>,
}

impl KnockdownRise {
  /// How much of the rise is over at `tick`, 0 to 1.
  pub fn get_progress(&self, tick: u64) -> f32 {
    let ticks: u64 = self.until.saturating_sub(self.since).max(1);

    (tick.saturating_sub(self.since) as f32 / ticks as f32).min(1.0)
  }
}
