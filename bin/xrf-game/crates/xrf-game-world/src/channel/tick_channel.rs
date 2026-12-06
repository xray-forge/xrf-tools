use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

/// What one phase of a tick hands the phases after it within the same tick, as Bevy's `Events` and Unreal's Mass
/// signals carry one frame's messages: cleared at the tick's start, read by later phases. `W` is the one phase that
/// writes it, and only a value of `W` lends it for writing, so a channel's writer is named in its type and the compiler
/// refuses a second.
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
  /// Lends the items for writing to `_writer`, the phase this channel names.
  pub fn write(&mut self, _writer: &W) -> &mut Vec<T> {
    &mut self.items
  }

  /// Returns what the writing phase handed on this tick.
  pub fn get(&self) -> &[T] {
    &self.items
  }

  /// Takes every item, leaving the channel empty, as the tick's last phase hands them out of the tick.
  pub fn take(&mut self) -> Vec<T> {
    std::mem::take(&mut self.items)
  }

  /// Empties the channel at a tick's start.
  pub fn clear(&mut self) {
    self.items.clear();
  }

  pub fn is_empty(&self) -> bool {
    self.items.is_empty()
  }
}
