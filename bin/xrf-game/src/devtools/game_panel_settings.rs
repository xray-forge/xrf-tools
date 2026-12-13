use xrf_game_devtools::DevtoolsSetting;
use xrf_game_settings::{GameSettingEntry, GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_setting_schema::SettingField;

/// The settings a panel edits: the store's settings of its groups, by path, each with what its group's schema says it
/// takes, so every panel draws a setting as the console bounds it.
pub(crate) struct GamePanelSettings;

impl GamePanelSettings {
  /// Lists `store`'s settings in `groups` that their schema describes, in the store's order, one its schema says may be
  /// unset holding no value while it is. One no schema describes, as the adapter the machine names, is the console's
  /// alone.
  pub(crate) fn list(store: &GameSettingsStore, groups: &[GameSettingsGroup]) -> Vec<DevtoolsSetting> {
    store
      .get_entries()
      .into_iter()
      .filter(|entry| GameSettingsGroup::of_path(&entry.path).is_some_and(|group| groups.contains(&group)))
      .filter_map(|GameSettingEntry { path, value }| {
        let field: SettingField = GameSettingsGroup::describe_setting(&path)?;
        let is_unset: bool = value == GameSettings::UNSET && field.none.is_some();

        Some(DevtoolsSetting {
          value: (!is_unset).then_some(value),
          field,
          path,
        })
      })
      .collect()
  }

  /// Writes a panel's ask to set `path` to `value`, or to unset it for `None`, as the console line.
  pub(crate) fn create_line(path: &str, value: Option<&str>) -> String {
    format!("{path} {}", value.unwrap_or(GameSettings::UNSET))
  }
}
