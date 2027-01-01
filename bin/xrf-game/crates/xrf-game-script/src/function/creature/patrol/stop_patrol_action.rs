use xrf_game_definition::Definition;
use xrf_game_navigation::PatrolRoutes;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Ends the patrol walk of a creature or a squad where it stands. One that walks none is left as it is.
#[derive(Clone, Copy, Debug, Definition)]
pub struct StopPatrolAction {}

impl GameAction for StopPatrolAction {
  const NAME: &'static str = "stop_patrol";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    PatrolRoutes::stop(subject, api.context.get_patrol_context())?;

    Ok(())
  }
}
