use xrf_game_objects::{ObjectId, ObjectLifecycle, StateDigest, StateHasher};

use crate::release::corpse::Corpse;

/// The corpses waiting to be released, in the order they died (`RELEASE_OBJECTS_REGISTRY`). Saves and digests keep it;
/// a released body leaves it, and a level entered empties it, as xrf-engine resets it on loading another level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Corpses {
  list: Vec<Corpse>,
}

impl StateDigest for Corpses {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { list } = self;

    list.digest(hasher);
  }
}

impl Corpses {
  /// Registers `body` as dead at `tick`; `false` for a body already registered, which keeps its first tick.
  pub fn register(&mut self, body: ObjectId, tick: u64) -> bool {
    if self.contains(body) {
      return false;
    }

    self.list.push(Corpse { body, died: tick });

    true
  }

  /// Whether `body` is registered.
  pub fn contains(&self, body: ObjectId) -> bool {
    self.list.iter().any(|corpse| corpse.body == body)
  }

  /// Forgets `body`, as the rule picks it; `false` for a body not registered.
  pub(crate) fn remove(&mut self, body: ObjectId) -> bool {
    let count: usize = self.list.len();

    self.list.retain(|corpse| corpse.body != body);

    self.list.len() != count
  }

  /// Keeps only the corpses `keep` answers `true` for, as the rule forgets bodies no longer creatures.
  pub(crate) fn retain(&mut self, keep: impl FnMut(&Corpse) -> bool) {
    self.list.retain(keep);
  }

  /// Forgets the bodies `lifecycle` released, so no object taking a released id later is taken for a corpse.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.list.retain(|corpse| !lifecycle.is_released(corpse.body));
  }

  /// Forgets every corpse.
  pub fn clear(&mut self) {
    self.list.clear();
  }

  /// Returns the corpses in the order they died.
  pub fn get_list(&self) -> &[Corpse] {
    &self.list
  }

  /// Returns how many corpses are registered.
  pub fn len(&self) -> usize {
    self.list.len()
  }

  /// Whether no corpse is registered.
  pub fn is_empty(&self) -> bool {
    self.list.is_empty()
  }
}
