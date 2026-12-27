use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{StateMachineDefinitions, StateMachineError};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;
use crate::read::logic::state_machine::game_state_machine_reading::GameStateMachineReading;

/// Read of the state machine `name`: its graph and where it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameStateMachineRead {
  pub name: String,
}

impl GameRead for GameStateMachineRead {
  type Report = Result<GameStateMachineReading, StateMachineError>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report {
    let definitions: &StateMachineDefinitions = &stepper.get_state().static_data.state_machines;

    match definitions
      .find(&self.name)
      .and_then(|id| Some((id, definitions.get(id)?)))
    {
      Some((id, declared)) => Ok(GameStateMachineReading::read(stepper, id, declared)),
      None => Err(StateMachineError::Undeclared {
        closest: definitions.find_closest(&self.name).map(String::from),
        state_machine: self.name,
      }),
    }
  }

  fn describe(report: Self::Report) -> ConsoleAnswer {
    match report {
      Ok(reading) => ConsoleAnswer::succeed(reading.describe()),
      Err(error) => ConsoleAnswer::fail(error.to_string()),
    }
  }
}
