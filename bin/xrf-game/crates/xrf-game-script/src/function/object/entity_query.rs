use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;

/// Name of the entity an object is made from, such as `wpn_ak74`.
#[derive(Clone, Copy, Debug, Definition)]
pub struct EntityQuery {}

impl GameValueQuery for EntityQuery {
  const NAME: &'static str = "entity";

  type Subject = ObjectId;

  type Value = String;

  const IS_OPTIONAL: bool = false;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Constant
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<String> {
    context
      .objects
      .get_records()
      .get(subject)
      .map(|record| record.entity.to_string())
  }
}
