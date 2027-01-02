use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::Condition;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::rule::rule_kind::RuleKind;

/// A rule of the world: when something happens and its condition holds, it runs its actions.
///
/// One of `on`, `changed`, `every` and `every_game` is what it waits for. Without any, it runs each time its `if`
/// becomes true, and does not run again while that stays true. One that is true as the game first has the rule counts.
#[derive(Debug, Definition)]
#[definition(kind = RuleKind, event = on)]
pub struct RuleDefinition {
  /// Event it runs at, once for each: one of the game's own, such as `death`, or one that a definition declares. Its
  /// `if` reads the fields of the event by their names, and its actions name the entities among them, such as
  /// `subject`.
  pub on: Option<DefinitionReference<EventKind>>,
  /// Facts whose changes run it while its `if` holds, once a tick however many there were: `changed = brought`. What
  /// the `if` reads beside them does not run it, so it may ask for what nothing tells to have changed, such as health.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Time between its runs, in real seconds of play whatever the game clock's speed. A new game's first run comes
  /// after it, not at the start.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
  /// Time between its runs on the game's clock, counted from the start of the game: `every_game = 86400` runs it once a
  /// game day. Time that jumps ahead runs it once however much it passes.
  #[field(above = 0, unit = "game seconds")]
  pub every_game: Option<f32>,
  /// Condition that must hold as the rule runs. Rules run one by one in name order, so it reads what earlier ones did.
  pub r#if: Option<Condition>,
  /// Actions it runs, in order, at least one. Facts they set wake rules on the next tick.
  pub r#do: Vec<GameActionCall>,
  /// Whether it runs its actions once in a game and never again.
  #[field(default = false)]
  pub once: bool,
}
