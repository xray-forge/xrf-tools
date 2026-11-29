use std::sync::Arc;

use xrf_game_loop::LoopFrame;
use xrf_world::WorldWeatherReport;

use crate::developer::game_panel_lent::GamePanelLent;
use crate::state::game_frame::GameFrame;

/// Where the day and the weather stand now, read from what a build lends, never waiting: the loop's latest frame, with
/// its time of day, factor and tick, and the view's latest weather report. The weather panel and the control endpoint
/// both read it so, so the two show the same.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameWeatherShown {
  /// The loop's latest frame, none while no game runs or before its first.
  pub frame: Option<Arc<LoopFrame<GameFrame>>>,
  /// The view's latest weather report, none while no game runs or before the world read the cycle.
  pub report: Option<WorldWeatherReport>,
}

impl GameWeatherShown {
  /// Why there is no report while a game runs.
  pub(crate) const UNREPORTED: &'static str = "Not reported yet: the world is still reading the cycle";

  /// What `lent` shows of the day and the weather; the report is read only with a game running, as the view reports
  /// none without one.
  pub(crate) fn read(lent: &GamePanelLent<'_>) -> Self {
    Self {
      frame: lent.game_loop.and_then(|game_loop| game_loop.get_feed().get_latest()),
      report: lent.weather.and_then(|_| lent.weather_view.get_weather_report()),
    }
  }
}
