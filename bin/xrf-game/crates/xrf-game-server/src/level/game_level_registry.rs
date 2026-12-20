use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use xrf_collections::HashMap;
use xrf_level_source::SelectedLevel;
use xrf_session::SessionSnapshot;
use xrf_vfs::XrayRevision;

/// The levels opened from the tree that something still holds, by name, so opening one again shares its session, and
/// with it the world's scene keyed by it, as an asset server hands out the live handle of a path it loaded. A level
/// nothing holds any more reads afresh, and so does one whose tree changed since it was read.
#[derive(Default)]
pub(crate) struct GameLevelRegistry {
  levels: Mutex<HashMap<String, Weak<SessionSnapshot<SelectedLevel>>>>,
}

impl GameLevelRegistry {
  /// The level `name` opened at the tree's `revision` that something still holds.
  pub(crate) fn find(&self, name: &str, revision: XrayRevision) -> Option<Arc<SessionSnapshot<SelectedLevel>>> {
    self
      .levels
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(name)?
      .upgrade()
      .filter(|level| level.revision == revision)
  }

  /// Whether something still holds level `name`, read at any revision of the tree.
  pub(crate) fn is_held(&self, name: &str) -> bool {
    self
      .levels
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(name)
      .is_some_and(|level| level.strong_count() > 0)
  }

  /// Lists `level` as level `name` while something holds it, letting go of every level nothing holds any more.
  pub(crate) fn insert(&self, name: &str, level: &Arc<SessionSnapshot<SelectedLevel>>) {
    let mut levels: MutexGuard<'_, HashMap<String, Weak<SessionSnapshot<SelectedLevel>>>> =
      self.levels.lock().unwrap_or_else(PoisonError::into_inner);

    levels.retain(|_, level| level.strong_count() > 0);
    levels.insert(name.to_owned(), Arc::downgrade(level));
  }
}
