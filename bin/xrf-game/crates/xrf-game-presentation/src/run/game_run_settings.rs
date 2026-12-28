use xrf_game_settings::{GamePreset, GameSettingEntry, GameSettingsStore};

/// Settings of a run, as its preset and what differs from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRunSettings {
  pub(crate) preset: GamePreset,
  /// Settings whose values are not the preset's, in path order.
  pub(crate) changed: Vec<GameSettingEntry>,
}

impl From<&GameSettingsStore> for GameRunSettings {
  fn from(store: &GameSettingsStore) -> Self {
    Self {
      preset: store.get_preset(),
      changed: store.get_changed_entries(),
    }
  }
}
