use serde_json::Value;
use xrf_game_wire::{GameAvailability, GameSettingDescription, GameWordDescription};

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Writer of the entries of settings.
pub(crate) struct GameSettingEntry;

impl GameSettingEntry {
  /// Value that unsets a setting.
  const UNSET: &'static str = "none";

  /// Creates the entry of `setting`, whose address is its path. Its default is given for each of `presets`.
  pub(crate) fn create(setting: &GameSettingDescription, presets: &[String]) -> GameDocsEntry {
    let mut words: Vec<GameWordDescription> = setting.words.clone();
    let mut notes: Vec<String> = Vec::new();

    if let Some(unset) = &setting.unset {
      let about: String = GameDocsText::format_sentence(unset);

      if words.is_empty() {
        notes.push(format!("`{}`: {about}", Self::UNSET));
      } else {
        words.push(GameWordDescription {
          name: String::from(Self::UNSET),
          about,
        });
      }
    }

    GameDocsEntry {
      name: setting.name.clone(),
      id: setting.name.clone(),
      default: Some(Self::format_default(setting, presets)),
      takes: Some(Self::format_values(setting)),
      is_listed: !words.is_empty() && setting.schema.get("enum").is_some(),
      notes,
      about: GameDocsText::format_about(&setting.about, GameAvailability::Release),
      values: GameDocsText::list_words(&words),
      ..GameDocsEntry::default()
    }
  }

  /// Formats what `setting` takes, `none` included when it may be unset.
  fn format_values(setting: &GameSettingDescription) -> String {
    // A setting whose words only a running game knows, such as its GPUs, describes them.
    let values: String = match setting.schema.get("description").and_then(Value::as_str) {
      Some(description) => String::from(description),
      None => GameDocsSchema::describe(&setting.schema),
    };

    if setting.unset.is_some() {
      format!("{values}, or `{}`", Self::UNSET)
    } else {
      values
    }
  }

  /// Formats the default of `setting` in each of `presets`, once when they agree.
  fn format_default(setting: &GameSettingDescription, presets: &[String]) -> String {
    let values: Vec<&str> = presets
      .iter()
      .filter_map(|preset| setting.defaults.get(preset))
      .map(String::as_str)
      .collect();
    let format_value = |value: &str| -> String {
      if value.is_empty() {
        String::from("empty")
      } else {
        format!("`{value}`")
      }
    };

    match values.as_slice() {
      [first, rest @ ..] if rest.iter().all(|value| value == first) => format_value(first),
      _ => presets
        .iter()
        .zip(values)
        .map(|(preset, value)| format!("{} in {preset}", format_value(value)))
        .collect::<Vec<String>>()
        .join(", "),
    }
  }
}
