use xrf_collections::{BTreeSet, HashMap};

use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_deadline::LogicDeadline;
use crate::logic::wake::logic_moment::LogicMoment;

/// Next time at which each rule and transition that waits for one is woken, so waiting costs nothing until then.
///
/// They follow from the definitions and the states of the state machines: neither saved nor digested, and queued again
/// after a load.
#[derive(Clone, Debug, Default)]
pub struct LogicTimers {
  /// What waits for a tick, the next first.
  play: BTreeSet<(u64, LogicId)>,
  /// What waits for a game time, in milliseconds, the next first.
  game: BTreeSet<(u64, LogicId)>,
  /// Deadline of each in the queues, which hold each once.
  deadlines: HashMap<LogicId, LogicDeadline>,
  /// Whether those that waited at the start or the load are in.
  pub(crate) is_built: bool,
}

impl LogicTimers {
  /// Has time wake `id` at `deadline`, or not at all, in place of what it waited for before.
  pub(crate) fn set(&mut self, id: LogicId, deadline: Option<LogicDeadline>) {
    if let Some(LogicDeadline { clock, at }) = self.deadlines.remove(&id) {
      self.get_queue(clock).remove(&(at, id));
    }

    if let Some(deadline) = deadline {
      self.deadlines.insert(id, deadline);
      self.get_queue(deadline.clock).insert((deadline.at, id));
    }
  }

  /// Takes what is due by `now`.
  pub(crate) fn take_due(&mut self, now: LogicMoment) -> Vec<LogicId> {
    let mut due: Vec<LogicId> = Vec::new();

    for clock in [LogicClock::Play, LogicClock::Game] {
      while let Some((at, id)) = self.get_queue(clock).first().copied()
        && now.has_reached(LogicDeadline { clock, at })
      {
        self.get_queue(clock).pop_first();
        self.deadlines.remove(&id);
        due.push(id);
      }
    }

    due
  }

  fn get_queue(&mut self, clock: LogicClock) -> &mut BTreeSet<(u64, LogicId)> {
    match clock {
      LogicClock::Play => &mut self.play,
      LogicClock::Game => &mut self.game,
    }
  }
}
