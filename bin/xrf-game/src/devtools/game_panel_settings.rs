use xrf_game_devtools::DevtoolsSetting;
use xrf_game_settings::{GameSettingEntry, GameSettingsGroup, GameSettingsStore};

/// The settings a panel edits: the store's settings of its groups, by path, each with what its group's schema says it
/// takes, so every panel draws a setting as the console bounds it.
pub(crate) struct GamePanelSettings;

impl GamePanelSettings {
  /// Lists `store`'s settings in `groups`, in the store's order.
  pub(crate) fn list(store: &GameSettingsStore, groups: &[GameSettingsGroup]) -> Vec<DevtoolsSetting> {
    store
      .get_entries()
      .into_iter()
      .filter(|entry| GameSettingsGroup::of_path(&entry.path).is_some_and(|group| groups.contains(&group)))
      .map(|GameSettingEntry { path, value }| DevtoolsSetting {
        field: GameSettingsGroup::describe_setting(&path),
        path,
        value,
      })
      .collect()
  }
}
