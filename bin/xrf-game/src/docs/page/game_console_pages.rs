use std::fmt::Write;

use xrf_collections::BTreeMap;
use xrf_fs::GeneratedFile;
use xrf_game_wire::{GameConsoleCommandDescription, GameConsoleDescription};

use crate::docs::entry::game_docs_argument::GameDocsArgument;
use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_text::GameDocsText;

/// Pages of the console's commands, under `console/`: one for each group, and one for the commands in none.
pub(crate) struct GameConsolePages;

impl GameConsolePages {
  /// Name of the page of the commands in no group.
  const GENERAL: &'static str = "general";

  const INTRODUCTION: &'static str = "# Console

Commands of the game's console. [`xrf-game console`](../command-line/console.md) runs them from a file too. A line is
the name of a command and its arguments, split by spaces. The path of a [setting](../settings/index.md) alone shows its
value, and with a value sets it.

A command marked \"Development runs only\" needs a run with
[`--development`](../command-line/shared-options.md#development).

| Group | Commands |
| --- | --- |
";

  pub(crate) fn list(console: &GameConsoleDescription) -> Vec<GeneratedFile> {
    let mut groups: BTreeMap<&str, Vec<&GameConsoleCommandDescription>> = BTreeMap::new();

    for command in &console.commands {
      let group: &str = command.name.split(' ').next().unwrap_or_default();

      groups.entry(group).or_default().push(command);
    }

    let (groups, single): (Vec<_>, Vec<_>) = groups.into_iter().partition(|(_, commands)| commands.len() > 1);
    let general: Vec<&GameConsoleCommandDescription> = single.into_iter().flat_map(|(_, commands)| commands).collect();
    let mut index: String = String::from(Self::INTRODUCTION);
    let mut files: Vec<GeneratedFile> = Vec::new();

    for (name, commands) in [(Self::GENERAL, general)].into_iter().chain(groups) {
      let title: String = if name == Self::GENERAL {
        String::from("General commands")
      } else {
        format!("`{name}` commands")
      };
      let links: Vec<String> = commands
        .iter()
        .map(|command| GameDocsText::format_link(&command.name, &format!("./{name}.md#{}", Self::get_id(command))))
        .collect();

      // Writing to a `String` never fails.
      let _ = writeln!(index, "| [{name}](./{name}.md) | {} |", links.join(", "));

      files.push(GameDocs::create_page(
        &format!("console/{name}.md"),
        &format!(
          "# {title}\n{}",
          commands.into_iter().map(Self::write_command).collect::<String>()
        ),
      ));
    }

    files.insert(0, GameDocs::create_page("console/index.md", &index));

    files
  }

  /// Returns the address of `command` on its page.
  fn get_id(command: &GameConsoleCommandDescription) -> String {
    command.name.replace(' ', "-")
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
    let id: String = Self::get_id(command);
    let mut text: String = format!(
      "\n## `{name}` {{#{id}}}\n\n{}\n\n```txt\n{}\n```\n",
      GameDocsText::format_about(about, *availability),
      format!("{name} {usage}").trim_end(),
    );

    if let Some(call) = exposure {
      // Writing to a `String` never fails.
      let _ = writeln!(text, "\nThe bridge offers it as the tool `game_{call}`.");
    }

    // The words of the usage in order, since the schema holds the arguments by name.
    let words: Vec<&str> = usage
      .split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_')
      .collect();
    let mut arguments: Vec<GameDocsArgument<'_>> = GameDocsArgument::list(input);

    arguments.sort_by_key(|argument| {
      // A point is written as its numbers, not by its name, and comes before the words that follow it.
      let name: &str = if argument.is_boolean() && !words.contains(&argument.name) {
        "on"
      } else {
        argument.name
      };

      words.iter().position(|word| *word == name).unwrap_or_default()
    });
    text.extend(
      arguments
        .iter()
        .map(|argument| Self::create_entry(argument, &id, &words).write(3)),
    );

    text
  }

  /// Creates the entry of `argument`, named as `words`, those of the usage, write it.
  fn create_entry(argument: &GameDocsArgument<'_>, owner: &str, words: &[&str]) -> GameDocsEntry {
    let entry: GameDocsEntry = argument.create_entry(owner);

    if !argument.is_boolean() {
      return GameDocsEntry {
        name: format!("<{}>", argument.name),
        ..entry
      };
    }

    // A flag is its own name typed or left out, and a switch is one of two words.
    if words.contains(&argument.name) {
      GameDocsEntry { takes: None, ..entry }
    } else {
      GameDocsEntry {
        name: String::from("on|off"),
        takes: None,
        ..entry
      }
    }
  }
}
