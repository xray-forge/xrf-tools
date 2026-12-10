use std::marker::PhantomData;

use crate::store::proxy_handle::ProxyHandle;
use crate::store::proxy_slot::ProxySlot;

/// One kind of a scene's items, kept as dense records the GPU mirrors element for element: an add appends, a remove
/// moves the last record into the gap, and every record added, changed or moved is noted for the mirror to upload.
/// Items are reached by generational handles, which outlive neither their item nor a slot reused since. They name the
/// item itself, or a `K` standing for it, so what hands them out need not know what the store keeps.
pub struct ProxyStore<T, K = T> {
  items: Vec<T>,
  /// The slot each dense record is held through.
  owners: Vec<u32>,
  slots: Vec<ProxySlot>,
  /// Slots no item holds, reused before new ones; kept only while `add` gives the handles out.
  free: Vec<u32>,
  /// Whether a `ProxyAllocator` gives the handles out, so no slot freed is reused here.
  is_allocated: bool,
  /// Places of dense records added, changed or moved since the mirror last took them, each listed once while it is
  /// marked, so a store no mirror takes from never lists more than it once held.
  changed: Vec<u32>,
  /// Whether `changed` lists each place, kept past the last record for a place listed before its record went.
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

  /// Puts an item in, at the end of the dense records.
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

  /// Puts an item in at a handle a `ProxyAllocator` gave out, at the end of the dense records. A store takes its
  /// handles either from `add` or from an allocator, never both, so the two never hand out one slot.
  ///
  /// # Panics
  ///
  /// When the handle's slot holds an item, which a caller rules out first with `is_held`.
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

  /// Takes an item out, the last record moving into its place; nothing for a handle whose item is gone.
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

  /// Whether the handle's slot holds an item, its own or one of another generation: where `insert` would refuse it.
  pub fn is_held(&self, handle: ProxyHandle<K>) -> bool {
    self
      .slots
      .get(handle.slot as usize)
      .is_some_and(|slot| slot.dense != ProxySlot::FREE)
  }

  pub fn contains(&self, handle: ProxyHandle<K>) -> bool {
    self.get_index(handle).is_some()
  }

  /// Where an item's record stands among the dense records, which is where the GPU mirror holds it.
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

  /// The item to change, its record noted for the mirror.
  pub fn get_mut(&mut self, handle: ProxyHandle<K>) -> Option<&mut T> {
    let dense: u32 = self.get_index(handle)?;

    self.mark(dense);

    Some(&mut self.items[dense as usize])
  }

  /// The dense records, in the order the GPU mirror holds them.
  pub fn as_slice(&self) -> &[T] {
    &self.items
  }

  /// Each item with the handle it is held by, in dense order.
  pub fn iter(&self) -> impl Iterator<Item = (ProxyHandle<K>, &T)> {
    self
      .items
      .iter()
      .zip(&self.owners)
      .map(|(item, slot)| (ProxyHandle::new(*slot, self.slots[*slot as usize].generation), item))
  }

  /// The dense records to change in place, none noted: for a store no GPU mirror reads.
  pub fn as_mut_slice(&mut self) -> &mut [T] {
    &mut self.items
  }

  /// Each item to change with the handle it is held by, in dense order, none noted: for a store no GPU mirror reads.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ProxyHandle<K>, &mut T)> {
    let slots: &[ProxySlot] = &self.slots;

    self
      .items
      .iter_mut()
      .zip(&self.owners)
      .map(|(item, slot)| (ProxyHandle::new(*slot, slots[*slot as usize].generation), item))
  }

  /// The dense records added, changed or moved since the last call, each once and in order, still standing.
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
