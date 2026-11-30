use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::lent::game_console_music::GameConsoleMusic;

/// The console's commands for the level's music, presentation's and neither recorded nor saved, as the weather's are:
/// what plays, the tracks the level has, and a track picked by hand or the schedule's own pick back.
pub(crate) struct GameMusicCommands;

impl GameMusicCommands {
  /// The command that picks a track by hand or hands the music back to the schedule.
  pub(crate) const SET_MUSIC: &'static str = "set_music";

  /// The line that plays the track `track` on repeat, or hands the music back to the level's schedule for none.
  pub(crate) fn create_set_music_line(track: Option<&str>) -> String {
    format!("{} {}", Self::SET_MUSIC, track.unwrap_or(GameConsoleMusic::AUTO))
  }

  /// Puts the music's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      "music",
      "",
      "what music plays: its track and how far in, or the wait for the next; whether a pick or the schedule chose it",
      |state: &mut GameConsoleState<'_>, _| state.with_music(|music| music.show()),
    ));
    registry.register(ConsoleCommand::new(
      "music_list",
      "",
      "the music tracks the level has",
      |state: &mut GameConsoleState<'_>, _| state.with_music(|music| music.list()),
    ));
    registry.register(ConsoleCommand::new(
      Self::SET_MUSIC,
      "<track>|auto",
      "plays one of the level's tracks on repeat, or auto hands the music back to the level's schedule",
      |state: &mut GameConsoleState<'_>, argument| state.with_music(|music| music.set(argument)),
    ));
  }
}
