use xrf_game_definition::{Definition, DefinitionKind};

/// Kind of event definitions.
#[derive(Clone, Copy, Debug)]
pub struct EventKind;

impl DefinitionKind for EventKind {
  const NAME: &'static str = "event";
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
