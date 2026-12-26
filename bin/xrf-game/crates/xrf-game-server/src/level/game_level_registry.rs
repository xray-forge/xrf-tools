use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use xrf_collections::HashMap;
use xrf_level_source::SelectedLevel;
use xrf_session::SessionSnapshot;
use xrf_vfs::XrayRevision;

/// Opened levels still held, by name, so opening one again shares its session and the scene keyed by it. A level that
/// is no longer held, or whose tree changed since, is read again.
#[derive(Default)]
pub(crate) struct GameLevelRegistry {
  levels: Mutex<HashMap<String, Weak<SessionSnapshot<SelectedLevel>>>>,
}

impl GameLevelRegistry {
  /// Returns level `name` when it is still held and was read at the tree's `revision`.
  pub(crate) fn find(&self, name: &str, revision: XrayRevision) -> Option<Arc<SessionSnapshot<SelectedLevel>>> {
    self
      .levels
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(name)?
      .upgrade()
      .filter(|level| level.revision == revision)
  }

  /// Returns whether level `name` is still held, read at any revision of the tree.
  pub(crate) fn is_held(&self, name: &str) -> bool {
    self
      .levels
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(name)
      .is_some_and(|level| level.strong_count() > 0)
  }

  /// Registers `level` as `name` without holding it, and removes the levels that are no longer held.
  pub(crate) fn insert(&self, name: &str, level: &Arc<SessionSnapshot<SelectedLevel>>) {
    let mut levels: MutexGuard<'_, HashMap<String, Weak<SessionSnapshot<SelectedLevel>>>> =
      self.levels.lock().unwrap_or_else(PoisonError::into_inner);

    levels.retain(|_, level| level.strong_count() > 0);
    levels.insert(name.to_owned(), Arc::downgrade(level));
  }
}
