use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundMusicReport};

use crate::sound::game_music_report_text::GameMusicReportText;
use crate::sound::game_sound_view::GameSoundView;

/// The level's music as a console line is lent it, through the view whose world plays it: what the music commands show
/// and set. Presentation's alone, as the weather is: the world's schedule, which nothing here sends the loop, records or
/// saves, so a replay leaves it to the player.
pub(crate) struct GameConsoleMusic<'a> {
  pub view: &'a dyn GameSoundView,
}

impl GameConsoleMusic<'_> {
  /// What `set_music` takes to hand the music back to the level's schedule.
  pub(crate) const AUTO: &'static str = "auto";

  /// Why there is no music to show or set while the view shows no level.
  pub(crate) const NO_LEVEL: &'static str = "No level shown: no music plays";

  /// Why there is no music to show or set before the level's sounds are read.
  pub(crate) const NOT_READ: &'static str = "The level's sounds are not read yet";

  /// `music`: the track playing and how far in, or the wait for the next; whether a pick or the schedule chose it.
  pub(crate) fn show(&self) -> ConsoleAnswer {
    match self.read() {
      Ok(music) => ConsoleAnswer::succeed(GameMusicReportText::describe(&music)),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }

  /// `music_list`: every track the level has, by name, sorted.
  pub(crate) fn list(&self) -> ConsoleAnswer {
    match self.read() {
      Ok(music) if music.tracks.is_empty() => ConsoleAnswer::succeed(vec![String::from(GameMusicReportText::NO_MUSIC)]),
      Ok(music) => ConsoleAnswer::succeed(music.tracks),
      Err(reason) => ConsoleAnswer::fail(reason),
    }
  }

  /// `set_music <track>|auto`: plays one of the level's tracks from its start, again each time it ends, until `auto`
  /// hands the music back to the schedule's own pick.
  pub(crate) fn set(&self, argument: Option<&str>) -> ConsoleAnswer {
    let name: &str = argument.unwrap_or_default().trim();

    if name.is_empty() {
      return ConsoleAnswer::fail("Name a track, or auto for the level's schedule: music_list names the tracks");
    }

    let music: WorldSoundMusicReport = match self.read() {
      Ok(music) => music,
      Err(reason) => return ConsoleAnswer::fail(reason),
    };
    let command: WorldMusicCommand = if name.eq_ignore_ascii_case(Self::AUTO) {
      WorldMusicCommand::Schedule
    } else if let Some(track) = music.tracks.iter().find(|track| track.eq_ignore_ascii_case(name)) {
      WorldMusicCommand::Play { track: track.clone() }
    } else {
      return ConsoleAnswer::fail(format!("The level has no music track '{name}': music_list names them"));
    };

    if !self.view.play_music(&command) {
      return ConsoleAnswer::fail(Self::NOT_READ);
    }

    ConsoleAnswer::succeed(vec![match &command {
      WorldMusicCommand::Play { track } => {
        format!("Music {track} plays, again each time it ends, until set_music auto")
      }
      _ => String::from("Music back to the level's schedule"),
    }])
  }

  /// The level's music as the world last scheduled it, or why there is none to read.
  fn read(&self) -> Result<WorldSoundMusicReport, &'static str> {
    let Some(WorldSceneSound { report, .. }) = self.view.report_sound() else {
      return Err(Self::NO_LEVEL);
    };

    report.music.ok_or(Self::NOT_READ)
  }
}
