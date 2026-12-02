use serde::Serialize;

use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::read::game_status_shown::GameStatusShown;
use crate::read::movement::game_movement_reading::GameMovementReading;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_recording_reading::GameRecordingReading;
use crate::read::presentation_status::game_sim_state_reading::GameSimStateReading;
use crate::read::presentation_status::game_tools_reading::GameToolsReading;
use crate::state::game_status::GameStatus;
use crate::timing::game_main_times_reading::GameMainTimesReading;
use crate::timing::game_tick_times_reading::GameTickTimesReading;

/// Where the game stands, as an agent reads it from one status read, the read the console's `status` says as lines:
/// the level, the tick, the time of day as a clock shows it and in game seconds since midnight, the time factor, the
/// actor's camera, what the view follows and the free camera while one flies, where A-Life stands, whether a replay
/// plays, whether the window's own input plays, what the developer's tools draw into the view and which picture it
/// shows, how the loop moves, the seed, the weather cycle, the elapsed game time, the developer's tools, the recording,
/// the player's movement as of the loop's last two frames, and the memory, the loop's tick times and the main thread's
/// times the readout shows. Assembled in one place from the loop's status, which gives the tick, the day, the actor's
/// camera and A-Life, and what presentation shows (`GameStatusShown`), which gives the rest as the readout and a
/// capture's metadata render it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusReading<'a> {
  /// The level shown.
  pub level: &'a str,
  /// The tick the loop stood at as it read.
  pub tick: u64,
  /// The time of day as a clock shows it.
  pub time_of_day: String,
  /// The time of day in game seconds since midnight.
  pub time_of_day_s: f32,
  /// Game seconds a real second.
  pub time_factor: f32,
  /// The actor's camera, as the loop's state holds it, whatever the view follows.
  pub camera: GameCameraReading,
  /// What the view follows: `actor` or `free`.
  pub view: &'static str,
  /// The free camera as it stood as the read was taken, null while none flies.
  pub free_camera: Option<GameFreeCameraReading>,
  /// Where A-Life stands.
  pub alife: GameAlifeStatusReading,
  /// Whether a recorded session replays, letting live commands go.
  pub is_replaying: bool,
  /// Whether the window's own keyboard and mouse play: `on`, or `off` while only the control endpoint's input does.
  pub window_input: &'static str,
  /// What the developer's tools draw into the view, by the names `draw` takes, so a capture's overlays are known
  /// without reading the console; empty while nothing is.
  pub drawn: Vec<&'static str>,
  /// The picture the view shows, by the name `debug_view` takes, `off` for the normal one, so a capture of a debug
  /// view is not taken for the game as it plays.
  pub debug_view: &'static str,
  /// How the loop moves as presentation last read it: `running`, `paused` by its pause reasons, or `stepping` to a
  /// tick.
  pub sim_state: GameSimStateReading,
  /// The seed the game was made with.
  pub seed: u64,
  /// The weather cycle last asked to play, null where the level offers none the game has.
  pub weather_cycle: Option<&'a str>,
  /// Game milliseconds since the game began, as of the loop's latest frame, which may stand a tick behind `tick`; null
  /// before its first.
  pub game_elapsed_ms: Option<u64>,
  /// The developer's tools: tools mode, the open panels, the object inspected, the console's drawer.
  pub tools: GameToolsReading,
  /// The file the session is recorded to or replays.
  pub recording: GameRecordingReading,
  /// The player's movement as of the loop's latest frame, null before its first.
  pub movement: Option<GameMovementReading>,
  /// Why the movement is null, null where it was read.
  pub movement_absent: Option<&'static str>,
  /// The process's and the GPU's memory in bytes, as the readout shows them as the read was taken.
  pub memory: GameMemoryReading,
  /// What the loop's ticks cost by span in microseconds, and how late they began, as the readout shows it as the read
  /// was taken.
  #[serde(rename = "loop")]
  pub tick_times: GameTickTimesReading,
  /// What the main thread's iterations and the developer layer's builds cost by span in microseconds, and how often
  /// each came a second, as the readout shows it as the read was taken.
  pub main: GameMainTimesReading,
}

impl<'a> GameStatusReading<'a> {
  /// How the window's input is read while it plays, as `game_start` and the console's `window_input` name it.
  const ON: &'static str = "on";

  /// How the window's input is read while it plays nothing.
  const OFF: &'static str = "off";

  /// Why the movement is null before the loop's first frame.
  pub(crate) const NO_FRAME: &'static str = "the loop published no frame yet";

  /// The reading of `status` with what presentation showed, `shown`; none where `shown` stands in no running game.
  pub(crate) fn of(status: &GameStatus, shown: &'a GameStatusShown) -> Option<Self> {
    let presentation: &GamePresentationStatus = &shown.presentation_status;
    let game: &GamePresentationStatusGame = presentation.game.as_ref()?;
    let movement: Option<GameMovementReading> = game
      .latest
      .as_deref()
      .map(|latest| GameMovementReading::of(latest, game.previous.as_deref().unwrap_or(latest)));

    Some(Self {
      level: &game.level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      view: presentation.view.followed.get_name(),
      free_camera: presentation
        .view
        .followed
        .get_flight()
        .map(|flight| GameFreeCameraReading::of(flight, presentation.at)),
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying: game.is_replaying,
      window_input: if presentation.is_window_input {
        Self::ON
      } else {
        Self::OFF
      },
      drawn: presentation.view.drawn.iter().map(|kind| kind.get_name()).collect(),
      debug_view: presentation.view.debug_view.get_name(),
      sim_state: GameSimStateReading::of(&game.sim_state),
      seed: game.seed,
      weather_cycle: game.weather_cycle.as_deref(),
      game_elapsed_ms: game.get_elapsed_ms(),
      tools: GameToolsReading::of(&presentation.tools),
      recording: GameRecordingReading::of(game),
      movement_absent: movement.is_none().then_some(Self::NO_FRAME),
      movement,
      memory: shown.measured.memory,
      tick_times: GameTickTimesReading::of(shown.measured.tick_times.as_ref()),
      main: GameMainTimesReading::of(&shown.measured.main_times),
    })
  }
}
