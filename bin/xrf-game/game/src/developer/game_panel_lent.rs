use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_game_loop::GameLoop;
use xrf_game_settings::GameSettingsStore;
use xrf_renderer::RenderFrameReport;

use crate::layer::game_layer_context::GameLayerContext;
use crate::render::game_frame_times::GameFrameTimes;
use crate::run::game_running::GameRunning;
use crate::state::game_state::GameState;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// What every panel source may read as it fills its panel, lent for one build: the layer context's settings store, its
/// view's recent frame times and weather report, and its flow's running loop and weather, with the developer layer's
/// latest frame report and the build's clock. Each source takes what it needs and none waits on any of it.
pub(crate) struct GamePanelLent<'a> {
  pub settings: &'a GameSettingsStore,
  /// The ring the render thread extends under its lock once a report.
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// The view the weather plays in, read for its latest report only by a panel that shows it.
  pub weather_view: &'a dyn GameWeatherView,
  /// The running game's loop, none while no game runs.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// The running game's weather, as presentation last asked it; none while no game runs.
  pub weather: Option<&'a GameWeather>,
  /// The latest frame report the renderer sent, none before the first.
  pub frame_report: Option<&'a Arc<RenderFrameReport>>,
  pub now: Instant,
}

impl<'a> GamePanelLent<'a> {
  /// What `context` lends the panels, beside the developer layer's `frame_report`, at `now`.
  pub(crate) fn of(
    context: &'a GameLayerContext<'_>,
    frame_report: Option<&'a Arc<RenderFrameReport>>,
    now: Instant,
  ) -> Self {
    let running: Option<&'a GameRunning> = context.flow.get_running();

    Self {
      settings: &context.settings,
      frame_times: context.view.get_frame_times(),
      weather_view: context.view,
      game_loop: running.map(GameRunning::get_loop),
      weather: running.map(GameRunning::get_weather),
      frame_report,
      now,
    }
  }
}
