use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::logic::wake::world_read::WorldRead;
use crate::value::script_object_type::ScriptObjectType;

/// Whether a creature has health left. False for an object that is no creature.
#[derive(Clone, Copy, Debug, Definition)]
pub struct IsAliveCondition {}

impl GameCondition for IsAliveCondition {
  const NAME: &'static str = "is_alive";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::Life)
  }

  fn holds(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> bool {
    context.objects.is_alive(subject)
  }
}
