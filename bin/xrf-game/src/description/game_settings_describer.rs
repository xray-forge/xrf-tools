use std::ops::Bound;

use serde_json::{Value, json};
use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionBounds;
use xrf_game_settings::{GamePreset, GameSettingEntry, GameSettings};
use xrf_game_wire::{GameSettingDescription, GameSettingsDescription, GameWordDescription};
use xrf_setting_schema::{SettingChoice, SettingField, SettingKind, SettingNumber};

use crate::description::game_value_schema::GameValueSchema;

/// Describes the settings from their schema and the presets' values.
pub(crate) struct GameSettingsDescriber;

impl GameSettingsDescriber {
  pub(crate) fn describe() -> GameSettingsDescription {
    let mut settings: Vec<GameSettingDescription> = GameSettings::default()
      .get_entries()
      .into_iter()
      .filter_map(|GameSettingEntry { path, .. }| Self::describe_setting(path))
      .collect();

    for preset in GamePreset::ALL {
      let mut values: BTreeMap<String, String> = preset
        .get_settings()
        .get_entries()
        .into_iter()
        .map(|GameSettingEntry { path, value }| (path, value))
        .collect();

      for setting in &mut settings {
        if let Some(value) = values.remove(&setting.name) {
          setting.defaults.insert(String::from(preset.get_name()), value);
        }
      }
    }

    GameSettingsDescription {
      presets: GamePreset::ALL
        .into_iter()
        .map(|preset| String::from(preset.get_name()))
        .collect(),
      default_preset: String::from(GamePreset::default().get_name()),
      settings,
    }
  }

  /// Describes the setting at `path`, without its defaults; `None` when the schema has no such setting.
  fn describe_setting(path: String) -> Option<GameSettingDescription> {
    let SettingField { kind, about, none, .. } = GameSettings::describe_setting(&path)?;

    Some(GameSettingDescription {
      name: path,
      about,
      words: Self::list_words(&kind),
      schema: Self::create_schema(kind),
      unset: none,
      defaults: BTreeMap::new(),
    })
  }

  /// Lists the words of a choice; other kinds have none.
  fn list_words(kind: &SettingKind) -> Vec<GameWordDescription> {
    match kind {
      SettingKind::Choice { values } => values
        .iter()
        .map(|SettingChoice { value, about }| GameWordDescription {
          name: value.clone(),
          about: about.clone(),
        })
        .collect(),
      _ => Vec::new(),
    }
  }

  fn create_schema(kind: SettingKind) -> Value {
    match kind {
      SettingKind::Flag => json!({ "type": "boolean" }),
      SettingKind::Number(SettingNumber {
        min, max, is_integer, ..
      }) => {
        let name: &str = if is_integer { "integer" } else { "number" };

        GameValueSchema::of_number(name, &Self::create_bounds(min, max))
      }
      SettingKind::Choice { values } => {
        let words: Vec<String> = values.into_iter().map(|choice| choice.value).collect();

        json!({ "type": "string", "enum": words })
      }
      SettingKind::Supplied { list } => json!({
        "type": "string",
        "description": format!("one of the {list} the game lists"),
      }),
      SettingKind::List { min, max, least, most } => json!({
        "type": "array",
        "items": GameValueSchema::of_number("number", &Self::create_bounds(min, max)),
        "minItems": least,
        "maxItems": most,
      }),
    }
  }

  /// Creates bounds of the numbers as they are declared: the `f64` nearest to 0.1, not the one an `f32` widens to.
  fn create_bounds(min: f32, max: f32) -> DefinitionBounds {
    let widen = |bound: f32| -> f64 { bound.to_string().parse().unwrap_or_else(|_| f64::from(bound)) };

    DefinitionBounds {
      min: Bound::Included(widen(min)),
      max: Bound::Included(widen(max)),
    }
  }
}
