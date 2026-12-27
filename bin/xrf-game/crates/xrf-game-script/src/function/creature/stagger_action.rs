use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;

/// Makes an online creature stagger, as enough hits do. A creature that hits never stagger ignores it.
#[derive(Clone, Copy, Debug, Definition)]
pub struct StaggerAction {}

impl GameAction for StaggerAction {
  const NAME: &'static str = "stagger";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> bool {
    api.request(subject, |requests| requests.stagger = true)
  }
}
