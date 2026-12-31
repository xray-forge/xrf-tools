use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

/// Action with the parameters of one call, run on an entity; `false` when the change is not made.
pub(crate) type BoundAction = dyn Fn(&mut GameObjectApi<'_>, Option<ObjectId>) -> bool + Send + Sync;
