use xrf_collections::BTreeMap;
use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;

/// Id allocator that reuses freed slots before new ones, lowest first, so tables stay dense and the order repeats.
///
/// Reuse raises the generation, and a slot past its last generation is retired. X-Ray's `CID_Generator` prefers unused
/// ids instead, because its 16-bit ids have no generation, and still runs out.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub(crate) struct ObjectIds {
  /// First never-used slot.
  next: u64,
  /// Freed slots with their next generation.
  free: BTreeMap<u32, u32>,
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

  /// Marks the slot of `id` as used, so later ids are allocated past it.
  pub(crate) fn reserve(&mut self, id: ObjectId) {
    self.next = self.next.max(u64::from(id.get_index()) + 1);
    self.free.remove(&id.get_index());
  }

  /// Frees the slot of `id` for reuse at the next generation, or retires it after the last.
  pub(crate) fn release(&mut self, id: ObjectId) {
    if let Some(next) = id.get_next_generation() {
      self.free.insert(next.get_index(), next.get_generation());
    }
  }
}
