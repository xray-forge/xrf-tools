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

/// Control endpoint reads: each panel's own read, written as JSON, with status adding what presentation shows
/// (`GameStatusShown`). Loop reads (status, A-Life, object, find) answer between ticks; presentation reads (events,
/// frame, weather, sound) answer at once, with bounds already checked (`GameReadSubject::check`). Sound is read at most
/// once per period, reusing the last read with its age, so looping agents cost at most four audio control ticks a
/// second.
pub(crate) struct GameControlRead {
  /// Control's own sound read.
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
  /// Answer to loop reads while the game opens.
  pub(crate) const OPENING: &'static str = "the game is still opening; no loop runs yet";

  /// Answer when the loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// Minimum gap between sound reads: four a second, as the audio panel reads.
  const SOUND_PERIOD: Duration = Duration::from_millis(250);

  /// Reads `subject` from `lent`; only status reads assemble `show`, so other reads skip that cost.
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

  /// Asks the loop `read`, formatted by `describe` once answered, or [`Self::LOST`] if it stopped; at once when no loop
  /// runs.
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

  /// Reads the latest frame report's `sections` (all but the longest by default) with frame times summed over
  /// `seconds`; every field is null with a reason before the first report.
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

  /// Reads up to `rows` A-Life events after `after_tick`, newest first, as the panel shows them; fails when no game
  /// runs.
  fn read_events(lent: &GamePanelLent<'_>, after_tick: Option<u64>, rows: Option<u64>) -> Result<Value, String> {
    let history: &GameAlifeHistory = lent.alife_history.ok_or(GameConsoleState::NO_GAME)?;

    Self::encode(&GameAlifeEventsReading::of(
      history,
      after_tick,
      Self::count_rows(rows, GameAlifeEventsReading::ROWS),
    ))
  }

  /// Reads the weather as the weather panel shows it; fails when no game runs.
  fn read_weather(lent: &GamePanelLent<'_>) -> Result<Value, String> {
    let weather: &GameWeather = lent.weather.ok_or(GameConsoleState::NO_GAME)?;
    let shown: GameWeatherShown = GameWeatherShown::read(lent);

    Self::encode(&GameWeatherReading::of(&shown, weather))
  }

  /// Reads level sound as the audio panel shows it, listing `voices`, reusing the last read with its age within the
  /// period; fails when no game runs.
  fn read_sound(&mut self, lent: &GamePanelLent<'_>, voices: Option<u64>) -> Result<Value, String> {
    let voices: usize = Self::count_rows(voices, GameAudioPanel::VOICES);
    let audio: &dyn GameSoundServer = lent.audio.ok_or(GameConsoleState::NO_GAME)?;

    self.sound.read_if_due(lent.sound_view, audio, lent.now);

    let age: Duration = self.sound.get_age(lent.now).unwrap_or_default();

    Self::encode(&GameSoundReading::of(self.sound.get_heard(), age, voices))
  }

  /// Returns the `asked` row count, or `default`; the wire bound fits any count.
  fn count_rows(asked: Option<u64>, default: usize) -> usize {
    asked.map_or(default, |asked| usize::try_from(asked).unwrap_or(usize::MAX))
  }

  /// Encodes `reading` as JSON.
  fn encode(reading: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(reading).map_err(|error| format!("the read did not write as JSON: {error}"))
  }
}
