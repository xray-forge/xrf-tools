use xrf_game_facts::FactId;

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// What woke a rule or a transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogicCause {
  /// The game first had the rule.
  Start,
  /// An action, a command or the start of the game asked for the state machine's state.
  Request,
  /// The state machine entered the state that the transition leaves.
  Entered,
  /// This fact changed, the first of those it reads that did.
  Fact(FactId),
  /// This state machine entered a state, the first of those it reads that did.
  StateMachine(StateMachineId),
  /// The time it waits for in the state passed.
  After,
  Interval,
  Event(ScriptEventKind),
}
