use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

/// Messages from one phase of a tick to the later systems of the same tick, emptied by the last of them.
///
/// `W` is the phase that writes them. Writing needs a value of `W`, so the compiler refuses a second writer.
pub struct TickChannel<T, W> {
  items: Vec<T>,
  writer: PhantomData<fn(&W)>,
}

impl<T, W> Default for TickChannel<T, W> {
  fn default() -> Self {
    Self {
      items: Vec::new(),
      writer: PhantomData,
    }
  }
}

impl<T: Debug, W> Debug for TickChannel<T, W> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.debug_list().entries(&self.items).finish()
  }
}

impl<T, W> TickChannel<T, W> {
  /// Returns the items for writing by `_writer`, the phase this channel names.
  pub fn write(&mut self, _writer: &W) -> &mut Vec<T> {
    &mut self.items
  }

  /// Returns the items written this tick.
  pub fn get(&self) -> &[T] {
    &self.items
  }

  /// Takes every item and leaves the channel empty, for the last phase of a tick.
  pub fn take(&mut self) -> Vec<T> {
    std::mem::take(&mut self.items)
  }

  /// Removes every item and keeps the room they took, for the last phase of a tick.
  pub fn clear(&mut self) {
    self.items.clear();
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
