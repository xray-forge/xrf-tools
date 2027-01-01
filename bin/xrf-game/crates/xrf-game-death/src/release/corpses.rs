use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::StateSerialize;

use crate::release::corpse::Corpse;

/// Corpses waiting for their release, in the order they died (`RELEASE_OBJECTS_REGISTRY`). Saves and digests include
/// it.
///
/// A released body is removed, and so is a creature brought back to life. Entering another level clears the list, as
/// xrf-engine does.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct Corpses {
  list: Vec<Corpse>,
}

impl Corpses {
  /// Registers `body` as dead at `tick`, and returns `false` for a body already registered, which keeps its first tick.
  pub fn register(&mut self, body: ObjectId, tick: u64) -> bool {
    if self.contains(body) {
      return false;
    }

    self.list.push(Corpse { body, died: tick });

    true
  }

  /// Returns whether `body` is registered.
  pub fn contains(&self, body: ObjectId) -> bool {
    self.list.iter().any(|corpse| corpse.body == body)
  }

  /// Removes `body`, and returns `false` for a body that is not registered.
  pub fn remove(&mut self, body: ObjectId) -> bool {
    let count: usize = self.list.len();

    self.list.retain(|corpse| corpse.body != body);

    self.list.len() != count
  }

  /// Keeps only the corpses for which `keep` returns `true`.
  pub(crate) fn retain(&mut self, keep: impl FnMut(&Corpse) -> bool) {
    self.list.retain(keep);
  }

  /// Removes the bodies that `lifecycle` released, so a new object with a reused id is never taken for a corpse.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { list } = self;

    list.retain(|corpse| !lifecycle.is_released(corpse.body));
  }

  /// Removes every corpse.
  pub fn clear(&mut self) {
    self.list.clear();
  }

  /// Returns the corpses in the order they died.
  pub fn get_list(&self) -> &[Corpse] {
    &self.list
  }

  /// Returns the number of registered corpses.
  pub fn len(&self) -> usize {
    self.list.len()
  }

  /// Returns whether no corpse is registered.
  pub fn is_empty(&self) -> bool {
    self.list.is_empty()
  }
}
