use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;

/// Launches an online creature off the ground, as a jump or a blast does.
#[derive(Clone, Copy, Debug, Definition)]
pub struct LaunchAction {
  /// Change of its velocity, in world axes.
  #[field(unit = "metres a second")]
  pub velocity: Vec3,
}

impl GameAction for LaunchAction {
  const NAME: &'static str = "launch";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> bool {
    api.request(subject, |requests| requests.launch = Some(self.velocity))
  }
}
