use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArgumentError, CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::music::game_music_commands::GameMusicCommands;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `music set`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameMusicSetArguments {
  /// Name of the level's track to repeat, in any case; auto returns to the level's schedule
  #[argument(usage = "<track>|auto")]
  pub(crate) track: String,
}

/// `music set <track>|auto`: repeats one of the level's tracks from its start, or returns to the level's schedule.
///
/// The audio panel runs it.
pub struct GameMusicSetCommand;

impl GameMusicSetCommand {
  /// Creates the line that repeats `track`, or returns to the schedule for `None`.
  ///
  /// # Errors
  ///
  /// Returns a refusal when the track's name does not fit one console word.
  pub fn create_track_line(track: Option<&str>) -> Result<String, CommandArgumentError> {
    Self::create_line(&GameMusicSetArguments {
      track: String::from(track.unwrap_or(GameConsoleMusic::AUTO)),
    })
  }
}

impl CommandDeclaration for GameMusicSetCommand {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some(GameMusicCommands::MUSIC);
  const ABOUT: &'static str = "repeats one of the level's tracks, or returns to the level's schedule with auto";

  type Availability = Development;
  type Arguments = GameMusicSetArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameMusicSetCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameMusicSetArguments) -> ConsoleReply {
    ConsoleReply::Now(state.with_music(|music| music.set(&arguments.track)))
  }
}
