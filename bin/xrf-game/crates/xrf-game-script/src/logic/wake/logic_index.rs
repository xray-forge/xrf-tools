use xrf_collections::BTreeMap;

use crate::event::declaration::event_id::EventId;
use crate::logic::wake::world_read::WorldRead;

/// Rules or transitions by what wakes each, so a change finds those that wait for it and nothing else is looked at.
#[derive(Debug)]
pub(crate) struct LogicIndex<T> {
  by_read: BTreeMap<WorldRead, Vec<T>>,
  by_event: BTreeMap<EventId, Vec<T>>,
}

impl<T> Default for LogicIndex<T> {
  fn default() -> Self {
    Self {
      by_read: BTreeMap::default(),
      by_event: BTreeMap::default(),
    }
  }
}

impl<T: Copy> LogicIndex<T> {
  /// Has every change of `read` wake `target`.
  pub(crate) fn add_read(&mut self, read: WorldRead, target: T) {
    self.by_read.entry(read).or_default().push(target);
  }

  /// Has each `event` wake `target`.
  pub(crate) fn add_event(&mut self, event: EventId, target: T) {
    self.by_event.entry(event).or_default().push(target);
  }

  /// Returns what a change of `read` wakes, in the order it was added.
  pub(crate) fn list_by_read(&self, read: &WorldRead) -> &[T] {
    self.by_read.get(read).map_or(&[], Vec::as_slice)
  }

  /// Returns what `event` wakes, in the order it was added.
  pub(crate) fn list_by_event(&self, event: EventId) -> &[T] {
    self.by_event.get(&event).map_or(&[], Vec::as_slice)
  }

  /// Returns whether anything waits for an event.
  pub(crate) fn has_events(&self) -> bool {
    !self.by_event.is_empty()
  }
}
