use std::sync::Arc;

use xrf_game_serialization::StateSerialize;

/// Rise of a body: its first and last tick and its motion.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct KnockdownRise {
  pub since: u64,
  pub until: u64,
  /// Motion played from `since`; `None` for a body that straightens up into its stand.
  pub motion: Option<Arc<str>>,
}

impl KnockdownRise {
  /// Returns the progress of the rise at `tick`, from 0 to 1.
  pub fn get_progress(&self, tick: u64) -> f32 {
    let ticks: u64 = self.until.saturating_sub(self.since).max(1);

    (tick.saturating_sub(self.since) as f32 / ticks as f32).min(1.0)
  }
}
