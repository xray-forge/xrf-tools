use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::save::game_save_entry::GameSaveEntry;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_saves_listed::GameSavesListed;

/// `saves`, the saves group's own command: asks play to list the saves, newest first, answering a line each.
pub(crate) struct GameSavesCommand;

impl CommandDeclaration for GameSavesCommand {
  const NAME: &'static str = GameSaveCommands::SAVES;
  const ABOUT: &'static str =
    "lists the saves, newest first: each one's level, time of day, tick and age, or why it does not read";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSavesCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    let (reply, answer): (Sender<GameSavesListed>, Receiver<GameSavesListed>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::ListSaves(reply));

    ConsoleReply::later(answer, |answer: GameSavesListed| match answer {
      Ok(entries) if entries.is_empty() => ConsoleAnswer::succeed(vec![String::from("No saves")]),
      Ok(entries) => {
        let now: u64 = GameSaveListing::get_now_unix_ms();

        ConsoleAnswer::succeed(
          entries
            .iter()
            .map(|entry: &GameSaveEntry| {
              format!(
                "{}: {}",
                entry.listing.get_name(),
                GameSaveListing::describe(&entry.listing, now)
              )
            })
            .collect(),
        )
      }
      Err(reason) => ConsoleAnswer::fail(format!("No saves were listed: {reason}")),
    })
  }
}
