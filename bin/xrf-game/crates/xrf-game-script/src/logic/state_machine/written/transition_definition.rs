use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::Condition;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::quest::written::rewards_definition::RewardsDefinition;

/// A transition to another state.
///
/// One of `on`, `changed`, `after`, `after_game`, `every` and `every_game` is what it waits for. Without any, it is
/// evaluated as the state is entered, and then each time a fact or the state of a state machine that its `if` reads
/// changes.
#[derive(Debug, Definition)]
#[definition(event = on)]
pub struct TransitionDefinition {
  /// Event it is evaluated at: one of the game's own, such as `death`, or one that a definition declares. Its `if`
  /// reads the fields of the event by their names, and its actions name the entities among them, such as `subject`.
  pub on: Option<DefinitionReference<EventKind>>,
  /// Facts at whose changes it is evaluated, once a tick however many there were: `changed = brought`. What its `if`
  /// reads beside them does not wake it, so it may ask for what nothing tells to have changed, such as health.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Time in the state after which it may be taken, in real seconds of play. If its `if` does not hold then, a later
  /// change of what that reads takes it.
  #[field(above = 0, unit = "seconds")]
  pub after: Option<f32>,
  /// Time in the state after which it may be taken, as for `after`, but on the game's clock, which runs faster and may
  /// jump ahead: `after_game = 7200` is two hours of the game.
  #[field(above = 0, unit = "game seconds")]
  pub after_game: Option<f32>,
  /// Time between evaluations, in real seconds of play from entering the state. It is for a condition on what nothing
  /// tells to have changed, such as health.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
  /// Time between evaluations, as for `every`, but on the game's clock. Time that jumps ahead evaluates it once.
  #[field(above = 0, unit = "game seconds")]
  pub every_game: Option<f32>,
  /// Condition that must hold for the transition to be taken.
  pub r#if: Option<Condition>,
  /// State it leads to, which may be the same one, entered anew.
  pub to: String,
  /// Priority over others: of transitions that could be taken at once, one of a higher priority is.
  #[field(default = 0)]
  pub priority: u8,
  /// What the player gets as it is taken, before its actions, in place of all that the quest's own `rewards` give. Only
  /// a transition of a quest to `done`, `failed` or `cancelled` has them; give anything else by `do`. `rewards.money =
  /// 0` pays nothing.
  pub rewards: Option<RewardsDefinition>,
  /// Actions it runs as it is taken, in order, before those of the state it leads to.
  pub r#do: Vec<GameActionCall>,
}
