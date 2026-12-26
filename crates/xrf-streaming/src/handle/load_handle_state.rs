use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Weak};

use crate::dispatch::load_queue::LoadQueue;
use crate::handle::streaming_priority::StreamingPriority;

/// State the loads of one handle share with it: its priority and whether it was released.
///
/// A change requests that the queue key its loads again before the next handover.
pub(crate) struct LoadHandleState {
  parent: Option<Arc<Self>>,
  /// Own priority as `StreamingPriority as u8`; any other value follows the parent's.
  priority: AtomicU8,
  is_released: AtomicBool,
  /// Queue holding the handle's loads; empty for the workers' own handle, which never changes.
  queue: Weak<LoadQueue>,
}

impl LoadHandleState {
  const INHERITED: u8 = u8::MAX;

  /// Creates the workers' own handle for loads submitted under no other: `Highest` priority, as a shown level has, and
  /// never released.
  pub(crate) fn root() -> Self {
    Self {
      parent: None,
      priority: AtomicU8::new(StreamingPriority::Highest as u8),
      is_released: AtomicBool::new(false),
      queue: Weak::new(),
    }
  }

  /// Creates a handle nested in `parent`, following its priority until one is set, whose loads wait in `queue`.
  pub(crate) fn within(parent: Arc<Self>, queue: Weak<LoadQueue>) -> Self {
    Self {
      parent: Some(parent),
      priority: AtomicU8::new(Self::INHERITED),
      is_released: AtomicBool::new(false),
      queue,
    }
  }

  /// Returns its own priority, else its parent's.
  ///
  /// Once released it is `Lowest`, so the launched loads it still runs wait behind every handle still held.
  pub(crate) fn get_priority(&self) -> StreamingPriority {
    if self.is_released() {
      return StreamingPriority::Lowest;
    }

    match StreamingPriority::from_ordinal(self.priority.load(Ordering::Acquire)) {
      Some(own) => own,
      None => self
        .parent
        .as_ref()
        .map_or(StreamingPriority::Highest, |parent| parent.get_priority()),
    }
  }

  /// Returns whether the handle or one it is nested in was released.
  pub(crate) fn is_released(&self) -> bool {
    self.is_released.load(Ordering::Acquire) || self.parent.as_ref().is_some_and(|parent| parent.is_released())
  }

  pub(crate) fn set_priority(&self, priority: StreamingPriority) {
    if self.priority.swap(priority as u8, Ordering::AcqRel) != priority as u8 {
      self.rekey();
    }
  }

  pub(crate) fn release(&self) {
    if !self.is_released.swap(true, Ordering::AcqRel) {
      self.rekey();
    }
  }

  fn rekey(&self) {
    if let Some(queue) = self.queue.upgrade() {
      queue.rekey();
    }
  }
}
