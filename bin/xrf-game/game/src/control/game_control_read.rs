use std::collections::BTreeSet;
use std::sync::PoisonError;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use xrf_game_loop::{GameLoop, LoopStepper};
use xrf_game_mcp::{GameFrameSection, GameReadSubject};
use xrf_game_objects::ObjectId;
use xrf_renderer::RenderFrameReport;

use crate::console::commands::game_render_commands::GameRenderCommands;
use crate::console::game_console_state::GameConsoleState;
use crate::control::game_read_pending::GameReadPending;
use crate::control::game_read_reply::GameReadReply;
use crate::developer::game_audio_panel::GameAudioPanel;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::alife::game_alife_reading::GameAlifeReading;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::read::game_read::GameRead;
use crate::read::game_status_read::GameStatusRead;
use crate::read::game_status_reading::GameStatusReading;
use crate::read::inspect::game_inspect_read::GameInspectRead;
use crate::read::inspect::game_inspect_reading::GameInspectReading;
use crate::read::inspect::game_inspect_target::GameInspectTarget;
use crate::render::game_frame_reading::GameFrameReading;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::sound::game_sound_read::GameSoundRead;
use crate::sound::game_sound_reading::GameSoundReading;
use crate::sound::game_sound_server::GameSoundServer;
use crate::state::game_state::GameState;
use crate::view::game_followed::GameFollowed;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_reading::GameWeatherReading;
use crate::weather::game_weather_shown::GameWeatherShown;

/// The control endpoint's reads: what each developer panel shows, read through the panel's own read from what a build
/// lends the panels, and written as the agent's JSON. Reads of the loop (the status, A-Life, an object) are asked as
/// the console asks them and answered at the loop's next tick; reads of what presentation holds (the frame, the
/// weather, the sound) answer at once. Every count and span an agent gives is held to its bound before anything is
/// read.
///
/// The sound is read in place, as the audio panel reads it, through a read of the control's own: at most once a period,
/// a read asked within it answered by the last with its age, so an agent asking in a loop adds at most four of the
/// audio's control ticks a second, whether the panel is open or not.
pub(crate) struct GameControlRead {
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
  /// The most rows of objects and squads, or voices, a read lists, whatever it asks: four times the panels' own.
  pub(crate) const MOST_ROWS: usize = 200;

  /// What a read needing the running game's loop answers while the game opens.
  pub(crate) const OPENING: &'static str = "the game is still opening; no loop runs yet";

  /// How long after one sound read the next may be made: four times a second, as the audio panel reads.
  const SOUND_PERIOD: Duration = Duration::from_millis(250);

  /// What a frame read answers before the renderer reported a frame.
  const NO_FRAME: &'static str = "no frame reported yet";

  /// Reads `subject` from what `lent` lends, in the game showing `level`.
  pub(crate) fn read(&mut self, subject: GameReadSubject, lent: &GamePanelLent<'_>, level: &str) -> GameReadReply {
    match subject {
      GameReadSubject::Status => {
        let level: String = level.to_owned();
        let is_replaying: bool = lent.game_loop.is_some_and(GameLoop::is_replaying);
        // What the view follows, whether the window's input plays, what the tools draw and the memory the readout shows
        // are presentation's: sampled here on the main thread as the read is taken.
        let followed: GameFollowed = lent.viewpoint.get_followed();
        let now: Instant = lent.now;
        let is_window_input: bool = lent.is_window_input;
        let drawn: BTreeSet<GameDrawKind> = lent.drawn.clone();
        let debug_view: GameDebugView = lent.debug_view;
        let memory: GameMemoryReading = GameMemoryReading::of(lent.process_memory, lent.frame_report.as_deref());

        Self::ask(lent, GameStatusRead, move |status| {
          Self::encode(
            &GameStatusReading::of(&status, &level, is_replaying)
              .with_view(&followed, now)
              .with_window_input(is_window_input)
              .with_drawn(&drawn, debug_view)
              .with_memory(memory),
          )
        })
      }
      GameReadSubject::Alife { rows } => Self::ask(
        lent,
        GameAlifeRead {
          rows: Self::bound_rows(rows, GameAlifeRead::PANEL.rows),
        },
        |report| Self::encode(&GameAlifeReading::of(&report)),
      ),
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
        None => GameReadReply::Now(Err(format!(
          "{object_id} is no object id: an id is a number of at most 53 bits, as an alife row gives it"
        ))),
      },
      GameReadSubject::Frame { sections, seconds } => GameReadReply::Now(Self::read_frame(lent, sections, seconds)),
      GameReadSubject::Weather => GameReadReply::Now(Self::read_weather(lent)),
      GameReadSubject::Sound { voices } => GameReadReply::Now(self.read_sound(lent, voices)),
    }
  }

  /// Asks the lent loop `read`, its report made the agent's JSON by `describe` once the loop answers; at once, why
  /// not, while no loop runs.
  fn ask<Q: GameRead>(
    lent: &GamePanelLent<'_>,
    read: Q,
    describe: impl FnOnce(Q::Report) -> Result<Value, String> + 'static,
  ) -> GameReadReply {
    let Some(game_loop) = lent.game_loop else {
      return GameReadReply::Now(Err(String::from(Self::OPENING)));
    };
    let reply: Receiver<Q::Report> = game_loop.snapshot(move |stepper: &LoopStepper<GameState>| read.read(stepper));

    GameReadReply::Later(GameReadPending::new(reply, describe))
  }

  /// The latest frame report's `sections`, all but the longest unless given, with the frame times summed over the
  /// last `seconds`, as `frame_times` sums them; refused for a span not above 0 or past what is kept.
  fn read_frame(
    lent: &GamePanelLent<'_>,
    sections: Option<Vec<GameFrameSection>>,
    seconds: Option<f32>,
  ) -> Result<Value, String> {
    let span: Duration = match seconds {
      None => GameRenderCommands::SPAN,
      Some(seconds) => GameFrameTimes::check_span(seconds).ok_or_else(|| {
        format!(
          "{seconds} is no span: give seconds above 0 and at most {}",
          GameFrameTimes::KEPT.as_secs()
        )
      })?,
    };
    let report: &RenderFrameReport = lent.frame_report.as_deref().ok_or(Self::NO_FRAME)?;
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

    Self::encode(&GameFrameReading::of(report, times, &sections).with_process_memory(lent.process_memory))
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
    let voices: usize = Self::bound_rows(voices, GameAudioPanel::VOICES);
    let audio: &dyn GameSoundServer = lent.audio.ok_or(GameConsoleState::NO_GAME)?;

    self.sound.read_if_due(lent.sound_view, audio, lent.now);

    let age: Duration = self.sound.get_age(lent.now).unwrap_or_default();

    Self::encode(&GameSoundReading::of(self.sound.get_heard(), age, voices))
  }

  /// The rows `asked` for, `default` where none were, held to `MOST_ROWS`.
  fn bound_rows(asked: Option<u64>, default: usize) -> usize {
    asked.map_or(default, |asked| {
      usize::try_from(asked).map_or(Self::MOST_ROWS, |asked| asked.min(Self::MOST_ROWS))
    })
  }

  /// `reading` as the agent's JSON.
  fn encode(reading: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(reading).map_err(|error| format!("the read did not write as JSON: {error}"))
  }
}
