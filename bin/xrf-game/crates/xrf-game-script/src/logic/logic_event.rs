use xrf_game_expression::ExpressionRoles;

use crate::event::script_event_kind::ScriptEventKind;
use crate::event::script_object_event::ScriptObjectEvent;

/// Event as rules and state machines hear it: its kind and the entities it concerns.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogicEvent {
  pub kind: ScriptEventKind,
  /// Some of [`ScriptEventKind::get_roles`].
  pub roles: ExpressionRoles,
}

impl From<&ScriptObjectEvent> for LogicEvent {
  fn from(told: &ScriptObjectEvent) -> Self {
    Self {
      kind: told.event.get_kind(),
      roles: told.get_roles(),
    }
  }
}
