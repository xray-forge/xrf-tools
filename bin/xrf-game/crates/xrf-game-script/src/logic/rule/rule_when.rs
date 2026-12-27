use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_facts::FactKind;

use crate::event::script_event_kind::ScriptEventKind;

/// What a rule waits for: one of these.
#[derive(Clone, Debug, Definition)]
pub struct RuleWhen {
  /// Facts, each change of which runs the rule while its `if` holds: `changed = brought`. What the `if` reads beside
  /// them does not run it, so it may ask for what nothing tells to have changed, such as health.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Event the rule runs at, once for each. Its `if` and its actions may name the event's `subject`, and who caused it
  /// where the event says.
  pub event: Option<ScriptEventKind>,
  /// Time between its runs, in real seconds of play whatever the game clock's speed. A new game's first run comes
  /// after it, not at the start.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
}
