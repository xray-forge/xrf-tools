use xrf_game_definition::{Definition, DefinitionNamedValues};

use crate::event::declaration::event_field_type::EventFieldType;
use crate::event::declaration::event_kind::EventKind;

/// An event of the world beside the game's own, such as a door that opens for somebody. The action `emit_event` tells
/// it to the rules, the state machines and the script handlers that wait for it.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
#[definition(kind = EventKind)]
pub struct EventDefinition {
  /// What it tells, each under a name with its type: `fields = { subject = entity, strength = number }`. A `?` before
  /// the type says that the field may hold nothing. Conditions and actions of what waits for the event read each by
  /// its name. An entity named `subject` is whom or what the event is about.
  pub fields: DefinitionNamedValues<EventFieldType>,
}
