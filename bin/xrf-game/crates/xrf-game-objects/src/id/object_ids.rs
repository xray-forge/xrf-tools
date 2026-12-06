use std::collections::BTreeMap;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;

/// Id allocator. Freed slots are reused before new ones, lowest first, so tables stay dense and order repeats every
/// run; reuse bumps the generation so old ids name nothing, and exhausted slots are retired. X-Ray's `CID_Generator`
/// prefers unused ids because its 16-bit ids have no generation, and still runs out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ObjectIds {
  /// First never-used slot.
  next: u64,
  /// Freed slots with their next generation.
  free: BTreeMap<u32, u32>,
}

impl StateDigest for ObjectIds {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { next, free } = self;

    next.digest(hasher);
    free.digest(hasher);
  }
}

impl ObjectIds {
  /// Takes the next object's id; `None` once every slot is used or retired.
  pub(crate) fn take(&mut self) -> Option<ObjectId> {
    if let Some((index, generation)) = self.free.pop_first() {
      return ObjectId::new(index, generation);
    }

    let index: u32 = u32::try_from(self.next).ok()?;

    self.next += 1;

    Some(ObjectId::of_index(index))
  }

  /// Marks `id` as used by an object inserted whole, as from a new game or save: allocation continues past it and its
  /// slot is no longer free.
  pub(crate) fn reserve(&mut self, id: ObjectId) {
    self.next = self.next.max(u64::from(id.get_index()) + 1);
    self.free.remove(&id.get_index());
  }

  /// Returns `id` of a released object: its slot is reused at the next generation, or retired.
  pub(crate) fn release(&mut self, id: ObjectId) {
    if let Some(next) = id.get_next_generation() {
      self.free.insert(next.get_index(), next.get_generation());
    }
  }
}
