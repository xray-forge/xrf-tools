use std::fmt::Write;

use serde_json::Value;
use xrf_game_wire::{GameSettingDescription, GameSettingsDescription};
use xrf_text::Markdown;

use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Page of the settings by their groups.
pub(crate) struct GameSettingsPage;

impl GameSettingsPage {
  const INTRODUCTION: &'static str = "# Settings

A setting is written by its path in the settings file, in the [console](console.md) (`view.shadows.resolution 2048`)
and in `--set view.shadows.resolution=2048`. A number past its bounds is held to the nearest one, the values of a list
are separated by commas, and a flag may also be `on`, `off`, `yes`, `no`, `1` or `0`. The default comes from the
preset, which `--preset` chooses. The meanings of a setting's words follow the table of its group.
";

  pub(crate) fn write(settings: &GameSettingsDescription) -> String {
    let GameSettingsDescription {
      presets,
      default_preset,
      settings,
    } = settings;
    let mut page: String = format!(
      "{}\nThe presets are {}; without a choice, the game uses `{default_preset}`. Where their defaults differ, the \
       table names each.\n",
      Self::INTRODUCTION,
      GameDocsText::format_words(presets.iter().map(String::as_str)),
    );

    for group in settings.chunk_by(|left, right| Self::get_group(left) == Self::get_group(right)) {
      // Writing to a `String` never fails.
      let _ = write!(
        page,
        "\n## `{}`\n\n| Setting | Default | Takes | Description |\n| ------- | ------- | ----- | ----------- |\n",
        Self::get_group(&group[0])
      );

      for setting in group {
        let _ = writeln!(
          page,
          "| `{}` | {} | {} | {} |",
          setting.name,
          Self::format_default(setting, presets),
          Self::format_values(setting),
          GameDocsText::format_cell(&setting.about, &[])
        );
      }

      for setting in group.iter().filter(|setting| !setting.words.is_empty()) {
        page.push_str(&GameDocsText::list_words(&setting.name, &setting.words));
      }
    }

    page
  }

  /// Returns the name of the group that holds `setting`, the first word of its path.
  fn get_group(setting: &GameSettingDescription) -> &str {
    setting.name.split('.').next().unwrap_or(&setting.name)
  }

  /// Formats what `setting` takes, with the meaning of `none` when it may be unset.
  fn format_values(setting: &GameSettingDescription) -> String {
    // A setting whose words only a running game knows, such as its GPUs, describes them.
    let values: String = match setting.schema.get("description").and_then(Value::as_str) {
      Some(description) => String::from(description),
      None => GameDocsSchema::describe(&setting.schema),
    };

    match &setting.unset {
      Some(unset) => format!("{values}, or `none`: {}", Markdown::escape_prose_cell(unset)),
      None => values,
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
        format!("`{}`", Markdown::escape_cell(value))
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
