use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;

/// What `saves delete` takes: the save to delete, the rest of the line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSavesDeleteArguments {
  /// The save to delete, spaces and all
  #[argument(rest)]
  pub(crate) name: String,
}

/// `saves delete <name>`, a verb of the saves group: asks play to delete a save and its backup, answering once gone.
/// Shipping, as the saves window runs it.
pub(crate) struct GameSavesDeleteCommand;

impl CommandDeclaration for GameSavesDeleteCommand {
  const NAME: &'static str = "delete";
  const GROUP: Option<&'static str> = Some(GameSaveCommands::SAVES);
  const ABOUT: &'static str = "deletes save name and its backup";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameSavesDeleteArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSavesDeleteCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameSavesDeleteArguments) -> ConsoleReply {
    let name: SaveName = match GameSaveCommands::read_name(Some(&arguments.name)) {
      Ok(Some(name)) => name,
      Ok(None) => return ConsoleReply::Now(ConsoleAnswer::fail("Name the save to delete")),
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let (reply, answer): (Sender<GameSaveDeleteAnswer>, Receiver<GameSaveDeleteAnswer>) = mpsc::channel();

    state
      .effects
      .push(GameConsoleEffect::DeleteSave(GameSaveDeleteAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameSaveDeleteAnswer| match answer {
      Ok(name) => ConsoleAnswer::succeed(vec![format!("Deleted '{name}'")]),
      Err(reason) => ConsoleAnswer::fail(format!("No save was deleted: {reason}")),
    })
  }
}
