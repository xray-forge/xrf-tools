use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundMusicReport};

use crate::sound::game_music_report_text::GameMusicReportText;
use crate::sound::game_sound_view::GameSoundView;

/// Level music lent to a console line through the view's world. It belongs to presentation: nothing is sent to the
/// loop, recorded or saved.
pub(crate) struct GameConsoleMusic<'a> {
  pub view: &'a dyn GameSoundView,
}

impl GameConsoleMusic<'_> {
  /// `music set` word restoring the schedule.
  pub(crate) const AUTO: &'static str = "auto";

  /// Answer while no level is shown.
  pub(crate) const NO_LEVEL: &'static str = "No level shown: no music plays";

  /// Answer before the level's sounds are read.
  pub(crate) const NOT_READ: &'static str = "The level's sounds are not read yet";

  /// Runs `music`: the playing track and position, or the wait for the next, and whether a pick or the schedule chose
  /// it.
  pub(crate) fn show(&self) -> ConsoleAnswer {
    match self.read() {
      Ok(music) => ConsoleAnswer::succeed(GameMusicReportText::describe(&music)),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }

  /// Runs `music list`: the level's tracks, sorted by name.
  pub(crate) fn list(&self) -> ConsoleAnswer {
    match self.read() {
      Ok(music) if music.tracks.is_empty() => ConsoleAnswer::succeed(vec![String::from(GameMusicReportText::NO_MUSIC)]),
      Ok(music) => ConsoleAnswer::succeed(music.tracks),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }

  /// Runs `music set <track>|auto`: repeats level track `name`, in any case, from its start until `auto` restores
  /// the schedule.
  pub(crate) fn set(&self, name: &str) -> ConsoleAnswer {
    let music: WorldSoundMusicReport = match self.read() {
      Ok(music) => music,
      Err(reason) => return ConsoleAnswer::fail(reason),
    };
    let command: WorldMusicCommand = if name.eq_ignore_ascii_case(Self::AUTO) {
      WorldMusicCommand::Schedule
    } else if let Some(track) = music.tracks.iter().find(|track| track.eq_ignore_ascii_case(name)) {
      WorldMusicCommand::Play { track: track.clone() }
    } else {
      return ConsoleAnswer::fail(format!("The level has no music track '{name}': music list names them"));
    };

    if !self.view.play_music(&command) {
      return ConsoleAnswer::fail(Self::NOT_READ);
    }

    ConsoleAnswer::succeed(vec![match &command {
      WorldMusicCommand::Play { track } => {
        format!("Music {track} plays, again each time it ends, until music set auto")
      }
      _ => String::from("Music back to the level's schedule"),
    }])
  }

  /// Reads the music as last scheduled, or why it cannot.
  fn read(&self) -> Result<WorldSoundMusicReport, &'static str> {
    let Some(WorldSceneSound { report, .. }) = self.view.report_sound() else {
      return Err(Self::NO_LEVEL);
    };

    report.music.ok_or(Self::NOT_READ)
  }
}
