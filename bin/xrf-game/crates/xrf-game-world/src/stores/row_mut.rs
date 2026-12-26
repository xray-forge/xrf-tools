use std::ops::{Deref, DerefMut};

/// Row of a store, borrowed for writing. Reading leaves its change tick as it was, and a mutable borrow of its value
/// sets it.
#[derive(Debug)]
pub struct RowMut<'a, T> {
  value: &'a mut T,
  changed_tick: &'a mut u64,
  tick: u64,
}

impl<'a, T> RowMut<'a, T> {
  pub(crate) fn new(value: &'a mut T, changed_tick: &'a mut u64, tick: u64) -> Self {
    Self {
      value,
      changed_tick,
      tick,
    }
  }

  /// Returns the tick of the row's last change, the current one after its value was borrowed mutably.
  pub fn get_changed_tick(&self) -> u64 {
    *self.changed_tick
  }
}

impl<T: Clone + PartialEq> RowMut<'_, T> {
  /// Runs `change` on the value, marks the row changed only when the value then differs from a copy taken before, and
  /// returns the result of `change`.
  ///
  /// Use it in a writer that runs every tick and usually leaves the row as it was. Other writers borrow the value
  /// mutably, which always marks the row.
  pub fn update_if_changed<R>(&mut self, change: impl FnOnce(&mut T) -> R) -> R {
    let before: T = self.value.clone();
    let answer: R = change(self.value);

    if *self.value != before {
      *self.changed_tick = self.tick;
    }

    answer
  }
}

impl<T> Deref for RowMut<'_, T> {
  type Target = T;

  fn deref(&self) -> &T {
    self.value
  }
}

impl<T> DerefMut for RowMut<'_, T> {
  /// Marks the row changed at the current tick, then returns its value.
  fn deref_mut(&mut self) -> &mut T {
    *self.changed_tick = self.tick;

    self.value
  }
}
