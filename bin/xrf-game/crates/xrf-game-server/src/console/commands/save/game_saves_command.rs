use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_save::SaveListing;

use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_saves_listed::GameSavesListed;

/// `saves`, the saves group's own command: asks play to list the saves, newest first, answering a line each.
pub(crate) struct GameSavesCommand;

impl CommandDeclaration for GameSavesCommand {
  const NAME: &'static str = GameSaveCommands::SAVES;
  const ABOUT: &'static str =
    "lists the saves, newest first: each one's level, time of day, tick and age, or why it does not read";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameSavesCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    let (reply, answer): (Sender<GameSavesListed>, Receiver<GameSavesListed>) = mpsc::channel();

    line.effects.push(GameServerEffect::ListSaves(reply));

    ConsoleReply::later(answer, |answer: GameSavesListed| match answer {
      Ok(listings) if listings.is_empty() => ConsoleAnswer::succeed(vec![String::from("No saves")]),
      Ok(listings) => {
        let now: u64 = GameSaveListing::get_now_unix_ms();

        ConsoleAnswer::succeed(
          listings
            .iter()
            .map(|listing: &SaveListing| format!("{}: {}", listing.get_name(), GameSaveListing::describe(listing, now)))
            .collect(),
        )
      }
      Err(reason) => ConsoleAnswer::fail(format!("No saves were listed: {reason}")),
    })
  }
}
