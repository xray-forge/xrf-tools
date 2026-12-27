use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::wake::world_change::WorldChange;

/// What woke a rule or a transition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogicCause {
  /// The game first had the rule.
  Start,
  /// A load found its definition, or that of a fact it reads, changed since the save.
  Redefined,
  /// An action, a command or the start of the game asked for the state machine's state.
  Request,
  /// The state machine entered the state that the transition leaves.
  Entered,
  /// Something it waits for changed, the first of those that did.
  Changed(WorldChange),
  /// The time it waits for in the state passed.
  After,
  Interval,
  Event(ScriptEventKind),
}
