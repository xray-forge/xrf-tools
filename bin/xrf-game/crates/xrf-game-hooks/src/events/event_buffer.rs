use std::vec::Drain;

use crate::events::object_event::ObjectEvent;

/// Events a system raises during a step, held until it ends and drained in id order to event hooks, then the
/// presentation queue. Listeners see the finished step's state, and the step's internal order never shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventBuffer<E> {
  events: Vec<E>,
}

impl<E> Default for EventBuffer<E> {
  fn default() -> Self {
    Self { events: Vec::new() }
  }
}

impl<E: ObjectEvent> EventBuffer<E> {
  pub fn push(&mut self, event: E) {
    self.events.push(event);
  }

  pub fn len(&self) -> usize {
    self.events.len()
  }

  pub fn is_empty(&self) -> bool {
    self.events.is_empty()
  }

  /// Drains every event in id order, keeping each object's own order.
  pub fn drain(&mut self) -> Drain<'_, E> {
    self.events.sort_by_key(ObjectEvent::get_object);
    self.events.drain(..)
  }
}
