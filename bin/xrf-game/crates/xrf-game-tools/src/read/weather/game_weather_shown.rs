use std::sync::Arc;

use xrf_game_loop::LoopFrame;
use xrf_game_state::GameFrame;
use xrf_world::WorldWeatherReport;

use crate::devtools::game_panel_context::GamePanelContext;

/// Current day and weather, read without waiting for the weather panel and the control endpoint alike.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameWeatherShown {
  /// Latest loop frame; `None` while no game runs or before the first.
  pub(crate) frame: Option<Arc<LoopFrame<GameFrame>>>,
  /// Latest weather report of the view; `None` while no game runs or before the world has read the cycle.
  pub(crate) report: Option<WorldWeatherReport>,
}

impl GameWeatherShown {
  /// Reason there is no report while a game runs.
  pub(crate) const UNREPORTED: &'static str = "Not reported yet: the world is still reading the cycle";

  /// Reads the day and weather from `context`; the report is read only while a game runs.
  pub(crate) fn read(context: &GamePanelContext<'_>) -> Self {
    Self {
      frame: context
        .game_loop
        .and_then(|game_loop| game_loop.get_snapshots().get_latest()),
      report: context.weather.and_then(|_| context.weather_view.get_weather_report()),
    }
  }
}
