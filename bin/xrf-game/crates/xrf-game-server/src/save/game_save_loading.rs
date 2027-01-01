use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::save::game_save_loads::GameSaveLoads;

/// Guard of one load asked, until it begins, fails or its work is dropped. It refuses a save meanwhile.
#[derive(Debug)]
pub(crate) struct GameSaveLoading(pub(super) Arc<GameSaveLoads>);

impl GameSaveLoading {
  /// Returns whether the load was abandoned.
  pub(crate) fn is_abandoned(&self) -> bool {
    self.0.is_abandoned()
  }
}

impl Drop for GameSaveLoading {
  fn drop(&mut self) {
    self.0.count.fetch_sub(1, Ordering::AcqRel);
  }
}
