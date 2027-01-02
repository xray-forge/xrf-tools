use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::{GameFindRead, GameStateMachineRead};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `state_machine`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlStateMachineArguments {
  /// Name of the state machine, as `state_machines` lists it. A quest started with parameters has a number in its name,
  /// as `bring_item#12`
  #[argument(most = GameFindRead::MOST_TEXT_CHARS)]
  pub(crate) name: String,
  /// Id of the object it runs for, as `state_machines` lists it; its graph alone without it
  pub(crate) subject: Option<u64>,
}

/// `state_machine`: one state machine as a graph, as its panel draws it.
pub(crate) struct GameControlStateMachineRead;

impl CommandDeclaration for GameControlStateMachineRead {
  const NAME: &'static str = "state_machine";
  const ABOUT: &'static str = "graph of one state machine, by its name from `state_machines`: its states, its transitions \
    and what each waits for, where it stands, and the state machines it reads and starts";

  type Availability = Release;
  type Arguments = GameControlStateMachineArguments;
}

impl GameReadDeclaration for GameControlStateMachineRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlStateMachineArguments) -> GameReadReply {
    let GameControlStateMachineArguments { name, subject } = arguments;

    line.ask(GameStateMachineRead { name, subject }, |report| match report {
      Ok(reading) => GameReadReply::encode(&reading),
      Err(error) => Err(error.to_string()),
    })
  }
}
