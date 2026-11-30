use std::sync::Arc;
use std::time::{Instant, SystemTime};

use serde::Serialize;
use xrf_game_loop::LoopFrame;
use xrf_logging::LogTimestamp;
use xrf_renderer::{RenderAntialiasing, RenderFrameReport};

use crate::console::game_console_state::GameConsoleState;
use crate::layer::game_layer_context::GameLayerContext;
use crate::read::game_camera_reading::GameCameraReading;
use crate::run::game_running::GameRunning;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;
use crate::view::game_viewpoint::GameViewpoint;

/// What a screenshot shows and where the game stood as it was asked, written into its file as one JSON text and
/// answered to the bridge's capture, by the rules every reading holds: camelCase, a value not known `null` and
/// present, why it is absent a named `...Absent` text beside it, and every number naming its unit or plainly a count,
/// an id or a tick. Read on the main thread as the shot is asked, never of the loop, so a shot paused, flying or
/// replaying is marked as it stands. No path and no user name.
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

  /// What a shot of `kind` asked in `context` at `now` shows and where the game stands.
  pub(crate) fn read(context: &GameLayerContext<'_>, kind: GameScreenshotKind, now: Instant) -> Self {
    let running: Option<&GameRunning> = context.flow.get_running();
    let viewpoint: &GameViewpoint = context.flow.get_viewpoint();
    let latest: Option<Arc<LoopFrame<GameFrame>>> = running.and_then(GameRunning::get_latest);
    let frame: Option<&GameFrame> = latest.as_deref().map(|latest| &latest.state);
    let report: Option<Arc<RenderFrameReport>> = context.view.get_frame_report();
    let report: Option<&RenderFrameReport> = report.as_deref();

    Self {
      kind: kind.get_name(),
      level: running.map(|running| running.get_level().to_owned()),
      taken_at_utc: LogTimestamp::of_system_time(SystemTime::now()).to_string(),
      game_absent: running.is_none().then_some(GameConsoleState::NO_GAME),
      tick: latest.as_deref().map(|latest| latest.tick),
      time_of_day: frame.map(|frame| GameClock::format_time_of_day(frame.time_of_day)),
      time_of_day_s: frame.map(|frame| frame.time_of_day),
      time_factor: frame.map(|frame| frame.time_factor),
      game_elapsed_ms: frame.map(|frame| frame.elapsed),
      seed: running.map(GameRunning::get_seed),
      is_paused: running.map(|running| running.get_pace().is_paused()),
      is_replaying: running.map(|running| running.get_loop().is_replaying()),
      weather_cycle: running
        .and_then(|running| running.get_weather().get_cycle())
        .map(str::to_owned),
      view: viewpoint.get_followed().get_name(),
      camera: running
        .and_then(|running| viewpoint.read_camera(running.get_loop().get_feed(), now))
        .as_ref()
        .map(GameCameraReading::of),
      is_developer_layer_shown: kind.is_tools(),
      drawn: context.panels.get_drawn().iter().map(|kind| kind.get_name()).collect(),
      is_drawn_shown: kind.is_tools(),
      debug_view: context.panels.get_debug_view().get_name(),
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
