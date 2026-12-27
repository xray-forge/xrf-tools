use xrf_collections::{BTreeSet, HashMap};

use crate::logic::trace::logic_id::LogicId;

/// Deadline of a rule or a transition.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct LogicTimer {
  /// First, as timers are sorted by it.
  tick: u64,
  id: LogicId,
}

/// Next tick at which time wakes each rule and transition that waits for one, so waiting costs nothing until then.
///
/// They follow from the definitions and the states of the state machines: neither saved nor digested, and queued again
/// after a load.
#[derive(Clone, Debug, Default)]
pub struct LogicTimers {
  queue: BTreeSet<LogicTimer>,
  /// Tick of each in the queue, which holds each once.
  deadlines: HashMap<LogicId, u64>,
  /// Whether those that waited at the start or the load are in.
  pub(crate) is_built: bool,
}

impl LogicTimers {
  /// Has time wake `id` at `deadline`, or not at all, in place of what it waited for before.
  pub(crate) fn set(&mut self, id: LogicId, deadline: Option<u64>) {
    if let Some(tick) = self.deadlines.remove(&id) {
      self.queue.remove(&LogicTimer { tick, id });
    }

    if let Some(tick) = deadline {
      self.deadlines.insert(id, tick);
      self.queue.insert(LogicTimer { tick, id });
    }
  }

  /// Takes what is due by `tick`.
  pub(crate) fn take_due(&mut self, tick: u64) -> Vec<LogicId> {
    let mut due: Vec<LogicId> = Vec::new();

    while let Some(timer) = self.queue.first().copied()
      && timer.tick <= tick
    {
      self.queue.pop_first();
      self.deadlines.remove(&timer.id);
      due.push(timer.id);
    }

    due
  }
}
