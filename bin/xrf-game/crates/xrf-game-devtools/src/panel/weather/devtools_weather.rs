use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::weather::devtools_weather_request::DevtoolsWeatherRequest;

/// Data of the weather and time panel, which the game fills, and the requests it queues.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DevtoolsWeather {
  /// Day and weather state, one line each.
  pub now: Vec<String>,
  /// Current weather mix, one row per value; empty before the first report.
  pub mix: DevtoolsTable,
  /// Level cycles in offer order.
  pub cycles: Vec<String>,
  /// Requested cycle, if any.
  pub cycle: Option<String>,
  /// Every game weather effect.
  pub effects: Vec<String>,
  /// Playing effect, as last reported.
  pub effect: Option<String>,
  /// Latest frame's time of day, `hh:mm`.
  pub time_of_day: String,
  /// Game seconds per real second; `None` before the first frame.
  pub time_factor: Option<f32>,
  /// Time of the keyframe being blended toward, `hh:mm`; `None` before the first report.
  pub next_keyframe: Option<String>,
  /// Reason weather cannot be set now, if any.
  pub weather_unavailable: Option<String>,
  /// Reason the last cycle or effect was refused, shown under its pickers until one is accepted.
  pub weather_refusal: Option<String>,
  /// Reason time cannot be set now, if any.
  pub time_unavailable: Option<String>,
  /// Reason the last time of day or factor was refused, shown under its field until one is accepted.
  pub time_refusal: Option<String>,
  /// Whether the developer pause holds the game, so that the button resumes it.
  pub is_paused: bool,
  /// Reason the game cannot be paused or stepped now, if any.
  pub pace_unavailable: Option<String>,
  /// Reason the last pause or step was refused, shown under its buttons until one is accepted.
  pub pace_refusal: Option<String>,
  asked: Vec<DevtoolsWeatherRequest>,
}

impl DevtoolsWeather {
  /// Queues `request` for the game.
  pub fn ask(&mut self, request: DevtoolsWeatherRequest) {
    self.asked.push(request);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsWeatherRequest> {
    std::mem::take(&mut self.asked)
  }
}
