use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::Condition;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;

/// What an objective waits for, written as for a transition.
///
/// One of `on`, `changed`, `after`, `after_game`, `every` and `every_game`. Without any, its `if` is evaluated as the
/// state is entered, and then each time a fact or the state of a state machine that it reads changes.
#[derive(Debug, Definition)]
#[definition(event = on)]
pub struct TriggerDefinition {
  /// Event it is evaluated at. Its `if` reads what the event tells, as `event.killer`.
  pub on: Option<DefinitionReference<EventKind>>,
  /// Facts at whose changes alone it is evaluated once the state is entered.
  pub changed: Vec<DefinitionReference<FactKind>>,
  /// Time in the state after which it may hold, in real seconds of play.
  #[field(above = 0, unit = "seconds")]
  pub after: Option<f32>,
  /// Time in the state after which it may hold, on the game's clock.
  #[field(above = 0, unit = "game seconds")]
  pub after_game: Option<f32>,
  /// Time between evaluations, in real seconds of play from entering the state.
  #[field(above = 0, unit = "seconds")]
  pub every: Option<f32>,
  /// Time between evaluations, on the game's clock.
  #[field(above = 0, unit = "game seconds")]
  pub every_game: Option<f32>,
  /// Condition that must hold.
  pub r#if: Option<Condition>,
}
