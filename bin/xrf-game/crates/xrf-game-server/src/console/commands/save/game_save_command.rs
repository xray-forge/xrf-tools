use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_save_answer::GameSaveAnswer;

/// Arguments of `save`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameSaveArguments {
  /// Name of the save, which may contain spaces; the next of three quick saves by default
  #[argument(rest)]
  pub name: Option<String>,
}

/// `save [name]`: saves the running game under a name, or as the next quick save, and answers once the file is written.
/// Refused when the run keeps no saves, no game is played, a save is being loaded, or another is still being written.
/// Available in release runs.
pub struct GameSaveCommand;

impl GameSaveCommand {
  /// Reason a save is refused when no game is open or one is loading.
  pub(crate) const NOT_PLAYED: &'static str = "a save waits for a game played, with no load running";

  /// Describes `answer` as the console's.
  fn describe(answer: GameSaveAnswer) -> ConsoleAnswer {
    match answer {
      Ok(written) => ConsoleAnswer::succeed(written.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("The game was not saved: {reason}")),
    }
  }
}

impl CommandDeclaration for GameSaveCommand {
  const NAME: &'static str = "save";
  const ABOUT: &'static str = "saves the running game under a name, or as the next of three quick saves";

  type Availability = Release;
  type Arguments = GameSaveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameSaveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameSaveArguments) -> ConsoleReply {
    let name: Option<SaveName> = match GameSaveCommands::read_name(arguments.name.as_deref()) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let Some(game) = line.game else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    };
    let Some(saves) = line.saves else {
      return ConsoleReply::Now(Self::describe(Err(String::from(GameServerLine::NO_SAVES))));
    };

    if !line.is_played {
      return ConsoleReply::Now(Self::describe(Err(String::from(Self::NOT_PLAYED))));
    }

    ConsoleReply::later(saves.save(game, name, line.frame.take()), Self::describe)
  }
}
