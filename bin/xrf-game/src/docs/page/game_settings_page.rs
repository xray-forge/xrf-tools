use std::fmt::Write;

use xrf_game_settings::{GamePreset, GameSettingEntry, GameSettingHelp};
use xrf_text::Markdown;

use crate::docs::game_docs_text::GameDocsText;

/// Page of the settings by their groups, from the settings' schema.
pub(crate) struct GameSettingsPage;

impl GameSettingsPage {
  const INTRODUCTION: &'static str = "# Settings

A setting is written by its path in the settings file, in the [console](console.md) (`view.shadows.resolution 2048`)
and in `--set view.shadows.resolution=2048`. Its default comes from the preset, which `--preset` chooses.
";

  pub(crate) fn write() -> String {
    let presets: Vec<Vec<GameSettingEntry>> = GamePreset::ALL
      .into_iter()
      .map(|preset| preset.get_settings().get_entries())
      .collect();
    let names: Vec<&str> = GamePreset::ALL.into_iter().map(GamePreset::get_name).collect();
    let mut page: String = format!(
      "{}\nThe presets are {}; without a choice, the game uses `{}`. Where their defaults differ, the table names each.\n",
      Self::INTRODUCTION,
      GameDocsText::format_words(names),
      GamePreset::default().get_name()
    );
    let mut open: &str = "";

    for entry in presets.first().into_iter().flatten() {
      let path: &str = &entry.path;
      let group: &str = path.split('.').next().unwrap_or(path);

      if group != open {
        // Writing to a `String` never fails.
        let _ = write!(
          page,
          "\n## `{group}`\n\n| Setting | Default | Takes |\n| ------- | ------- | ----- |\n"
        );
        open = group;
      }

      let _ = writeln!(
        page,
        "| `{path}` | {} | {} |",
        Self::format_default(&presets, path),
        Markdown::escape_prose_cell(&GameSettingHelp::list_lines(path).unwrap_or_default().join(", "))
      );
    }

    page
  }

  /// Formats the value of the setting at `path` in each preset, once when they agree.
  fn format_default(presets: &[Vec<GameSettingEntry>], path: &str) -> String {
    let values: Vec<&str> = presets
      .iter()
      .filter_map(|entries| entries.iter().find(|entry| entry.path == path))
      .map(|entry| entry.value.as_str())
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
      _ => GamePreset::ALL
        .into_iter()
        .zip(values)
        .map(|(preset, value)| format!("{} in {}", format_value(value), preset.get_name()))
        .collect::<Vec<String>>()
        .join(", "),
    }
  }
}
