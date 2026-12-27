use xrf_collections::BTreeSet;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// Tick at which a state machine is looked at for its times.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct StateMachineTimer {
  /// First, as timers are sorted by it.
  tick: u64,
  state_machine: StateMachineId,
}

/// Ticks at which the state machines that wait for a time are next looked at, so a waiting state machine costs nothing
/// until then.
///
/// They follow from the states of the state machines: neither saved nor digested, and built again after a load.
#[derive(Clone, Debug, Default)]
pub struct StateMachineTimers {
  timers: BTreeSet<StateMachineTimer>,
  /// Whether the timers of the state machines that run already are in.
  pub(crate) is_built: bool,
}

impl StateMachineTimers {
  /// Adds a look at `state_machine` at `tick`. One left from an earlier state stays, and finds nothing due.
  pub(crate) fn add(&mut self, state_machine: StateMachineId, tick: u64) {
    self.timers.insert(StateMachineTimer { tick, state_machine });
  }

  /// Takes the state machines to look at by `tick`.
  pub(crate) fn take_due(&mut self, tick: u64) -> Vec<StateMachineId> {
    let mut due: Vec<StateMachineId> = Vec::new();

    while let Some(timer) = self.timers.first().copied()
      && timer.tick <= tick
    {
      self.timers.pop_first();
      due.push(timer.state_machine);
    }

    due
  }
}
