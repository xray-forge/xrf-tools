use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::save::game_save_loading::GameSaveLoading;

/// Loads asked until a stop or a start of another game abandons them, each counted by its [`GameSaveLoading`].
#[derive(Debug, Default)]
pub(crate) struct GameSaveLoads {
  pub(super) count: AtomicUsize,
  is_abandoned: AtomicBool,
}

impl GameSaveLoads {
  /// Counts one more load, until its guard drops.
  pub(crate) fn begin(self: &Arc<Self>) -> GameSaveLoading {
    self.count.fetch_add(1, Ordering::AcqRel);

    GameSaveLoading(Arc::clone(self))
  }

  /// Returns whether a load asked has neither failed nor begun.
  pub(crate) fn is_loading(&self) -> bool {
    self.count.load(Ordering::Acquire) > 0
  }

  /// Abandons the loads, so those whose read has not begun read nothing.
  pub(crate) fn abandon(&self) {
    self.is_abandoned.store(true, Ordering::Release);
  }

  /// Returns whether the loads were abandoned.
  pub(crate) fn is_abandoned(&self) -> bool {
    self.is_abandoned.load(Ordering::Acquire)
  }
}
