use serde::Serialize;

use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::read::game_status_shown::GameStatusShown;
use crate::state::game_status::GameStatus;
use crate::timing::game_main_times_reading::GameMainTimesReading;
use crate::timing::game_tick_times_reading::GameTickTimesReading;

/// Where the game stands, as an agent reads it from one status read, the read the console's `status` says as lines:
/// the level, the tick, the time of day as a clock shows it and in game seconds since midnight, the time factor, the
/// actor's camera, what the view follows and the free camera while one flies, where A-Life stands, whether a replay
/// plays, whether the window's own input plays, what the developer's tools draw into the view and which picture it
/// shows, and the memory, the loop's tick times and the main thread's times the readout shows. Assembled in one place
/// from the loop's status and what presentation shows (`GameStatusShown`).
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

  /// The reading of `status` in the game showing `level`, replaying a session or not by `is_replaying`, with what
  /// presentation showed, `shown`.
  pub(crate) fn of(status: &GameStatus, shown: &GameStatusShown, level: &'a str, is_replaying: bool) -> Self {
    Self {
      level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      view: shown.view,
      free_camera: shown.free_camera,
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying,
      window_input: if shown.is_window_input { Self::ON } else { Self::OFF },
      drawn: shown.drawn.clone(),
      debug_view: shown.debug_view,
      memory: shown.measured.memory,
      tick_times: GameTickTimesReading::of(shown.measured.tick_times.as_ref()),
      main: GameMainTimesReading::of(&shown.measured.main_times),
    }
  }
}
