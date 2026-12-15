use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_ask::GameSaveAsk;

/// What `save` takes: the name to save as, the rest of the line, the next quick save with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSaveArguments {
  /// The name to save as, spaces and all; the next of three quick saves with none
  #[argument(rest)]
  pub(crate) name: Option<String>,
}

/// `save [name]`: asks play to save the running game under the name given, the next quick save by default, answering
/// once written. Shipping, as the quick save key and the saves window run it.
pub(crate) struct GameSaveCommand;

impl CommandDeclaration for GameSaveCommand {
  const NAME: &'static str = "save";
  const ABOUT: &'static str = "saves the running game as name, or as the next of three quick saves";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameSaveArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSaveCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameSaveArguments) -> ConsoleReply {
    let name: Option<SaveName> = match GameSaveCommands::read_name(arguments.name.as_deref()) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    let (reply, answer): (Sender<GameSaveAnswer>, Receiver<GameSaveAnswer>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::Save(GameSaveAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameSaveAnswer| match answer {
      Ok(written) => ConsoleAnswer::succeed(written.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("The game was not saved: {reason}")),
    })
  }
}
