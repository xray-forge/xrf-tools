use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Console commands for level music: what plays, the level's tracks, and a hand-picked track or the schedule. They
/// belong to presentation and are neither recorded nor saved.
pub(crate) struct GameMusicCommands;

impl GameMusicCommands {
  /// Command picking a track or restoring the schedule.
  pub(crate) const SET_MUSIC: &'static str = "set_music";

  /// Creates the line that repeats `track`, or restores the schedule for `None`.
  pub(crate) fn create_set_music_line(track: Option<&str>) -> String {
    format!("{} {}", Self::SET_MUSIC, track.unwrap_or(GameConsoleMusic::AUTO))
  }

  /// Registers music commands.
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
