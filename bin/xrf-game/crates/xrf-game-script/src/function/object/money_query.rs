use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_value_query::GameValueQuery;
use crate::logic::wake::world_read::WorldRead;

/// Money that an object has, 0 for one without an inventory.
#[derive(Clone, Debug, Definition)]
pub struct MoneyQuery {}

impl GameValueQuery for MoneyQuery {
  const NAME: &'static str = "money";

  type Subject = ObjectId;

  type Value = u32;

  const IS_OPTIONAL: bool = false;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::Money)
  }

  fn find(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> Option<u32> {
    context.objects.get_records().get(subject)?;

    Some(context.money.get(subject))
  }
}
