use xrf_game_definition::Definition;
use xrf_game_navigation::{PatrolRouteType, PatrolRoutes};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Walks an online creature, never the actor, along a patrol from its nearest point. A squad follows its first member
/// in a file.
#[derive(Clone, Debug, Definition)]
pub struct WalkPatrolAction {
  /// Patrol of the played level, by its name there.
  pub patrol: String,
  /// What it does at a dead end.
  #[field(default = "continue")]
  pub route: PatrolRouteType,
}

impl GameAction for WalkPatrolAction {
  const NAME: &'static str = "walk_patrol";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    PatrolRoutes::follow(subject, &self.patrol, self.route, api.context.get_patrol_context())?;

    Ok(())
  }
}
