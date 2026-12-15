use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::weather::devtools_weather_request::DevtoolsWeatherRequest;

/// Weather and time panel data filled by the game, plus its requests: day, tick and weather state, the current mix,
/// selectable cycles and effects, pause state, reasons weather, time or pace cannot be set now, and why the last
/// weather, time or pace asked was refused. Plain data without egui types.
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
  /// Why the last cycle or effect asked was refused as given, shown under its pickers until one is taken.
  pub weather_refusal: Option<String>,
  /// Reason time cannot be set now, if any.
  pub time_unavailable: Option<String>,
  /// Why the last time of day or factor asked was refused as given, shown under its field until one is taken.
  pub time_refusal: Option<String>,
  /// Whether the developer pause holds the ticks, so its button resumes.
  pub is_paused: bool,
  /// Reason the game cannot be paused or stepped now, if any.
  pub pace_unavailable: Option<String>,
  /// Why the last pause or step asked was refused as given, shown under its buttons until one is taken.
  pub pace_refusal: Option<String>,
  asked: Vec<DevtoolsWeatherRequest>,
}

impl DevtoolsWeather {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DevtoolsWeatherRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsWeatherRequest> {
    std::mem::take(&mut self.asked)
  }
}
