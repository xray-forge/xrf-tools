use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  DeclaredStateMachine, StateMachineDefinitions, StateMachineError, StateMachineId, StateMachineInstanceId,
};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::state_machine::game_state_machine_reading::GameStateMachineReading;

/// Read of the state machine `name`: its graph, and where it stands for `subject`, a raw id, if it runs for one. A
/// quest started with parameters is named with its number, as `bring_item#12`, and without it is its graph alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameStateMachineRead {
  pub name: String,
  pub subject: Option<u64>,
}

impl GameRead for GameStateMachineRead {
  type Report = Result<GameStateMachineReading, StateMachineError>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let definitions: &StateMachineDefinitions = &stepper.get_state().static_data.state_machines;
    let (name, number): (&str, Option<u32>) = StateMachineInstanceId::split_name(&self.name);
    let (state_machine, declared): (StateMachineId, &DeclaredStateMachine) = definitions.find_declared(name)?;
    let subject: Option<ObjectId> = match self.subject {
      Some(subject) => Some(
        stepper
          .get_state()
          .world
          .objects
          .find_by_raw(subject)
          .ok_or(StateMachineError::SubjectNotFound { subject })?,
      ),
      None => None,
    };

    if subject.is_some() && !declared.has_subject {
      return Err(StateMachineError::UnexpectedSubject {
        form: declared.form,
        state_machine: self.name,
      });
    }

    // One that runs for a subject and is given none is shown as its graph alone, in no state.
    let id: StateMachineInstanceId = StateMachineInstanceId {
      state_machine,
      subject,
      number,
    };

    if number.is_some() && stepper.get_state().progress.state_machines.get(id).is_none() {
      return Err(StateMachineError::QuestNotRunning { quest: self.name });
    }

    Ok(GameStateMachineReading::read(stepper, id, declared))
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(reading) => ConsoleAnswer::succeed(reading.describe()),
      Err(error) => ConsoleAnswer::fail(error.to_string()),
    }
  }
}
