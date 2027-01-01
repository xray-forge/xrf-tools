use xrf_game_loop::LoopEvent;

/// Count of the loop's loads (`LoopFrame::restores`) presentation has followed, those of a replay as well.
#[derive(Debug, Default)]
pub(crate) struct GameFollowedRestores {
  restores: u64,
}

impl GameFollowedRestores {
  /// Follows the loads counted by the `latest` frame and by `events`, and returns whether there was a new one.
  pub(crate) fn follow<E>(&mut self, latest: Option<u64>, events: &[LoopEvent<E>]) -> bool {
    let told: Option<u64> = events.last().map(|told| told.restores);
    let restores: u64 = told.max(latest).unwrap_or(self.restores);
    let is_new: bool = restores != self.restores;

    self.restores = restores;

    is_new
  }

  /// Returns whether `event` is of a state that a load has replaced since.
  pub(crate) fn is_outdated<E>(&self, event: &LoopEvent<E>) -> bool {
    event.restores < self.restores
  }
}
