use xrf_collections::HashMap;

use crate::level::loading::loader_slot::LoaderSlot;

/// Values read on the workers by name, each once on its first request, and kept.
pub(crate) struct LoaderSlots<T> {
  slots: HashMap<String, LoaderSlot<T>>,
}

impl<T> Default for LoaderSlots<T> {
  fn default() -> Self {
    Self { slots: HashMap::new() }
  }
}

impl<T: Send + Sync + 'static> LoaderSlots<T> {
  /// Returns the named value, starting its read through `spawn` on the first request; `None` while it is read or when
  /// there is none.
  pub(crate) fn get(&mut self, name: &str, spawn: impl FnOnce() -> LoaderSlot<T>) -> Option<&T> {
    if !self.slots.contains_key(name) {
      self.slots.insert(name.to_owned(), spawn());
    }

    self.slots.get_mut(name).and_then(LoaderSlot::poll)
  }

  /// Takes in every finished read, whether or not it is requested again.
  pub(crate) fn take_settled(&mut self) {
    for slot in self.slots.values_mut() {
      slot.poll();
    }
  }

  /// Counts the requested values still being read.
  pub(crate) fn count_pending(&self) -> u32 {
    self.slots.values().filter(|slot| slot.is_pending()).count() as u32
  }

  /// Returns whether the named value was requested and is still being read.
  #[cfg(test)]
  pub(crate) fn is_pending(&self, name: &str) -> bool {
    self.slots.get(name).is_some_and(LoaderSlot::is_pending)
  }
}
