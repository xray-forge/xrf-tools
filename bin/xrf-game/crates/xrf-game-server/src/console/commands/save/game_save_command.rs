use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_save_answer::GameSaveAnswer;

/// What `save` takes: the name to save as, the rest of the line, the next quick save with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameSaveArguments {
  /// The name to save as, spaces and all; the next of three quick saves with none
  #[argument(rest)]
  pub name: Option<String>,
}

/// `save [name]`: saves the running game under the name given, the next quick save by default, answering once
/// written, with the frame the line lends as its thumbnail. Refused with no store, no game played or a save still being
/// written. Release, as the quick save key and the saves window run it.
pub struct GameSaveCommand;

impl GameSaveCommand {
  /// Why a save is refused while no game is played: none opened, or a load holds it.
  pub(crate) const NOT_PLAYED: &'static str = "a save waits for a game played, with no load running";

  /// Describes `answer` as the line's.
  fn describe(answer: GameSaveAnswer) -> ConsoleAnswer {
    match answer {
      Ok(written) => ConsoleAnswer::succeed(written.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("The game was not saved: {reason}")),
    }
  }
}

impl CommandDeclaration for GameSaveCommand {
  const NAME: &'static str = "save";
  const ABOUT: &'static str = "saves the running game as name, or as the next of three quick saves";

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
