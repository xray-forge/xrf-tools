use xrf_game_definition::Definition;

use crate::event::script_event_kind::ScriptEventKind;

/// What a rule waits for: one of these.
#[derive(Clone, Copy, Debug, Definition)]
pub struct RuleWhen {
  /// Event the rule runs at, once for each. Its `if` and its actions may name the event's `subject`, and who caused it
  /// where the event says.
  pub event: Option<ScriptEventKind>,
  /// Time between its runs, in real seconds of play whatever the game clock's speed. A new game's first run comes
  /// after it, not at the start.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
}
