use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `music`: shows the playing track and its position, or the wait for the next, and whether it was picked or scheduled.
///
/// Development runs only.
pub(crate) struct GameMusicCommand;

impl CommandDeclaration for GameMusicCommand {
  const NAME: &'static str = GameMusicCommands::MUSIC;
  const ABOUT: &'static str = "shows the current music track and its position, or the wait for the next one, and \
    whether it was picked or came from the schedule";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.show()))
  }
}
