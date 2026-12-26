use crate::game_preset::GamePreset;
use crate::game_settings::GameSettings;

/// Settings a run starts with, and the preset they start from; by default the default preset's.
#[derive(Clone, Debug)]
pub struct GameLoadedSettings {
  /// Preset the run requested, else the file's, else the default.
  pub preset: GamePreset,
  pub settings: GameSettings,
}

impl Default for GameLoadedSettings {
  fn default() -> Self {
    Self::from(GamePreset::default())
  }
}

/// Creates the settings of `preset` without changes.
impl From<GamePreset> for GameLoadedSettings {
  fn from(preset: GamePreset) -> Self {
    Self {
      preset,
      settings: preset.get_settings(),
    }
  }
}
