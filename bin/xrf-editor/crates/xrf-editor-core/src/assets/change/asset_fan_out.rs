use std::sync::{Arc, Mutex, PoisonError};

use xrf_vfs::XrayVfs;

use crate::assets::change::asset_change_work::AssetChangeWork;

/// Snapshot a change moves the sessions to, with the work deferred until the change is delivered.
pub struct AssetFanOut {
  vfs: Arc<XrayVfs>,
  starts: Mutex<Vec<AssetChangeWork>>,
}

impl AssetFanOut {
  /// Creates a fan-out to `vfs` with no deferred work.
  pub fn new(vfs: Arc<XrayVfs>) -> Self {
    Self {
      vfs,
      starts: Mutex::new(Vec::new()),
    }
  }

  /// Returns the snapshot this change published, never a newer one, so its event names the sessions that reached its
  /// revision.
  pub(crate) fn get_vfs(&self) -> &Arc<XrayVfs> {
    &self.vfs
  }

  /// Runs `start` once every subscriber and page received this change, for work that announces a later change.
  pub(crate) fn after(&self, start: impl FnOnce() + Send + 'static) {
    self
      .starts
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(Box::new(start));
  }

  pub(crate) fn into_starts(self) -> Vec<AssetChangeWork> {
    self.starts.into_inner().unwrap_or_else(PoisonError::into_inner)
  }
}
