use std::marker::PhantomData;

use crate::store::proxy_handle::ProxyHandle;
use crate::store::proxy_slot::ProxySlot;

/// Scene items of one kind, kept as dense records that the GPU mirrors element for element.
///
/// An add appends, a remove moves the last record into the gap, and every record added, changed or moved is noted for
/// [`StoreMirror`](crate::StoreMirror) to upload.
///
/// Handles are generational and stop working once their item is removed. They are typed by `K`, by default the item
/// itself, so whoever allocates them need not know the stored type.
pub struct ProxyStore<T, K = T> {
  items: Vec<T>,
  /// Slot of each dense record.
  owners: Vec<u32>,
  slots: Vec<ProxySlot>,
  /// Free slots, reused before new ones; tracked only when `add` allocates the handles.
  free: Vec<u32>,
  /// Whether a `ProxyAllocator` allocates the handles, so freed slots are not reused here.
  is_allocated: bool,
  /// Dense indices added, changed or moved since the last `take_changed`.
  ///
  /// Each is listed once, so the list of a store without a mirror stays bounded by the most records it has held.
  changed: Vec<u32>,
  /// Whether `changed` lists each dense index, including indices past the current last record.
  marked: Vec<bool>,
  key: PhantomData<fn() -> K>,
}

impl<T, K> Default for ProxyStore<T, K> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T, K> ProxyStore<T, K> {
  pub fn new() -> Self {
    Self {
      items: Vec::new(),
      owners: Vec::new(),
      slots: Vec::new(),
      free: Vec::new(),
      is_allocated: false,
      changed: Vec::new(),
      marked: Vec::new(),
      key: PhantomData,
    }
  }

  pub fn len(&self) -> usize {
    self.items.len()
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }

  /// Appends an item to the dense records and returns its handle.
  pub fn add(&mut self, item: T) -> ProxyHandle<K> {
    debug_assert!(!self.is_allocated, "a store an allocator fills takes no add");

    let dense: u32 = self.items.len() as u32;
    let slot: u32 = match self.free.pop() {
      Some(slot) => {
        self.slots[slot as usize].dense = dense;
        slot
      }
      None => {
        self.slots.push(ProxySlot { dense, generation: 0 });
        (self.slots.len() - 1) as u32
      }
    };

    self.items.push(item);
    self.owners.push(slot);
    self.mark(dense);

    ProxyHandle::new(slot, self.slots[slot as usize].generation)
  }

  /// Appends an item at a handle from a `ProxyAllocator`.
  ///
  /// A store takes its handles either from `add` or from an allocator, never both, or the two would allocate the same
  /// slot.
  ///
  /// # Panics
  ///
  /// Panics when the handle's slot already holds an item, which [`Self::is_held`] checks.
  pub fn insert(&mut self, handle: ProxyHandle<K>, item: T) {
    let slot: usize = handle.slot as usize;

    self.is_allocated = true;

    if self.slots.len() <= slot {
      self.slots.resize(
        slot + 1,
        ProxySlot {
          dense: ProxySlot::FREE,
          generation: 0,
        },
      );
    }

    assert_eq!(self.slots[slot].dense, ProxySlot::FREE, "{handle:?} is held already");

    let dense: u32 = self.items.len() as u32;

    self.slots[slot] = ProxySlot {
      dense,
      generation: handle.generation,
    };
    self.items.push(item);
    self.owners.push(handle.slot);
    self.mark(dense);
  }

  /// Removes and returns an item, moving the last record into its place; returns `None` when the item is gone.
  pub fn remove(&mut self, handle: ProxyHandle<K>) -> Option<T> {
    let dense: u32 = self.get_index(handle)?;
    let last: u32 = (self.items.len() - 1) as u32;
    let item: T = self.items.swap_remove(dense as usize);

    self.owners.swap_remove(dense as usize);

    if dense != last {
      self.slots[self.owners[dense as usize] as usize].dense = dense;
      self.mark(dense);
    }

    let slot: &mut ProxySlot = &mut self.slots[handle.slot as usize];

    slot.dense = ProxySlot::FREE;
    slot.generation = slot.generation.wrapping_add(1);

    if !self.is_allocated {
      self.free.push(handle.slot);
    }

    Some(item)
  }

  /// Returns whether the handle's slot holds an item of any generation, which `insert` would refuse.
  pub fn is_held(&self, handle: ProxyHandle<K>) -> bool {
    self
      .slots
      .get(handle.slot as usize)
      .is_some_and(|slot| slot.dense != ProxySlot::FREE)
  }

  pub fn contains(&self, handle: ProxyHandle<K>) -> bool {
    self.get_index(handle).is_some()
  }

  /// Returns the index of an item's record, the same in the dense records and the GPU mirror.
  pub fn get_index(&self, handle: ProxyHandle<K>) -> Option<u32> {
    self
      .slots
      .get(handle.slot as usize)
      .filter(|slot| slot.generation == handle.generation && slot.dense != ProxySlot::FREE)
      .map(|slot| slot.dense)
  }

  pub fn get(&self, handle: ProxyHandle<K>) -> Option<&T> {
    self.get_index(handle).map(|dense| &self.items[dense as usize])
  }

  /// Returns an item for changing and notes its record for the mirror.
  pub fn get_mut(&mut self, handle: ProxyHandle<K>) -> Option<&mut T> {
    let dense: u32 = self.get_index(handle)?;

    self.mark(dense);

    Some(&mut self.items[dense as usize])
  }

  /// Returns the dense records, in the GPU mirror's order.
  pub fn as_slice(&self) -> &[T] {
    &self.items
  }

  /// Iterates over the items with their handles, in dense order.
  pub fn iter(&self) -> impl Iterator<Item = (ProxyHandle<K>, &T)> {
    self
      .items
      .iter()
      .zip(&self.owners)
      .map(|(item, slot)| (ProxyHandle::new(*slot, self.slots[*slot as usize].generation), item))
  }

  /// Returns the dense records for changing in place without noting them, for a store without a GPU mirror.
  pub fn as_mut_slice(&mut self) -> &mut [T] {
    &mut self.items
  }

  /// Iterates mutably over the items with their handles without noting changes, for a store without a GPU mirror.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ProxyHandle<K>, &mut T)> {
    let slots: &[ProxySlot] = &self.slots;

    self
      .items
      .iter_mut()
      .zip(&self.owners)
      .map(|(item, slot)| (ProxyHandle::new(*slot, slots[*slot as usize].generation), item))
  }

  /// Takes the sorted indices of records added, changed or moved since the last call, leaving out those no longer
  /// present.
  pub fn take_changed(&mut self) -> Vec<u32> {
    let mut changed: Vec<u32> = std::mem::take(&mut self.changed);
    let count: u32 = self.items.len() as u32;

    for dense in &changed {
      self.marked[*dense as usize] = false;
    }

    changed.retain(|dense| *dense < count);
    changed.sort_unstable();

    changed
  }

  fn mark(&mut self, dense: u32) {
    let index: usize = dense as usize;

    if self.marked.len() <= index {
      self.marked.resize(index + 1, false);
    }

    if !self.marked[index] {
      self.marked[index] = true;
      self.changed.push(dense);
    }
  }
}
