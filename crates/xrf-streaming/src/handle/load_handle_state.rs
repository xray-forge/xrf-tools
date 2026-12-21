use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Weak};

use crate::dispatch::load_queue::LoadQueue;
use crate::handle::streaming_priority::StreamingPriority;

/// What the loads of one handle share with it: its priority, or its parent's where it sets none, and whether it was
/// released, alone or with its parent. A change reaches the queue, which keys its loads again before it hands over the
/// next.
pub(crate) struct LoadHandleState {
  parent: Option<Arc<Self>>,
  /// Its own priority as `StreamingPriority as u8`; any other value follows its parent's.
  priority: AtomicU8,
  is_released: AtomicBool,
  /// The queue its loads wait in; none for the workers' own, which never changes.
  queue: Weak<LoadQueue>,
}

impl LoadHandleState {
  const INHERITED: u8 = u8::MAX;

  /// The workers' own, which loads submitted under no handle take: the highest priority, as a level shown has, since
  /// those loads serve the levels shown, and never released.
  pub(crate) fn root() -> Self {
    Self {
      parent: None,
      priority: AtomicU8::new(StreamingPriority::Highest as u8),
      is_released: AtomicBool::new(false),
      queue: Weak::new(),
    }
  }

  /// A handle within `parent`, following its priority until one is set, whose loads wait in `queue`.
  pub(crate) fn within(parent: Arc<Self>, queue: Weak<LoadQueue>) -> Self {
    Self {
      parent: Some(parent),
      priority: AtomicU8::new(Self::INHERITED),
      is_released: AtomicBool::new(false),
      queue,
    }
  }

  /// Its own priority, else its parent's; the lowest once released, so the launched loads it still runs, which other
  /// handles' loads may read, wait behind every handle still held.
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

  /// Whether it, or a handle it sits within, was released.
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
