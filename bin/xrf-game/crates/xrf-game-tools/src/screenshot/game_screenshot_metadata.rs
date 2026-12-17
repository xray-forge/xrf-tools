use std::time::SystemTime;

use serde::Serialize;
use xrf_game_loop::LoopPace;
use xrf_game_presentation::{GameCameraReading, GameScreenshotKind};
use xrf_game_server::GameServerLine;
use xrf_game_state::{GameClock, GameFrame};
use xrf_logging::LogTimestamp;
use xrf_renderer_contract::{RenderAntialiasing, RenderFrameReport};

use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;

/// Screenshot metadata written into the file as JSON and returned to bridge captures, following reading rules:
/// camelCase, unknown values present as `null` with a named `...Absent` reason, and units in number names. Rendered
/// from `GamePresentationStatus` on the main thread at the request, so it shares fields with the status read and
/// readout; tick, day and elapsed time come from the latest loop frame. It holds no paths or user names, so the
/// recording file is left out.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameScreenshotMetadata {
  /// `clean` for the world alone, or `tools` for the presented frame.
  pub(crate) kind: &'static str,
  /// Shown level; null while no game runs.
  pub(crate) level: Option<String>,
  /// Request time in UTC, as RFC 3339 to the millisecond.
  pub(crate) taken_at_utc: String,
  /// Reason the game fields are null: no game runs yet.
  pub(crate) game_absent: Option<&'static str>,
  /// Tick of the latest loop frame.
  pub(crate) tick: Option<u64>,
  /// Time of day as `hh:mm`.
  pub(crate) time_of_day: Option<String>,
  /// Time of day in game seconds since midnight.
  pub(crate) time_of_day_s: Option<f32>,
  /// Game seconds per real second.
  pub(crate) time_factor: Option<f32>,
  /// Game milliseconds since the game began.
  pub(crate) game_elapsed_ms: Option<u64>,
  /// Seed the game was created with.
  pub(crate) seed: Option<u64>,
  /// Whether the loop stood still, paused or between steps.
  pub(crate) is_paused: Option<bool>,
  /// Whether a recorded session was replaying.
  pub(crate) is_replaying: Option<bool>,
  /// Weather cycle last asked to play.
  pub(crate) weather_cycle: Option<String>,
  /// View target: `actor` or `free`.
  pub(crate) view: &'static str,
  /// Camera the picture was drawn through, actor eyes or free camera.
  pub(crate) camera: Option<GameCameraReading>,
  /// Whether the picture includes the developer overlay: readouts, panels, menu bar, toast and notice. Only a tools
  /// shot of a development run does, a release run assembling no developer overlay.
  pub(crate) is_developer_layer_shown: bool,
  /// Overlays the developer tools drew into the view, by `draw` names, whether or not the picture holds them.
  pub(crate) drawn: Vec<&'static str>,
  /// Whether the picture includes view drawing over the world: `drawn` kinds, level volumes, inspected object outline
  /// and actor marker. A clean shot holds none, nor does a release run's, which draws nothing into the view.
  pub(crate) is_drawn_shown: bool,
  /// HUD parts the player hid, by `hud` names. A clean shot shows the weapon alone of them, and only unhidden.
  pub(crate) hud_hidden: Vec<&'static str>,
  /// Debug view shown, by `debug_view` name, or `off`; both kinds show it, as it is the picture itself.
  pub(crate) debug_view: &'static str,
  /// View width in device pixels.
  pub(crate) drawn_width_px: Option<u32>,
  /// View height in device pixels.
  pub(crate) drawn_height_px: Option<u32>,
  /// Scene render width before upscaling.
  pub(crate) render_width_px: Option<u32>,
  /// Scene render height before upscaling.
  pub(crate) render_height_px: Option<u32>,
  /// Antialiasing method, which also upscales when temporal.
  pub(crate) antialiasing: Option<RenderAntialiasing>,
  /// Reason sizes and antialiasing are null: the renderer reported no frame yet.
  pub(crate) frame_report_absent: Option<&'static str>,
  /// Game version.
  pub(crate) version: &'static str,
  /// Build profile: `debug` (debug assertions on, as in development profiles) or `release`.
  pub(crate) build_profile: &'static str,
}

impl GameScreenshotMetadata {
  /// Reason the frame fields are null.
  const NO_FRAME_REPORT: &'static str = "the renderer reported no frame yet";

  /// Creates the metadata of a `kind` shot from the latest frame `report` and the game `status` at the request.
  pub(crate) fn of(
    status: &GamePresentationStatus,
    report: Option<&RenderFrameReport>,
    kind: GameScreenshotKind,
  ) -> Self {
    let game: Option<&GamePresentationStatusGame> = status.game.as_ref();
    let frame: Option<&GameFrame> = status.get_latest().map(|latest| &latest.state);
    // The developer overlay, which also draws into the view, is assembled in a development run alone.
    let is_developer_shown: bool = kind.is_tools() && status.is_development;

    Self {
      kind: kind.get_name(),
      level: game.map(|game| game.level.clone()),
      taken_at_utc: LogTimestamp::of_system_time(SystemTime::now()).to_string(),
      game_absent: game.is_none().then_some(GameServerLine::NO_GAME),
      tick: status.get_latest().map(|latest| latest.tick),
      time_of_day: frame.map(|frame| GameClock::format_time_of_day(frame.time_of_day)),
      time_of_day_s: frame.map(|frame| frame.time_of_day),
      time_factor: frame.map(|frame| frame.time_factor),
      game_elapsed_ms: game.and_then(GamePresentationStatusGame::get_elapsed_ms),
      seed: game.map(|game| game.seed),
      is_paused: status.get_sim_state().map(LoopPace::is_paused),
      is_replaying: game.map(|game| game.is_replaying),
      weather_cycle: game.and_then(|game| game.weather_cycle.clone()),
      view: status.view.view_target.get_name(),
      camera: status.view.camera.as_ref().map(GameCameraReading::of),
      is_developer_layer_shown: is_developer_shown,
      drawn: status.view.drawn.iter().map(|kind| kind.get_name()).collect(),
      is_drawn_shown: is_developer_shown,
      hud_hidden: status.view.hud_hidden.iter().map(|part| part.get_name()).collect(),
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
