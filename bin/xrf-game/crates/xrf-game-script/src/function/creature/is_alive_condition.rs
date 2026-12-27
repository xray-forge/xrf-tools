use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_condition::GameCondition;

/// Whether a creature has health left. False for an object that is no creature.
#[derive(Clone, Copy, Debug, Definition)]
pub struct IsAliveCondition {}

impl GameCondition for IsAliveCondition {
  const NAME: &'static str = "is_alive";

  type Subject = ObjectId;

  fn holds(&self, api: &GameObjectApi<'_>, subject: ObjectId) -> bool {
    api.context.objects.is_alive(subject)
  }
}
