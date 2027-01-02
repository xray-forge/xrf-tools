use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;

/// Health of a creature, up to 1 for full health. Nothing tells when it changes, so what
/// reads it needs `on`, `changed`, `every` or `every_game`.
#[derive(Clone, Copy, Debug, Definition)]
pub struct HealthQuery {}

impl GameValueQuery for HealthQuery {
  const NAME: &'static str = "health";

  type Subject = ObjectId;

  type Value = f32;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Untracked
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<f32> {
    context
      .objects
      .get_creatures()
      .get(subject)
      .map(|creature| creature.health)
  }
}
