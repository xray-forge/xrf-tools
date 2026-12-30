use xrf_game_definition::{Definition, DefinitionChoice, DefinitionKind};

use crate::event::script_event_kind::ScriptEventKind;

/// Kind of event definitions.
#[derive(Clone, Copy, Debug)]
pub struct EventKind;

impl DefinitionKind for EventKind {
  const NAME: &'static str = "event";

  fn list_built_in() -> Vec<&'static str> {
    ScriptEventKind::LIST.iter().map(ScriptEventKind::get_name).collect()
  }
}

/// An event of the world beside the game's own, such as a door that opens for somebody. The action `emit_event` tells
/// it to the rules and state machines that wait for it.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
#[definition(kind = EventKind)]
pub struct EventDefinition {
  /// Names of the parts that entities play in it: `roles = subject, scanner`. A condition and an action of what waits
  /// for the event name each entity so.
  pub roles: Vec<String>,
}
