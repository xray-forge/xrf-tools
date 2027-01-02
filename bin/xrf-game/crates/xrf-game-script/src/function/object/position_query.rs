use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;

/// Position of an object in its level, in metres.
#[derive(Clone, Copy, Debug, Definition)]
pub struct PositionQuery {}

impl GameValueQuery for PositionQuery {
  const NAME: &'static str = "position";

  type Subject = ObjectId;

  type Value = Vec3;

  const IS_OPTIONAL: bool = false;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Untracked
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<Vec3> {
    context.objects.get_records().get(subject).map(|record| record.position)
  }
}
