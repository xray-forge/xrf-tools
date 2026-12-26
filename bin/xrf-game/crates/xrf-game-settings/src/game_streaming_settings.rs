use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Preloading of the levels next to the current one, which makes travel through a level changer seamless.
///
/// Off by default, since Call of Pripyat moves the player between levels by guides. Shadow of Chernobyl and Clear Sky
/// use changers.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameStreamingSettings {
  /// Whether levels are preloaded by path distance to their changers; turning it off releases them.
  pub is_preloading: bool,
  /// Metres of game graph path to a changer within which its level is preloaded, 75 by default.
  ///
  /// A level is released past 1.5 times this range. A longer range mostly preloads levels the player never enters.
  #[setting(min = GameStreamingSettings::PRELOAD_RANGE_LEAST, max = GameStreamingSettings::PRELOAD_RANGE_MOST)]
  pub preload_range: u32,
}

impl GameStreamingSettings {
  /// Least preload range in metres; from a nearer changer the level could not load before a running player reaches it.
  pub const PRELOAD_RANGE_LEAST: u32 = 25;
  /// Most preload range in metres, about half a level's length.
  pub const PRELOAD_RANGE_MOST: u32 = 300;
}

impl Default for GameStreamingSettings {
  fn default() -> Self {
    Self {
      is_preloading: false,
      preload_range: 75,
    }
  }
}
