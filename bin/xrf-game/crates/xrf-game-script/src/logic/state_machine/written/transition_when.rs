use xrf_game_definition::Definition;

use crate::event::script_event_kind::ScriptEventKind;

/// What a transition waits for: one of these.
#[derive(Clone, Copy, Debug, Definition)]
pub struct TransitionWhen {
  /// Event it is evaluated at. Its `if` and its actions may name the event's `subject`, and who caused it where the
  /// event says.
  pub event: Option<ScriptEventKind>,
  /// Time in the state after which it may be taken, in real seconds of play. If its `if` does not hold then, a later
  /// change of what that reads takes it.
  #[field(above = 0, unit = "seconds")]
  pub after: Option<f32>,
  /// Time between evaluations, in real seconds of play from entering the state. It is for a condition that reads no
  /// fact, such as how many items the actor holds.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
}
