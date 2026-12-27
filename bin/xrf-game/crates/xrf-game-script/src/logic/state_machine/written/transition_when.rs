use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_facts::FactKind;

use crate::event::script_event_kind::ScriptEventKind;

/// What a transition waits for: one of these.
#[derive(Clone, Debug, Definition)]
pub struct TransitionWhen {
  /// Facts, at each change of which it is evaluated: `changed = brought`. What its `if` reads beside them does not wake
  /// it, so it may ask for what nothing tells to have changed, such as health.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Event it is evaluated at. Its `if` and its actions may name the event's `subject`, and who caused it where the
  /// event says.
  pub event: Option<ScriptEventKind>,
  /// Time in the state after which it may be taken, in real seconds of play. If its `if` does not hold then, a later
  /// change of what that reads takes it.
  #[field(above = 0, unit = "seconds")]
  pub after: Option<f32>,
  /// Time between evaluations, in real seconds of play from entering the state. It is for a condition on what nothing
  /// tells to have changed, such as health.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
}
