use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;

/// Trigger that a rule waits for: one of these.
#[derive(Clone, Debug, Definition)]
pub struct RuleWhen {
  /// Facts whose changes run the rule while its `if` holds, once a tick however many there were: `changed = brought`.
  /// What the `if` reads beside them does not run it, so it may ask for what nothing tells to have changed, such as
  /// health.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Event the rule runs at, once for each: one of the game's own, such as `death`, or one that a definition declares.
  /// Its `if` and its actions may name the event's entities by their roles, such as `subject`.
  pub event: Option<DefinitionReference<EventKind>>,
  /// Time between its runs, in real seconds of play whatever the game clock's speed. A new game's first run comes
  /// after it, not at the start.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
}
