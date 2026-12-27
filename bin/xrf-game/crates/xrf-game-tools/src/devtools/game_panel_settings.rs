use xrf_game_devtools::{DevtoolsSetting, DevtoolsSettingChoice, DevtoolsSettingReference};
use xrf_game_settings::{GamePreset, GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_setting_schema::{
  SettingChoice, SettingEntry, SettingField, SettingKind, SettingNode, SettingSchema, SettingValue, SettingWords,
};

/// Settings a panel edits, each typed and bounded by its group's schema.
pub(crate) struct GamePanelSettings;

impl GamePanelSettings {
  /// Lists `store`'s settings of `groups` in declared order, each with its schema field and the preset's value to reset
  /// to.
  ///
  /// A choice's words are labelled as the console writes them, and `supplied` returns the choices of a supplied list.
  pub(crate) fn list(
    store: &GameSettingsStore,
    groups: &[GameSettingsGroup],
    supplied: impl Fn(&str) -> Vec<DevtoolsSettingChoice>,
  ) -> Vec<DevtoolsSetting> {
    let described: SettingNode = GameSettings::describe();
    let preset: GamePreset = store.get_preset();
    let reference: GameSettings = preset.get_settings();

    store
      .get()
      .list_settings()
      .into_iter()
      .filter_map(|SettingEntry { keys, value }| {
        let path: String = GameSettings::format_path(&keys);

        if !GameSettingsGroup::of_path(&path).is_some_and(|group| groups.contains(&group)) {
          return None;
        }

        let field: SettingField = described.find_field(keys.iter().copied())?.clone();
        let choices: Vec<DevtoolsSettingChoice> = match &field.kind {
          SettingKind::Choice { values } => values
            .iter()
            .map(|SettingChoice { value, .. }| DevtoolsSettingChoice {
              word: value.clone(),
              label: SettingWords::format_choice(value),
            })
            .collect(),
          SettingKind::Supplied { list } => supplied(list),
          _ => Vec::new(),
        };

        Some(DevtoolsSetting {
          path,
          value,
          reference: DevtoolsSettingReference {
            label: preset.get_label().to_owned(),
            value: reference.read_setting(&keys).ok()?,
          },
          field,
          choices,
        })
      })
      .collect()
  }

  /// Creates the console line that sets `path` to `value`, or unsets it for `None`; returns `None` for an unknown path.
  pub(crate) fn create_line(path: &str, value: Option<&SettingValue>) -> Option<String> {
    GameSettings::format_entry(path, value).map(|value| format!("{path} {value}"))
  }
}
