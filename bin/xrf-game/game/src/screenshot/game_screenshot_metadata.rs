use std::time::SystemTime;

use serde::Serialize;
use xrf_game_loop::LoopPace;
use xrf_logging::LogTimestamp;
use xrf_renderer::{RenderAntialiasing, RenderFrameReport};

use crate::console::game_console_state::GameConsoleState;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;

/// What a screenshot shows and where the game stood as it was asked, written into its file as one JSON text and
/// answered to the bridge's capture, by the rules every reading holds: camelCase, a value not known `null` and
/// present, why it is absent a named `...Absent` text beside it, and every number naming its unit or plainly a count,
/// an id or a tick. Rendered from where the game stands (`GamePresentationStatus`), read on the main thread as the shot
/// is asked, never of the loop, so a shot paused, flying or replaying is marked as it stands, in the fields the status
/// read and the readout read too; its tick, day and elapsed time are the loop's latest frame's. No path and no user
/// name, so the recording's file is left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameScreenshotMetadata {
  /// `clean`, the world alone, or `tools`, the frame the window presents.
  pub kind: &'static str,
  /// The level shown, null while no game runs.
  pub level: Option<String>,
  /// When it was asked, in UTC, as RFC 3339 to the millisecond.
  pub taken_at_utc: String,
  /// Why the game's own fields are null: no game runs yet, as the load shows.
  pub game_absent: Option<&'static str>,
  /// The tick of the loop's latest frame.
  pub tick: Option<u64>,
  /// The time of day as a clock shows it, `hh:mm`.
  pub time_of_day: Option<String>,
  /// The time of day in game seconds since midnight.
  pub time_of_day_s: Option<f32>,
  /// Game seconds a real second.
  pub time_factor: Option<f32>,
  /// Game milliseconds since the game began.
  pub game_elapsed_ms: Option<u64>,
  /// The seed the game was made with.
  pub seed: Option<u64>,
  /// Whether the loop stood still, paused or between steps.
  pub is_paused: Option<bool>,
  /// Whether a recorded session replayed.
  pub is_replaying: Option<bool>,
  /// The weather cycle last asked to play.
  pub weather_cycle: Option<String>,
  /// What the view followed: `actor` or `free`.
  pub view: &'static str,
  /// The camera the picture was drawn through, the actor's eyes or the free camera, as the view drew it then.
  pub camera: Option<GameCameraReading>,
  /// Whether the developer layer is in the picture: its readouts, panels, bar, toast and notice.
  pub is_developer_layer_shown: bool,
  /// What the developer's tools drew into the view, by the names `draw` takes, whether or not the picture holds it.
  pub drawn: Vec<&'static str>,
  /// Whether the picture holds what the view draws over the world: the `drawn` kinds, the level's volumes, the
  /// inspected object's outline and the actor's marker. A clean shot holds none of them.
  pub is_drawn_shown: bool,
  /// The picture the view showed, by the name `debug_view` takes, `off` for the normal one: either kind of shot shows
  /// it, as it is the picture itself.
  pub debug_view: &'static str,
  /// The width the view was drawn at, in device pixels.
  pub drawn_width_px: Option<u32>,
  /// The height the view was drawn at, in device pixels.
  pub drawn_height_px: Option<u32>,
  /// The width the scene was rendered at, before any upscaling.
  pub render_width_px: Option<u32>,
  /// The height the scene was rendered at, before any upscaling.
  pub render_height_px: Option<u32>,
  /// What smoothed the frame, and upscaled it where it resolves temporally.
  pub antialiasing: Option<RenderAntialiasing>,
  /// Why the sizes and the antialiasing are null: the renderer reported no frame yet.
  pub frame_report_absent: Option<&'static str>,
  /// The game's version.
  pub version: &'static str,
  /// How the game was built: `debug` (with debug assertions, as the development profiles are) or `release`.
  pub build_profile: &'static str,
}

impl GameScreenshotMetadata {
  /// Why the frame's fields are null.
  const NO_FRAME_REPORT: &'static str = "the renderer reported no frame yet";

  /// What a shot of `kind` shows, with the renderer's latest frame `report`, and where the game stands, `status`, as
  /// the shot was asked.
  pub(crate) fn of(
    status: &GamePresentationStatus,
    report: Option<&RenderFrameReport>,
    kind: GameScreenshotKind,
  ) -> Self {
    let game: Option<&GamePresentationStatusGame> = status.game.as_ref();
    let frame: Option<&GameFrame> = status.get_latest().map(|latest| &latest.state);

    Self {
      kind: kind.get_name(),
      level: game.map(|game| game.level.clone()),
      taken_at_utc: LogTimestamp::of_system_time(SystemTime::now()).to_string(),
      game_absent: game.is_none().then_some(GameConsoleState::NO_GAME),
      tick: status.get_latest().map(|latest| latest.tick),
      time_of_day: frame.map(|frame| GameClock::format_time_of_day(frame.time_of_day)),
      time_of_day_s: frame.map(|frame| frame.time_of_day),
      time_factor: frame.map(|frame| frame.time_factor),
      game_elapsed_ms: game.and_then(GamePresentationStatusGame::get_elapsed_ms),
      seed: game.map(|game| game.seed),
      is_paused: status.get_sim_state().map(LoopPace::is_paused),
      is_replaying: game.map(|game| game.is_replaying),
      weather_cycle: game.and_then(|game| game.weather_cycle.clone()),
      view: status.view.followed.get_name(),
      camera: status.view.camera.as_ref().map(GameCameraReading::of),
      is_developer_layer_shown: kind.is_tools(),
      drawn: status.view.drawn.iter().map(|kind| kind.get_name()).collect(),
      is_drawn_shown: kind.is_tools(),
      debug_view: status.view.debug_view.get_name(),
      drawn_width_px: report.map(|report| report.width),
      drawn_height_px: report.map(|report| report.height),
      render_width_px: report.map(|report| report.render_width),
      render_height_px: report.map(|report| report.render_height),
      antialiasing: report.map(|report| report.antialiasing),
      frame_report_absent: report.is_none().then_some(Self::NO_FRAME_REPORT),
      version: env!("CARGO_PKG_VERSION"),
      build_profile: if cfg!(debug_assertions) { "debug" } else { "release" },
    }
  }
}
