use xrf_game_devtools::{DevtoolsSetting, DevtoolsSettingChoice};
use xrf_game_settings::{GameSettingWords, GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_setting_schema::{SettingEntry, SettingField, SettingKind, SettingNode, SettingSchema, SettingValue};

/// The settings a panel edits: the store's settings of its groups, typed, each with what its group's schema says it
/// takes, so every panel draws a setting as the console bounds it.
pub(crate) struct GamePanelSettings;

impl GamePanelSettings {
  /// Lists `store`'s settings in `groups` in declared order, each typed as typed access reads it and with its schema's
  /// field: a choice's words labelled as the console writes them, a supplied choice's as `supplied` lists them for its
  /// list.
  pub(crate) fn list(
    store: &GameSettingsStore,
    groups: &[GameSettingsGroup],
    supplied: impl Fn(&str) -> Vec<DevtoolsSettingChoice>,
  ) -> Vec<DevtoolsSetting> {
    let described: SettingNode = GameSettings::describe();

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
            .map(|word| DevtoolsSettingChoice {
              word: word.clone(),
              label: GameSettingWords::format_choice(word),
            })
            .collect(),
          SettingKind::Supplied { list } => supplied(list),
          _ => Vec::new(),
        };

        Some(DevtoolsSetting {
          path,
          value,
          field,
          choices,
        })
      })
      .collect()
  }

  /// Writes a panel's ask to set `path` to `value`, or to unset it for `None`, as the console line, its value in the
  /// setting's words; `None` for a path that names no setting, which no listed setting has.
  pub(crate) fn create_line(path: &str, value: Option<&SettingValue>) -> Option<String> {
    GameSettings::format_entry(path, value).map(|value| format!("{path} {value}"))
  }
}
