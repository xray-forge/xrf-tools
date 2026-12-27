use std::fmt::Write;

use xrf_collections::BTreeMap;
use xrf_game_wire::{GameConsoleCommandDescription, GameConsoleDescription};

use crate::docs::game_docs_schema::GameDocsSchema;
use crate::docs::game_docs_text::GameDocsText;

/// Page of the console: every command a line can run.
pub(crate) struct GameConsolePage;

impl GameConsolePage {
  const INTRODUCTION: &'static str = "# Console

Commands of the game's console, which `xrf-game console` runs from a file too. A line is a command's name and its
arguments, split by spaces. A [setting](settings.md) is read by its path alone and set by its path and a value.
";

  pub(crate) fn write(console: &GameConsoleDescription) -> String {
    let mut page: String = String::from(Self::INTRODUCTION);

    page.push_str(&Self::write_index(&console.commands));

    for command in &console.commands {
      page.push_str(&Self::write_command(command));
    }

    page
  }

  /// Writes the table of the groups with links to their commands, after a row of the commands in no group.
  fn write_index(commands: &[GameConsoleCommandDescription]) -> String {
    let mut groups: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut text: String = String::from("\n| Group | Commands |\n| ----- | -------- |\n");

    for command in commands {
      let group: &str = command.name.split(' ').next().unwrap_or_default();

      groups
        .entry(group)
        .or_default()
        .push(GameDocsText::format_section_link(&command.name));
    }

    let (grouped, single): (Vec<_>, Vec<_>) = groups.into_iter().partition(|(_, links)| links.len() > 1);
    let single: Vec<String> = single.into_iter().flat_map(|(_, links)| links).collect();

    // Writing to a `String` never fails.
    let _ = writeln!(text, "| | {} |", single.join(", "));

    for (group, links) in grouped {
      let _ = writeln!(text, "| `{group}` | {} |", links.join(", "));
    }

    text
  }

  fn write_command(command: &GameConsoleCommandDescription) -> String {
    let GameConsoleCommandDescription {
      name,
      about,
      availability,
      usage,
      input,
      exposure,
      answer: _,
    } = command;
    let mut text: String = format!(
      "\n## `{name}`\n\n{}\n\n```txt\n{}\n```\n{}",
      GameDocsText::format_about(about, *availability),
      format!("{name} {usage}").trim_end(),
      GameDocsSchema::write_arguments(input)
    );

    if let Some(call) = exposure {
      // Writing to a `String` never fails.
      let _ = writeln!(text, "\nThe bridge offers it as the tool `game_{call}`.");
    }

    text
  }
}
