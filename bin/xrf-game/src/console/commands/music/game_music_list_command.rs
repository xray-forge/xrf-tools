use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `music list`, a verb of the music group: lists the level's music tracks by name. A read, so a development build's.
pub(crate) struct GameMusicListCommand;

impl CommandDeclaration for GameMusicListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameMusicCommands::MUSIC);
  const ABOUT: &'static str = "the music tracks the level has";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicListCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.list()))
  }
}
