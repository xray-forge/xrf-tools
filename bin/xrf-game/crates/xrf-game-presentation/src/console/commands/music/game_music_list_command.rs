use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `music list`: lists the level's music tracks by name. Development runs only.
pub(crate) struct GameMusicListCommand;

impl CommandDeclaration for GameMusicListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameMusicCommands::MUSIC);
  const ABOUT: &'static str = "lists the level's music tracks";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicListCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.list()))
  }
}
