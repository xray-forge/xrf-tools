use xrf_game_expression::ExpressionRoles;
use xrf_game_objects::ObjectId;

use crate::event::script_event::ScriptEvent;

/// Script event with the object it fires on.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptObjectEvent {
  pub object: ObjectId,
  pub event: ScriptEvent,
}

impl ScriptObjectEvent {
  /// Returns the entities it concerns by their role, some of [`ScriptEventKind::get_roles`].
  ///
  /// [`ScriptEventKind::get_roles`]: crate::ScriptEventKind::get_roles
  pub fn get_roles(&self) -> ExpressionRoles {
    let subject: Option<ObjectId> = Some(self.object);

    match self.event {
      ScriptEvent::Hit { who, .. } => ExpressionRoles {
        subject,
        attacker: Some(who),
        ..ExpressionRoles::default()
      },
      ScriptEvent::Death { killer } => ExpressionRoles {
        subject,
        killer,
        ..ExpressionRoles::default()
      },
      ScriptEvent::WeaponFired { .. } | ScriptEvent::WeaponJammed { .. } => ExpressionRoles {
        subject,
        ..ExpressionRoles::default()
      },
    }
  }
}
