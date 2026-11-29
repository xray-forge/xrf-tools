use crate::panel::table::developer_table::DeveloperTable;
use crate::panel::weather::developer_weather_ask::DeveloperWeatherAsk;

/// What the weather and time panel shows, as the game fills it, and what it asked: where the day, the game's ticks and
/// the weather stand, the mix the weather shows, the cycles and effects to pick from, whether the game is paused, and
/// why the weather, the time or the pace cannot be set now where they cannot. Plain data, no egui type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperWeather {
  /// Where the day and the weather stand, a line each.
  pub now: Vec<String>,
  /// What the weather mixes now, a row a value, empty before the first report.
  pub mix: DeveloperTable,
  /// The cycles the level offers, in its order.
  pub cycles: Vec<String>,
  /// The cycle asked to play, none before the first.
  pub cycle: Option<String>,
  /// Every effect the game has.
  pub effects: Vec<String>,
  /// The effect playing, as the world last reported it.
  pub effect: Option<String>,
  /// The time of day the latest frame stands at, `hh:mm`.
  pub time_of_day: String,
  /// Game seconds a second the day runs at, none before the first frame.
  pub time_factor: Option<f32>,
  /// The time of the keyframe the weather blends toward, `hh:mm`, none before the first report.
  pub next_keyframe: Option<String>,
  /// Why no weather can be set now, none where it can.
  pub weather_unavailable: Option<String>,
  /// Why the time cannot be set now, none where it can.
  pub time_unavailable: Option<String>,
  /// Whether the developer's pause holds the game's ticks, so its button lets it go.
  pub is_paused: bool,
  /// Why the game cannot be paused or stepped now, none where it can.
  pub pace_unavailable: Option<String>,
  asked: Vec<DeveloperWeatherAsk>,
}

impl DeveloperWeather {
  /// Keeps `ask` for the game to take.
  pub fn ask(&mut self, ask: DeveloperWeatherAsk) {
    self.asked.push(ask);
  }

  /// What the panel asked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperWeatherAsk> {
    std::mem::take(&mut self.asked)
  }
}
