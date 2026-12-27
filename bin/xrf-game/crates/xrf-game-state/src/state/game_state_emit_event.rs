use xrf_game_expression::{ExpressionRole, ExpressionRoles};
use xrf_game_objects::ObjectId;
use xrf_game_script::LogicEvent;

use crate::state::game_emit_event_command::GameEmitEventCommand;
use crate::state::game_emit_event_error::GameEmitEventError;
use crate::state::game_state::GameState;

impl GameState {
  /// Emits the event of `command` for the rules and state machines of the coming step. Nothing else of the game
  /// changes: nobody dies of a death emitted, and no script callback hears it.
  ///
  /// # Errors
  ///
  /// Returns an error and emits nothing when it names an object that is not in the game or that the event has no role
  /// for, and when nothing waits for it.
  pub(crate) fn emit_event(&mut self, command: GameEmitEventCommand) -> Result<(), GameEmitEventError> {
    let GameEmitEventCommand { event, subject, other } = command;
    let find = |object: u64| {
      ObjectId::of_raw(object)
        .filter(|id| self.world.objects.get_records().contains(*id))
        .ok_or(GameEmitEventError::ObjectNotFound { object })
    };
    let mut roles: ExpressionRoles = ExpressionRoles {
      subject: Some(find(subject)?),
      ..ExpressionRoles::default()
    };

    if let Some(other) = other {
      let role: ExpressionRole = event
        .get_other_role()
        .ok_or(GameEmitEventError::NoOtherRole { event })?;

      roles.set(role, find(other)?);
    }

    if !self.static_data.world_rules.waits_for(event) && !self.static_data.state_machines.waits_for(event) {
      return Err(GameEmitEventError::NoListener { event });
    }

    self.emitted_events.push(LogicEvent { kind: event, roles });

    Ok(())
  }
}
