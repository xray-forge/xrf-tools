use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry};
use xrf_game_save::SaveName;

use crate::console::commands::save::game_load_command::GameLoadCommand;
use crate::console::commands::save::game_save_command::GameSaveCommand;
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::GameSavesDeleteCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console `save`, `load`, `saves` and `saves delete`. They ask play through effects, sending nothing to the loop, so
/// they work while paused; a save copies the state between ticks and writes it off the loop's thread, a load reads off
/// the main thread and puts the save in place between ticks, or opens it from its spawn when it stands elsewhere, and a
/// listing or deletion runs off the main thread too. Each answers once done; the quick save and load keys, the menu and
/// its saves window run them as lines. A save's name is the rest of the line, spaces and all, as X-Ray's `save` takes
/// it.
pub(crate) struct GameSaveCommands;

impl GameSaveCommands {
  /// The saves group's name: `saves` lists them, its verbs act on one.
  pub(crate) const SAVES: &'static str = "saves";

  /// Registers the save commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameSaveCommand>());
    registry.register(ConsoleCommand::of::<GameLoadCommand>());
    registry.register(ConsoleCommand::of::<GameSavesCommand>());
    registry.register(ConsoleCommand::of::<GameSavesDeleteCommand>());
  }

  /// Reads the optional save name `given`, all of it trimmed, refusing a name a save cannot have.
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
