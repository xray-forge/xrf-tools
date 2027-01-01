use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::event::script_event::ScriptEvent;

/// Handler called after an event, with the object the event is about.
pub type EventHandler = dyn Fn(&mut GameObjectApi<'_>, ObjectId, &ScriptEvent) -> XrfResult<()> + Send + Sync;
