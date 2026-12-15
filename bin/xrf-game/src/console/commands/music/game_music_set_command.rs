use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `music set` takes: the track to repeat, or `auto` for the level's schedule.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameMusicSetArguments {
  /// The level's track to repeat, by its name in any case; auto hands the music back to the level's schedule
  #[argument(usage = "<track>|auto")]
  pub(crate) track: String,
}

/// `music set <track>|auto`, a verb of the music group: repeats one of the level's tracks from its start, or hands the
/// music back to the level's schedule. The audio panel runs it.
pub(crate) struct GameMusicSetCommand;

impl GameMusicSetCommand {
  /// Creates the line that repeats `track`, or hands the music back to the schedule for `None`.
  ///
  /// # Errors
  ///
  /// Refuses a track name no word holds.
  pub(crate) fn create_track_line(track: Option<&str>) -> Result<String, CommandRefusal> {
    Self::create_line(&GameMusicSetArguments {
      track: String::from(track.unwrap_or(GameConsoleMusic::AUTO)),
    })
  }
}

impl CommandDeclaration for GameMusicSetCommand {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some(GameMusicCommands::MUSIC);
  const ABOUT: &'static str =
    "plays one of the level's tracks on repeat, or auto hands the music back to the level's schedule";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameMusicSetArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicSetCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameMusicSetArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.set(&arguments.track)))
  }
}
