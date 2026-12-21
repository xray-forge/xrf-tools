use crate::game_preset::GamePreset;
use crate::game_settings::GameSettings;

/// Settings as a run starts with them, and the preset they start from. By default the default preset's own.
#[derive(Clone, Debug)]
pub struct GameLoadedSettings {
  /// The preset asked for, else the file's, else the default.
  pub preset: GamePreset,
  pub settings: GameSettings,
}

impl Default for GameLoadedSettings {
  fn default() -> Self {
    Self::from(GamePreset::default())
  }
}

/// Starts from `preset` with nothing changed over it.
impl From<GamePreset> for GameLoadedSettings {
  fn from(preset: GamePreset) -> Self {
    Self {
      preset,
      settings: preset.get_settings(),
    }
  }
}
