use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::function::game_action::GameAction;

/// Knocks an online creature down: it falls limp, thrown with a velocity.
#[derive(Clone, Copy, Debug, Definition)]
pub struct KnockDownAction {
  /// Change of its velocity, in world axes.
  #[field(unit = "metres a second")]
  pub velocity: Vec3,
}

impl GameAction for KnockDownAction {
  const NAME: &'static str = "knock_down";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> bool {
    api.request(subject, |requests| requests.knockdown = Some(self.velocity))
  }
}
