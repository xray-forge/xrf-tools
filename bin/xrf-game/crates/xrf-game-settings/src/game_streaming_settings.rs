use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// How the game streams the levels beside the one played: whether a level is preloaded once its changer comes within
/// range along the game graph, so a travel there is seamless, and how near. Off by default, since Call of Pripyat
/// moves the player between levels by guides rather than changers; Shadow of Chernobyl and Clear Sky cross at
/// changers, where it pays.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameStreamingSettings {
  /// Whether levels are preloaded by the player's path to their changers; off lets go of every level so preloaded.
  pub is_preloading: bool,
  /// Meters of game graph path to a level's changer within which the level is preloaded, 300 by default; it is let go
  /// past 1.5 times as far.
  #[setting(min = GameStreamingSettings::PRELOAD_RANGE_LEAST, max = GameStreamingSettings::PRELOAD_RANGE_MOST)]
  pub preload_range: u32,
}

impl GameStreamingSettings {
  /// The least preload range, about the reach of a changer's own area.
  pub const PRELOAD_RANGE_LEAST: u32 = 50;
  /// The most preload range, past a whole level's length.
  pub const PRELOAD_RANGE_MOST: u32 = 2000;
}

impl Default for GameStreamingSettings {
  fn default() -> Self {
    Self {
      is_preloading: false,
      preload_range: 300,
    }
  }
}
