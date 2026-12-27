use xrf_game_objects::ObjectId;

use crate::callback::script_event::ScriptEvent;

/// Script event with the object it fires on.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptObjectEvent {
  pub object: ObjectId,
  pub event: ScriptEvent,
}
