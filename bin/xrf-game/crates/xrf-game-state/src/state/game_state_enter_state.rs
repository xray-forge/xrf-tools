use xrf_game_objects::ObjectId;
use xrf_game_script::{StateMachineDefinitions, StateMachineError, StateMachineInstanceId};

use crate::state::game_enter_state_command::GameEnterStateCommand;
use crate::state::game_state::GameState;

impl GameState {
  /// Makes the state machine of `command` enter its state on the next tick.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing changed, when no definition declares the state machine, it has no such state, or
  /// its subject is missing, not there or one too many.
  pub(crate) fn enter_state(&mut self, command: GameEnterStateCommand) -> Result<(), StateMachineError> {
    let GameEnterStateCommand {
      state_machine,
      subject,
      state,
    } = command;
    let definitions: &StateMachineDefinitions = &self.static_data.state_machines;
    let subject: Option<ObjectId> = subject
      .map(|raw| {
        ObjectId::of_raw(raw)
          .filter(|id| self.world.objects.get_records().contains(*id))
          .ok_or(StateMachineError::SubjectNotFound { subject: raw })
      })
      .transpose()?;
    let id: StateMachineInstanceId = definitions.find_instance(&state_machine, subject)?;

    self.progress.state_machines.request(definitions, id, state.as_deref())
  }
}
