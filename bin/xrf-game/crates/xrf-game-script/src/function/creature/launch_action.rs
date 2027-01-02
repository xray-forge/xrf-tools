use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::velocity_space::VelocitySpace;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Launches an online creature off the ground, as a jump or a blast does.
#[derive(Clone, Copy, Debug, Definition)]
pub struct LaunchAction {
  /// Change of its velocity.
  #[field(min = -50, max = 50, unit = "metres a second")]
  pub velocity: Vec3,
  /// Axes of the velocity.
  #[field(default = "world")]
  pub space: VelocitySpace,
}

impl GameAction for LaunchAction {
  const NAME: &'static str = "launch";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let velocity: Vec3 = self.space.to_world(self.velocity, api.get_heading(subject));

    api.request(subject, |requests| requests.add_launch(velocity))?;

    Ok(())
  }
}
