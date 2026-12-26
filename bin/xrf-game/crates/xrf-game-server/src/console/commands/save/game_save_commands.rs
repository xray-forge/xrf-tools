use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_load_command::GameLoadCommand;
use crate::console::commands::save::game_save_command::GameSaveCommand;
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::GameSavesDeleteCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::save::game_server_saves::GameServerSaves;

/// Console `save`, `load`, `saves` and `saves delete`. Each answers once its work is done.
///
/// They change no state through the loop, so they work while paused. A save copies the state between ticks and writes
/// it on its own thread. A load, a listing and a deletion read the files on threads of their own too.
///
/// A save's name is the rest of the line, spaces included, as in X-Ray's `save`.
pub(crate) struct GameSaveCommands;

impl GameSaveCommands {
  /// Name of the saves command group.
  pub(crate) const SAVES: &'static str = "saves";

  /// Registers the save commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameSaveCommand>());
    registry.register(ConsoleCommand::of::<GameLoadCommand>());
    registry.register(ConsoleCommand::of::<GameSavesCommand>());
    registry.register(ConsoleCommand::of::<GameSavesDeleteCommand>());
  }

  /// Returns the run's saves, or the refusal `refused` with its reason for a run that keeps none.
  pub(crate) fn require_saves<'a>(
    line: &GameServerLine<'a>,
    refused: &str,
  ) -> Result<&'a GameServerSaves, ConsoleReply> {
    line
      .saves
      .ok_or_else(|| ConsoleReply::Now(ConsoleAnswer::fail(format!("{refused}: {}", GameServerLine::NO_SAVES))))
  }

  /// Reads the optional save name `given`, trimmed. Refuses a name no save can have.
  pub(crate) fn read_name(given: Option<&str>) -> Result<Option<SaveName>, ConsoleAnswer> {
    let given: &str = given.unwrap_or_default().trim();

    if given.is_empty() {
      return Ok(None);
    }

    SaveName::new(given)
      .map(Some)
      .map_err(|error| ConsoleAnswer::fail(format!("No save can be named so: {error}")))
  }
}
