use xrf_game_definition::{DefinitionChoice, DefinitionKind};

use crate::event::script_event_kind::ScriptEventKind;

/// Kind of event definitions.
#[derive(Clone, Copy, Debug)]
pub struct EventKind;

impl DefinitionKind for EventKind {
  const NAME: &'static str = "event";

  const IS_LOGIC: bool = true;

  fn list_built_in() -> Vec<&'static str> {
    ScriptEventKind::LIST.iter().map(ScriptEventKind::get_name).collect()
  }
}
