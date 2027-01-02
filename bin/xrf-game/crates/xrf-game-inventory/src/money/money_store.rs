use xrf_collections::BTreeSet;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Persistent, Store};

/// Money of every owner of an inventory. One that never had any has no row.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct MoneyStore {
  amounts: Store<u32, Persistent>,
  /// Owners whose money changed since [`Self::take_changed`]. Saved, as what waits for a change is told of it in the
  /// next tick.
  changed: BTreeSet<ObjectId>,
}

impl MoneyStore {
  /// Largest amount that anyone has, which conditions read as an integer.
  pub const MAX: u32 = i32::MAX as u32;

  /// Returns the money of `owner`.
  pub fn get(&self, owner: ObjectId) -> u32 {
    self.amounts.get(owner).copied().unwrap_or_default()
  }

  /// Sets the money of `owner` at `tick`.
  pub(crate) fn set(&mut self, owner: ObjectId, amount: u32, tick: u64) {
    if self.get(owner) != amount {
      self.amounts.insert(owner, amount, tick);
      self.changed.insert(owner);
    }
  }

  /// Takes the owners whose money changed since the last call, sorted.
  pub fn take_changed(&mut self) -> BTreeSet<ObjectId> {
    std::mem::take(&mut self.changed)
  }

  /// Removes the money of released owners.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { amounts, changed } = self;

    amounts.forget(lifecycle);
    changed.retain(|owner| amounts.contains(*owner));
  }
}
