use crate::panel::table::developer_table::DeveloperTable;
use crate::panel::weather::developer_weather_request::DeveloperWeatherRequest;

/// Weather and time panel data filled by the game, plus its requests: day, tick and weather state, the current mix,
/// selectable cycles and effects, pause state, and reasons weather, time or pace cannot be set now. Plain data without
/// egui types.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperWeather {
  /// Day and weather state, one line each.
  pub now: Vec<String>,
  /// Current weather mix, one row per value; empty before the first report.
  pub mix: DeveloperTable,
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
  /// Reason time cannot be set now, if any.
  pub time_unavailable: Option<String>,
  /// Whether the developer pause holds the ticks, so its button resumes.
  pub is_paused: bool,
  /// Reason the game cannot be paused or stepped now, if any.
  pub pace_unavailable: Option<String>,
  asked: Vec<DeveloperWeatherRequest>,
}

impl DeveloperWeather {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DeveloperWeatherRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperWeatherRequest> {
    std::mem::take(&mut self.asked)
  }
}
