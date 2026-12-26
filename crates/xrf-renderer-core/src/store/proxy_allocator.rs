use std::marker::PhantomData;

use crate::store::proxy_handle::ProxyHandle;

/// Allocator of a store's handles for items made before the store holds them, such as those a world posts to a scene.
///
/// The store takes each item at its handle with [`ProxyStore::insert`](crate::ProxyStore::insert).
pub struct ProxyAllocator<T> {
  generations: Vec<u32>,
  live: Vec<bool>,
  /// Free slots, reused before new ones.
  free: Vec<u32>,
  item: PhantomData<fn() -> T>,
}

impl<T> Default for ProxyAllocator<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> ProxyAllocator<T> {
  pub fn new() -> Self {
    Self {
      generations: Vec::new(),
      live: Vec::new(),
      free: Vec::new(),
      item: PhantomData,
    }
  }

  /// Allocates a handle for a new item, reusing a freed slot if there is one.
  ///
  /// A reused slot has a new generation, so older handles to it stay invalid.
  pub fn allocate(&mut self) -> ProxyHandle<T> {
    let slot: u32 = match self.free.pop() {
      Some(slot) => slot,
      None => {
        self.generations.push(0);
        self.live.push(false);
        (self.generations.len() - 1) as u32
      }
    };

    self.live[slot as usize] = true;

    ProxyHandle::new(slot, self.generations[slot as usize])
  }

  /// Frees a handle and advances its slot's generation; returns `false` when it was already freed.
  pub fn free(&mut self, handle: ProxyHandle<T>) -> bool {
    if !self.contains(handle) {
      return false;
    }

    let slot: usize = handle.slot as usize;

    self.live[slot] = false;
    self.generations[slot] = self.generations[slot].wrapping_add(1);
    self.free.push(handle.slot);

    true
  }

  pub fn contains(&self, handle: ProxyHandle<T>) -> bool {
    let slot: usize = handle.slot as usize;

    self.live.get(slot).copied().unwrap_or(false) && self.generations[slot] == handle.generation
  }
}
