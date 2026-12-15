use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveName;
use xrf_game_wire::{CommandAvailability, CommandDeclaration};

use crate::console::commands::save::game_load_arguments::GameLoadArguments;
use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_ask::GameLoadAsk;

/// `load [name]`: asks play to load the save named, the last written by default, answering once it is in place.
/// Shipping, as the menu's Load last save, the quick load key and the saves window run it.
pub(crate) struct GameLoadCommand;

impl CommandDeclaration for GameLoadCommand {
  const NAME: &'static str = "load";
  const ABOUT: &'static str = "loads save name, or the last save written, as X-Ray's load_last_save: in place of the \
    running game on its level, else from its spawn";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameLoadArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameLoadCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameLoadArguments) -> ConsoleReply {
    let name: Option<SaveName> = match GameSaveCommands::read_name(arguments.name.as_deref()) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::Load(GameLoadAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameLoadAnswer| match answer {
      Ok(outcome) => ConsoleAnswer::succeed(outcome.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No save was loaded: {reason}")),
    })
  }
}
