use std::time::Duration;

use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

/// Update of a binder class (`object_binder:update`), called with its object and the tick's step.
pub type BinderUpdate = dyn Fn(&mut GameObjectApi<'_>, ObjectId, Duration) + Send + Sync;
