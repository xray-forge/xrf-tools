use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_server_saves::GameServerSaves;

/// What `saves delete` takes: the save to delete, the rest of the line.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameSavesDeleteArguments {
  /// The save to delete, spaces and all
  #[argument(rest)]
  pub name: String,
}

/// `saves delete <name>`, a verb of the saves group: deletes a save of the run's and its backup, answering once gone.
/// Release, as the saves window runs it.
pub struct GameSavesDeleteCommand;

impl CommandDeclaration for GameSavesDeleteCommand {
  const NAME: &'static str = "delete";
  const GROUP: Option<&'static str> = Some(GameSaveCommands::SAVES);
  const ABOUT: &'static str = "deletes save name and its backup";

  type Availability = Release;
  type Arguments = GameSavesDeleteArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameSavesDeleteCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameSavesDeleteArguments) -> ConsoleReply {
    let name: SaveName = match GameSaveCommands::read_name(Some(&arguments.name)) {
      Ok(Some(name)) => name,
      Ok(None) => return ConsoleReply::Now(ConsoleAnswer::fail("Name the save to delete")),
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let saves: &GameServerSaves = match GameSaveCommands::require_saves(line, "No save was deleted") {
      Ok(saves) => saves,
      Err(refused) => return refused,
    };
    let (reply, answer): (Sender<GameSaveDeleteAnswer>, Receiver<GameSaveDeleteAnswer>) = mpsc::channel();

    saves.delete(name, reply);

    ConsoleReply::later(answer, |answer: GameSaveDeleteAnswer| match answer {
      Ok(name) => ConsoleAnswer::succeed(vec![format!("Deleted '{name}'")]),
      Err(reason) => ConsoleAnswer::fail(format!("No save was deleted: {reason}")),
    })
  }
}
