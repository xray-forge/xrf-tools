use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::SelectedLevel;

/// Change event name of the weather part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_WEATHER_PART: &str = "weather";

/// Inputs of the level's weather beyond the environment configs: `level.env_mod`, rain and thunderbolt models and
/// animations, and cycle textures. The readers keep the data.
pub struct LevelWeatherPart;

impl SessionPart for LevelWeatherPart {
  type Value = ();

  const NAME: &'static str = LEVEL_WEATHER_PART;

  const IS_POOLED: bool = false;
}

impl LevelWeatherPart {
  /// Level-local weather overrides file.
  pub(crate) const ENV_MOD_FILE: &'static str = "level.env_mod";

  /// Runs `read` through a search recording into the open level's weather part.
  pub fn record<T>(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    read: impl FnOnce(&XraySearch) -> T,
  ) -> T {
    current.parts.record_read::<Self, T>(search, read)
  }
}
