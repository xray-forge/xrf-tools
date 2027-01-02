use xrf_error::XrfResult;

use crate::api::game_object_api::GameObjectApi;
use crate::event::script_event::ScriptEvent;

/// Handler called after an event.
pub type EventHandler = dyn Fn(&mut GameObjectApi<'_>, &ScriptEvent) -> XrfResult<()> + Send + Sync;
