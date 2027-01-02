use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;

/// Action with the parameters of one call, run on an object.
pub(crate) type BoundAction =
  dyn Fn(&mut GameObjectApi<'_>, Option<ObjectId>) -> Result<(), GameActionError> + Send + Sync;
