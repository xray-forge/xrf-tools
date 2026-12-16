use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_ask::GameSaveAsk;

/// What `save` takes: the name to save as, the rest of the line, the next quick save with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameSaveArguments {
  /// The name to save as, spaces and all; the next of three quick saves with none
  #[argument(rest)]
  pub name: Option<String>,
}

/// `save [name]`: asks play to save the running game under the name given, the next quick save by default, answering
/// once written. Release, as the quick save key and the saves window run it.
pub struct GameSaveCommand;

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

    if line.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    }

    let (reply, answer): (Sender<GameSaveAnswer>, Receiver<GameSaveAnswer>) = mpsc::channel();

    line.effects.push(GameServerEffect::Save(GameSaveAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameSaveAnswer| match answer {
      Ok(written) => ConsoleAnswer::succeed(written.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("The game was not saved: {reason}")),
    })
  }
}
