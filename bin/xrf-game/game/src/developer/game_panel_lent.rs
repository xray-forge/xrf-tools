use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_game_developer::DeveloperViewClick;
use xrf_game_loop::GameLoop;
use xrf_game_objects::ObjectId;
use xrf_game_settings::GameSettingsStore;
use xrf_renderer::RenderFrameReport;

use crate::layer::game_layer_context::GameLayerContext;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_running::GameRunning;
use crate::state::game_state::GameState;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// What every panel source may read as it fills its panel, lent for one build: the layer context's settings store, its
/// view's recent frame times and weather report and where a click picks, its flow's running loop and weather, and the
/// object asked to inspect, with the developer layer's latest frame report and click on the view and the build's clock.
/// Each source takes what it needs and none waits on any of it.
pub(crate) struct GamePanelLent<'a> {
  pub settings: &'a GameSettingsStore,
  /// The ring the render thread extends under its lock once a report.
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// The view the weather plays in, read for its latest report only by a panel that shows it.
  pub weather_view: &'a dyn GameWeatherView,
  /// The view a click on it picks in, asked only by a panel that picks.
  pub pick_view: &'a dyn GamePickView,
  /// The running game's loop, none while no game runs.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// The running game's weather, as presentation last asked it; none while no game runs.
  pub weather: Option<&'a GameWeather>,
  /// The latest frame report the renderer sent, none before the first.
  pub frame_report: Option<&'a Arc<RenderFrameReport>>,
  /// The last left click on the view through the open drawer since the last build, none where none came.
  pub click: Option<DeveloperViewClick>,
  /// The object the console or a panel last asked to inspect, none before the first.
  pub inspected: Option<ObjectId>,
  pub now: Instant,
}

impl<'a> GamePanelLent<'a> {
  /// What `context` lends the panels, beside the developer layer's `frame_report`, at `now`; no click.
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
      pick_view: context.view,
      game_loop: running.map(GameRunning::get_loop),
      weather: running.map(GameRunning::get_weather),
      frame_report,
      click: None,
      inspected: context.panels.get_inspected(),
      now,
    }
  }
}
