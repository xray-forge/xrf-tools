use std::sync::mpsc::{self, Receiver, Sender};

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_ask::GameLoadAsk;

/// What `load` takes: the save to load, the rest of the line, the last written with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameLoadArguments {
  /// The save to load, spaces and all; the last save written with none
  #[argument(rest)]
  pub name: Option<String>,
}

/// `load [name]`: asks play to load the save named, the last written by default, answering once it is in place.
/// Release, as the menu's Load last save, the quick load key and the saves window run it.
pub struct GameLoadCommand;

impl CommandDeclaration for GameLoadCommand {
  const NAME: &'static str = "load";
  const ABOUT: &'static str = "loads save name, or the last save written, as X-Ray's load_last_save: in place of the \
    running game on its level, else from its spawn";

  type Availability = Release;
  type Arguments = GameLoadArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLoadCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLoadArguments) -> ConsoleReply {
    let name: Option<SaveName> = match GameSaveCommands::read_name(arguments.name.as_deref()) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

    line.effects.push(GameServerEffect::Load(GameLoadAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameLoadAnswer| match answer {
      Ok(outcome) => ConsoleAnswer::succeed(outcome.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No save was loaded: {reason}")),
    })
  }
}
