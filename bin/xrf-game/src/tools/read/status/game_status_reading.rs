use serde::Serialize;
use xrf_game_state::GameStatus;

use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::read::movement::game_movement_reading::GameMovementReading;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::tools::read::presentation_status::game_recording_reading::GameRecordingReading;
use crate::tools::read::presentation_status::game_sim_state_reading::GameSimStateReading;
use crate::tools::read::presentation_status::game_tools_reading::GameToolsReading;
use crate::tools::read::status::game_memory_reading::GameMemoryReading;
use crate::tools::read::status::game_status_flow_reading::GameStatusFlowReading;
use crate::tools::read::status::game_status_shown::GameStatusShown;
use crate::tools::timing::game_main_times_reading::GameMainTimesReading;
use crate::tools::timing::game_tick_times_reading::GameTickTimesReading;

/// Game state from one status read, which console `status` prints as lines. It combines the loop status (tick, day,
/// actor camera, A-Life) with what presentation shows (`GameStatusShown`), as the readout and capture metadata render
/// it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusReading<'a> {
  /// Flow stage, the menu and window input, all a status with no game holds.
  #[serde(flatten)]
  pub flow: GameStatusFlowReading,
  /// Level shown.
  pub level: &'a str,
  /// Loop tick at the read.
  pub tick: u64,
  /// Time of day as a clock shows it.
  pub time_of_day: String,
  /// Time of day in game seconds since midnight.
  pub time_of_day_s: f32,
  /// Game seconds per real second.
  pub time_factor: f32,
  /// Actor camera as the loop state holds it, whatever the view follows.
  pub camera: GameCameraReading,
  /// View target: `actor` or `free`.
  pub view: &'static str,
  /// Free camera at the read; null while none flies.
  pub free_camera: Option<GameFreeCameraReading>,
  /// A-Life state.
  pub alife: GameAlifeStatusReading,
  /// Whether a recorded session replays, dropping live commands.
  pub is_replaying: bool,
  /// Overlays drawn into the view, by `draw` names, so a capture's overlays are known; empty when none.
  pub drawn: Vec<&'static str>,
  /// Debug view shown, by `debug_view` name, or `off` for the normal picture.
  pub debug_view: &'static str,
  /// Loop motion as presentation last read it: `running`, `paused` with reasons, or `stepping` to a tick.
  pub sim_state: GameSimStateReading,
  /// Seed the game was created with.
  pub seed: u64,
  /// Weather cycle last asked to play; null where the game has no cycle.
  pub weather_cycle: Option<&'a str>,
  /// Game milliseconds since the game began, as of the latest loop frame, which may lag `tick` by one; null before the
  /// first frame.
  pub game_elapsed_ms: Option<u64>,
  /// Developer tools: tools mode, open panels, inspected object and console drawer.
  pub tools: GameToolsReading,
  /// File the session is recorded to or replayed from.
  pub recording: GameRecordingReading,
  /// Player movement as of the latest loop frame; null before the first.
  pub movement: Option<GameMovementReading>,
  /// Reason `movement` is null; null when it was read.
  pub movement_absent: Option<&'static str>,
  /// Process and GPU memory in bytes at the read.
  pub memory: GameMemoryReading,
  /// Loop tick cost by span and start lateness, in microseconds, at the read.
  #[serde(rename = "loop")]
  pub tick_times: GameTickTimesReading,
  /// Main thread iteration and overlay build costs by span in microseconds, with their rates per second, at the
  /// read.
  pub main: GameMainTimesReading,
}

impl<'a> GameStatusReading<'a> {
  /// Reason `movement` is null before the first loop frame.
  pub(crate) const NO_FRAME: &'static str = "the loop published no frame yet";

  /// Creates the reading of `status` with `shown`; `None` when `shown` belongs to no running game.
  pub(crate) fn of(status: &GameStatus, shown: &'a GameStatusShown) -> Option<Self> {
    let presentation: &GamePresentationStatus = &shown.presentation_status;
    let game: &GamePresentationStatusGame = presentation.game.as_ref()?;
    let movement: Option<GameMovementReading> = game
      .latest
      .as_deref()
      .map(|latest| GameMovementReading::of(latest, game.previous.as_deref().unwrap_or(latest)));

    Some(Self {
      flow: GameStatusFlowReading::of(presentation),
      level: &game.level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      view: presentation.view.view_target.get_name(),
      free_camera: presentation
        .view
        .view_target
        .get_flight()
        .map(|flight| GameFreeCameraReading::of(flight, presentation.at)),
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying: game.is_replaying,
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
