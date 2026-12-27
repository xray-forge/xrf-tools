use xrf_collections::BTreeMap;

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::wake::logic_wake::LogicWake;

/// Rules or transitions by what wakes each, so a change finds those that wait for it and nothing else is looked at.
#[derive(Debug)]
pub(crate) struct LogicIndex<T> {
  waiting: BTreeMap<LogicWake, Vec<T>>,
}

impl<T> Default for LogicIndex<T> {
  fn default() -> Self {
    Self {
      waiting: BTreeMap::default(),
    }
  }
}

impl<T: Copy> LogicIndex<T> {
  /// Has every change of what `reads` names wake `target`. `find` returns the id of a state machine by its name; one
  /// that is not declared wakes nothing.
  pub(crate) fn add_reads(&mut self, reads: &ConditionReads, find: impl Fn(&str) -> Option<StateMachineId>, target: T) {
    let ConditionReads {
      facts,
      state_machines,
      items,
      volumes,
    } = reads;

    for wake in facts
      .iter()
      .map(|fact| LogicWake::Fact(*fact))
      .chain(
        state_machines
          .iter()
          .filter_map(|name| find(name))
          .map(LogicWake::StateMachine),
      )
      .chain(items.iter().cloned().map(LogicWake::Items))
      .chain(volumes.iter().cloned().map(LogicWake::Volume))
    {
      self.waiting.entry(wake).or_default().push(target);
    }
  }

  /// Has each event of kind `event` wake `target`.
  pub(crate) fn add_event(&mut self, event: ScriptEventKind, target: T) {
    self.waiting.entry(LogicWake::Event(event)).or_default().push(target);
  }

  /// Returns what `wake` wakes, in the order it was added.
  pub(crate) fn list(&self, wake: &LogicWake) -> &[T] {
    self.waiting.get(wake).map_or(&[], Vec::as_slice)
  }

  /// Returns whether anything waits for an event.
  pub(crate) fn has_events(&self) -> bool {
    self
      .waiting
      .last_key_value()
      .is_some_and(|(wake, _)| matches!(wake, LogicWake::Event(_)))
  }
}
