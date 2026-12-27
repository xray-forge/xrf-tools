use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// Change of the game that wakes the rules and transitions waiting for it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum LogicWake {
  /// The fact of this number changed.
  Fact(u32),
  /// The state machine entered a state.
  StateMachine(StateMachineId),
  /// Somebody came to hold more or fewer items of this name, in lowercase.
  Items(String),
  /// Somebody entered or exited the volume of this name, in lowercase.
  Volume(String),
  /// An event of this kind. Last, as `LogicIndex::has_events` looks for it at the end.
  Event(ScriptEventKind),
}
