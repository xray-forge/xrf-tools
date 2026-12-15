use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::music::game_music_command::GameMusicCommand;
use crate::console::commands::music::game_music_list_command::GameMusicListCommand;
use crate::console::commands::music::game_music_set_command::GameMusicSetCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for level music: what plays, the level's tracks, and a hand-picked track or the schedule. They
/// belong to presentation and are neither recorded nor saved.
pub(crate) struct GameMusicCommands;

impl GameMusicCommands {
  /// The music group's name: `music` shows what plays, its verbs list and pick.
  pub(crate) const MUSIC: &'static str = "music";

  /// Registers music commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameMusicCommand>());
    registry.register(ConsoleCommand::of::<GameMusicListCommand>());
    registry.register(ConsoleCommand::of::<GameMusicSetCommand>());
  }
}
