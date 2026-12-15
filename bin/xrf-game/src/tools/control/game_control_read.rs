use std::sync::{Arc, PoisonError};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use xrf_game_console::Pending;
use xrf_game_objects::ObjectId;
use xrf_game_wire::{GameFrameSection, GameReadSubject};
use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport, RenderMemoryReport};

use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::alife::game_alife_reading::GameAlifeReading;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::game_read::GameRead;
use crate::read::game_status_read::GameStatusRead;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::sound::game_sound_read::GameSoundRead;
use crate::sound::game_sound_reading::GameSoundReading;
use crate::sound::game_sound_server::GameSoundServer;
use crate::tools::control::game_read_reply::GameReadReply;
use crate::tools::devtools::game_audio_panel::GameAudioPanel;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::memory::game_process_memory::GameProcessMemory;
use crate::tools::read::game_frame_reading::GameFrameReading;
use crate::tools::read::status::game_status_flow_reading::GameStatusFlowReading;
use crate::tools::read::status::game_status_reading::GameStatusReading;
use crate::tools::read::status::game_status_shown::GameStatusShown;
use crate::tools::read::weather::game_weather_reading::GameWeatherReading;
use crate::tools::read::weather::game_weather_shown::GameWeatherShown;
use crate::tools::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;
use crate::weather::game_weather::GameWeather;

/// Control endpoint reads: each panel's own read, written as JSON, with status adding what presentation shows
/// (`GameStatusShown`), and with no game loop answering only where play stands (`GameStatusFlowReading`). Loop reads
/// (status, A-Life, object, find) answer between ticks; presentation reads (events, frame, weather, sound) answer at
/// once, with bounds already checked (`GameReadSubject::check`). Sound is read at most once per period, reusing the
/// last read with its age, so looping agents cost at most four audio control ticks a second.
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
  /// Answer to loop reads while no game runs: one opening, or none started.
  pub(crate) const NO_LOOP: &'static str =
    "no game runs: one is still opening, or none was started; console 'start <spawn>' starts one";

  /// Answer when the loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// Answer when the renderer stopped before it walked its allocator.
  const RENDERER_LOST: &'static str = "the renderer did not answer: it stopped before it read its memory";

  /// Minimum gap between sound reads: four a second, as the audio panel reads.
  const SOUND_PERIOD: Duration = Duration::from_millis(250);

  /// Reads `subject` from `lent`; only status reads assemble `show`, so other reads skip that cost.
  pub(crate) fn read(
    &mut self,
    subject: GameReadSubject,
    context: &GamePanelContext<'_>,
    show: impl FnOnce() -> GameStatusShown,
  ) -> GameReadReply {
    match subject {
      GameReadSubject::Status => {
        let shown: GameStatusShown = show();

        // With no loop to read, where play stands is all there is to tell: the menu, or a game still opening.
        if context.game_loop.is_none() {
          return GameReadReply::Now(Self::encode(&GameStatusFlowReading::of(&shown.presentation_status)));
        }

        Self::ask(context, GameStatusRead, move |status| {
          GameStatusReading::of(&status, &shown)
            .ok_or_else(|| String::from(Self::NO_LOOP))
            .and_then(|reading| Self::encode(&reading))
        })
      }
      GameReadSubject::Alife { rows } => Self::ask(
        context,
        GameAlifeRead {
          rows: Self::count_rows(rows, GameAlifeRead::PANEL.rows),
        },
        |report| Self::encode(&GameAlifeReading::of(&report)),
      ),
      GameReadSubject::Events { after_tick, rows } => GameReadReply::Now(Self::read_events(context, after_tick, rows)),
      GameReadSubject::Object { object_id } => match ObjectId::of_raw(object_id) {
        Some(id) => Self::ask(
          context,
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
        context,
        GameFindRead {
          text,
          rows: Self::count_rows(rows, GameFindRead::ROWS),
        },
        |report| Self::encode(&report),
      ),
      GameReadSubject::Frame { sections, seconds } => Self::read_frame(context, sections, seconds),
      GameReadSubject::Weather => GameReadReply::Now(Self::read_weather(context)),
      GameReadSubject::Sound { voices } => GameReadReply::Now(self.read_sound(context, voices)),
    }
  }

  /// Asks the loop `read`, formatted by `describe` once answered, or [`Self::LOST`] if it stopped; at once when no loop
  /// runs.
  fn ask<Q: GameRead>(
    context: &GamePanelContext<'_>,
    read: Q,
    describe: impl FnOnce(Q::Report) -> Result<Value, String> + 'static,
  ) -> GameReadReply {
    let Some(game_loop) = context.game_loop else {
      return GameReadReply::Now(Err(String::from(Self::NO_LOOP)));
    };

    GameReadReply::Later(read.ask(game_loop, describe, Self::LOST))
  }

  /// Reads the latest frame report's `sections` (all but the longest by default) with frame times summed and listed
  /// over `seconds`; every field is null with a reason before the first report. The `memory` section waits for the
  /// renderer's walk of its allocator, which frame reports leave out, and keeps the report's totals where none comes.
  fn read_frame(
    context: &GamePanelContext<'_>,
    sections: Option<Vec<GameFrameSection>>,
    seconds: Option<f32>,
  ) -> GameReadReply {
    let span: Duration = seconds.map_or(GameTimingsFrameCommand::SPAN, Duration::from_secs_f32);
    let sections: Vec<GameFrameSection> = sections.unwrap_or_else(|| GameFrameSection::DEFAULT.to_vec());
    let is_memory_asked: bool = sections.contains(&GameFrameSection::Memory);
    let times: Vec<f32> =
      if sections.contains(&GameFrameSection::Times) || sections.contains(&GameFrameSection::Intervals) {
        // Copied under the lock the render thread takes, summed after it is let go.
        context
          .frame_times
          .lock()
          .unwrap_or_else(PoisonError::into_inner)
          .read(span)
      } else {
        Vec::new()
      };

    let report: Option<Arc<RenderFrameReport>> = context.frame_report.clone();
    let process: Option<GameProcessMemory> = context.process_memory;
    let device: Option<RenderDeviceReport> = context.device.clone();
    let encode = move |memory: Option<RenderMemoryReport>| {
      Self::encode(
        &GameFrameReading::of(report.as_deref(), times, process, &sections)
          .with_device(device.as_ref())
          .with_memory(memory.as_ref()),
      )
    };

    if context.frame_report.is_none() || !is_memory_asked {
      return GameReadReply::Now(encode(None));
    }

    GameReadReply::Later(Pending::new(
      context.memory_view.describe_memory(),
      encode,
      Self::RENDERER_LOST,
    ))
  }

  /// Reads up to `rows` A-Life events after `after_tick`, newest first, as the panel shows them; fails when no game
  /// runs.
  fn read_events(context: &GamePanelContext<'_>, after_tick: Option<u64>, rows: Option<u64>) -> Result<Value, String> {
    let history: &GameAlifeHistory = context.alife_history.ok_or(GameConsoleState::NO_GAME)?;

    Self::encode(&GameAlifeEventsReading::of(
      history,
      after_tick,
      Self::count_rows(rows, GameAlifeEventsReading::ROWS),
    ))
  }

  /// Reads the weather as the weather panel shows it; fails when no game runs.
  fn read_weather(context: &GamePanelContext<'_>) -> Result<Value, String> {
    let weather: &GameWeather = context.weather.ok_or(GameConsoleState::NO_GAME)?;
    let shown: GameWeatherShown = GameWeatherShown::read(context);

    Self::encode(&GameWeatherReading::of(&shown, weather))
  }

  /// Reads level sound as the audio panel shows it, listing `voices`, reusing the last read with its age within the
  /// period; fails when no game runs.
  fn read_sound(&mut self, context: &GamePanelContext<'_>, voices: Option<u64>) -> Result<Value, String> {
    let voices: usize = Self::count_rows(voices, GameAudioPanel::VOICES);
    let audio: &dyn GameSoundServer = context.audio.ok_or(GameConsoleState::NO_GAME)?;

    self.sound.read_if_due(context.sound_view, audio, context.now);

    let age: Duration = self.sound.get_age(context.now).unwrap_or_default();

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
