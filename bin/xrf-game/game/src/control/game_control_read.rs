use std::sync::PoisonError;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use xrf_game_mcp::{GameFrameSection, GameReadSubject};
use xrf_game_objects::ObjectId;

use crate::console::commands::game_render_commands::GameRenderCommands;
use crate::console::game_console_state::GameConsoleState;
use crate::control::game_read_reply::GameReadReply;
use crate::developer::game_audio_panel::GameAudioPanel;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::alife::game_alife_reading::GameAlifeReading;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::game_read::GameRead;
use crate::read::game_status_read::GameStatusRead;
use crate::read::game_status_reading::GameStatusReading;
use crate::read::game_status_shown::GameStatusShown;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::render::game_frame_reading::GameFrameReading;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::sound::game_sound_read::GameSoundRead;
use crate::sound::game_sound_reading::GameSoundReading;
use crate::sound::game_sound_server::GameSoundServer;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_reading::GameWeatherReading;
use crate::weather::game_weather_shown::GameWeatherShown;

/// The control endpoint's reads: what each developer panel shows, read through the panel's own read from what a build
/// lends the panels, and written as the agent's JSON; the status adds what presentation shows (`GameStatusShown`),
/// assembled for it alone.
/// Reads of the loop (the status, A-Life, an object, a find) are asked as the console asks them and answered between two of
/// its ticks, paused or not; reads of what presentation holds (A-Life's events, the frame, the weather, the sound)
/// answer at once. Every count, tick and span was checked within its bound as the request was taken
/// (`GameReadSubject::check`).
///
/// The sound is read in place, as the audio panel reads it, through a read of the control's own: at most once a period,
/// a read asked within it answered by the last with its age, so an agent asking in a loop adds at most four of the
/// audio's control ticks a second, whether the panel is open or not.
pub(crate) struct GameControlRead {
  /// The control's own sound read.
  sound: GameSoundRead,
}

impl Default for GameControlRead {
  fn default() -> Self {
    Self {
      sound: GameSoundRead::every(Self::SOUND_PERIOD),
    }
  }
}

impl GameControlRead {
  /// What a read needing the running game's loop answers while the game opens.
  pub(crate) const OPENING: &'static str = "the game is still opening; no loop runs yet";

  /// What a read of the loop answers once its loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// How long after one sound read the next may be made: four times a second, as the audio panel reads.
  const SOUND_PERIOD: Duration = Duration::from_millis(250);

  /// Reads `subject` from what `lent` lends; a status read alone assembles what presentation shows, by `show`, so a
  /// read of another subject costs nothing of it.
  pub(crate) fn read(
    &mut self,
    subject: GameReadSubject,
    lent: &GamePanelLent<'_>,
    show: impl FnOnce() -> GameStatusShown,
  ) -> GameReadReply {
    match subject {
      GameReadSubject::Status => {
        let shown: GameStatusShown = show();

        Self::ask(lent, GameStatusRead, move |status| {
          GameStatusReading::of(&status, &shown)
            .ok_or_else(|| String::from(Self::OPENING))
            .and_then(|reading| Self::encode(&reading))
        })
      }
      GameReadSubject::Alife { rows } => Self::ask(
        lent,
        GameAlifeRead {
          rows: Self::count_rows(rows, GameAlifeRead::PANEL.rows),
        },
        |report| Self::encode(&GameAlifeReading::of(&report)),
      ),
      GameReadSubject::Events { after_tick, rows } => GameReadReply::Now(Self::read_events(lent, after_tick, rows)),
      GameReadSubject::Object { object_id } => match ObjectId::of_raw(object_id) {
        Some(id) => Self::ask(
          lent,
          GameInspectRead {
            target: GameInspectTarget::Id(id),
          },
          |report| match &report.object {
            Some(object) => Self::encode(&GameInspectReading::of(object)),
            None => Err(report.describe_absent()),
          },
        ),
        None => GameReadReply::Now(Err(format!("{object_id} is no object id"))),
      },
      GameReadSubject::Find { text, rows } => Self::ask(
        lent,
        GameFindRead {
          text,
          rows: Self::count_rows(rows, GameFindRead::ROWS),
        },
        |report| Self::encode(&report),
      ),
      GameReadSubject::Frame { sections, seconds } => GameReadReply::Now(Self::read_frame(lent, sections, seconds)),
      GameReadSubject::Weather => GameReadReply::Now(Self::read_weather(lent)),
      GameReadSubject::Sound { voices } => GameReadReply::Now(self.read_sound(lent, voices)),
    }
  }

  /// Asks the lent loop `read`, its report made the agent's JSON by `describe` once the loop answers, or
  /// [`Self::LOST`] once it stopped first; at once, why not, while no loop runs.
  fn ask<Q: GameRead>(
    lent: &GamePanelLent<'_>,
    read: Q,
    describe: impl FnOnce(Q::Report) -> Result<Value, String> + 'static,
  ) -> GameReadReply {
    let Some(game_loop) = lent.game_loop else {
      return GameReadReply::Now(Err(String::from(Self::OPENING)));
    };

    GameReadReply::Later(read.ask(game_loop, describe, Self::LOST))
  }

  /// The latest frame report's `sections`, all but the longest unless given, with the frame times summed over the
  /// last `seconds`, as `frame_times` sums them; every field null with the reason before a frame was reported.
  fn read_frame(
    lent: &GamePanelLent<'_>,
    sections: Option<Vec<GameFrameSection>>,
    seconds: Option<f32>,
  ) -> Result<Value, String> {
    let span: Duration = seconds.map_or(GameRenderCommands::SPAN, Duration::from_secs_f32);
    let sections: Vec<GameFrameSection> = sections.unwrap_or_else(|| GameFrameSection::DEFAULT.to_vec());
    let times: Option<GameFrameTimesSummary> = if sections.contains(&GameFrameSection::Times) {
      // Copied under the lock the render thread takes, summed after it is let go.
      let times: Vec<f32> = lent
        .frame_times
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .read(span);

      GameFrameTimesSummary::of(times)
    } else {
      None
    };

    Self::encode(&GameFrameReading::of(
      lent.frame_report.as_deref(),
      times,
      lent.process_memory,
      &sections,
    ))
  }

  /// A-Life's events told after `after_tick`, the newest `rows` of them, the read's own count unless given, as the
  /// A-Life panel's Events show them; why not while no game runs.
  fn read_events(lent: &GamePanelLent<'_>, after_tick: Option<u64>, rows: Option<u64>) -> Result<Value, String> {
    let history: &GameAlifeHistory = lent.alife_history.ok_or(GameConsoleState::NO_GAME)?;

    Self::encode(&GameAlifeEventsReading::of(
      history,
      after_tick,
      Self::count_rows(rows, GameAlifeEventsReading::ROWS),
    ))
  }

  /// The weather as the weather panel shows it; why not while no game runs.
  fn read_weather(lent: &GamePanelLent<'_>) -> Result<Value, String> {
    let weather: &GameWeather = lent.weather.ok_or(GameConsoleState::NO_GAME)?;
    let shown: GameWeatherShown = GameWeatherShown::read(lent);

    Self::encode(&GameWeatherReading::of(&shown, weather))
  }

  /// The level's sound as the audio panel shows it, `voices` listed, the panel's count unless given; read again only
  /// once its period passed, else the last read with its age; why not while no game runs.
  fn read_sound(&mut self, lent: &GamePanelLent<'_>, voices: Option<u64>) -> Result<Value, String> {
    let voices: usize = Self::count_rows(voices, GameAudioPanel::VOICES);
    let audio: &dyn GameSoundServer = lent.audio.ok_or(GameConsoleState::NO_GAME)?;

    self.sound.read_if_due(lent.sound_view, audio, lent.now);

    let age: Duration = self.sound.get_age(lent.now).unwrap_or_default();

    Self::encode(&GameSoundReading::of(self.sound.get_heard(), age, voices))
  }

  /// The rows `asked` for, `default` where none were; within the wire's bound, which fits any count.
  fn count_rows(asked: Option<u64>, default: usize) -> usize {
    asked.map_or(default, |asked| usize::try_from(asked).unwrap_or(usize::MAX))
  }

  /// `reading` as the agent's JSON.
  fn encode(reading: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(reading).map_err(|error| format!("the read did not write as JSON: {error}"))
  }
}
