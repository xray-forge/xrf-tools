use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::music::game_music_command::GameMusicCommand;
use crate::console::commands::music::game_music_list_command::GameMusicListCommand;
use crate::console::commands::music::game_music_set_command::GameMusicSetCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for level music. They belong to presentation and are neither recorded nor saved.
pub(crate) struct GameMusicCommands;

impl GameMusicCommands {
  /// Name of the music group; entered alone, it shows what plays.
  pub(crate) const MUSIC: &'static str = "music";

  /// Registers the music commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameMusicCommand>());
    registry.register(ConsoleCommand::of::<GameMusicListCommand>());
    registry.register(ConsoleCommand::of::<GameMusicSetCommand>());
  }
}
