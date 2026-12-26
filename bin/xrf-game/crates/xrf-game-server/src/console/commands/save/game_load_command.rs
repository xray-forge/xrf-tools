use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_server_saves::GameServerSaves;

/// Arguments of `load`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameLoadArguments {
  /// Name of the save, which may contain spaces; the last save written by default
  #[argument(rest)]
  pub name: Option<String>,
}

/// `load [name]`: reads a save, the last written by default, and answers once the server's next pump has put it in
/// place or begun to open it. Available in release runs.
pub struct GameLoadCommand;

impl CommandDeclaration for GameLoadCommand {
  const NAME: &'static str = "load";
  const ABOUT: &'static str = "loads a save by name, or the last one written, as X-Ray's load_last_save. A running \
    game on the save's level is replaced in place; otherwise the game starts from its spawn";

  type Availability = Release;
  type Arguments = GameLoadArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLoadCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLoadArguments) -> ConsoleReply {
    let name: Option<SaveName> = match GameSaveCommands::read_name(arguments.name.as_deref()) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let saves: &GameServerSaves = match GameSaveCommands::require_saves(line, "No save was loaded") {
      Ok(saves) => saves,
      Err(refused) => return refused,
    };
    let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

    saves.read(name, reply);

    ConsoleReply::later(answer, |answer: GameLoadAnswer| match answer {
      Ok(outcome) => ConsoleAnswer::succeed(outcome.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No save was loaded: {reason}")),
    })
  }
}
