use std::ops::{Deref, DerefMut};

/// A store row lent for writing, as Bevy's `Mut` is: reading leaves it as it was, and a mutable borrow of its value
/// stamps the row changed at the tick it was lent on.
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

  /// Returns the tick the row last changed on, this one once its value was borrowed mutably.
  pub fn get_changed_tick(&self) -> u64 {
    *self.changed_tick
  }
}

impl<T: Clone + PartialEq> RowMut<'_, T> {
  /// Runs `change` on the row's value and stamps the row only when the value it leaves differs from a copy taken
  /// before, as Bevy's `set_if_neq` compares, answering what `change` answers. For a writer that runs every tick and
  /// mostly leaves its row as it was, so an unchanged row keeps its tick; any other writer borrows the value mutably,
  /// which stamps it whatever it writes.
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
  /// Stamps the row changed at the lending tick, then lends its value.
  fn deref_mut(&mut self) -> &mut T {
    *self.changed_tick = self.tick;

    self.value
  }
}
