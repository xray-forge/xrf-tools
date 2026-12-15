use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `music`, the music group's own command: shows the track playing and how far in, or the wait for the next, and
/// whether a pick or the schedule chose it. A read, so a development build's.
pub(crate) struct GameMusicCommand;

impl CommandDeclaration for GameMusicCommand {
  const NAME: &'static str = GameMusicCommands::MUSIC;
  const ABOUT: &'static str =
    "what music plays: its track and how far in, or the wait for the next; whether a pick or the schedule chose it";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.show()))
  }
}
