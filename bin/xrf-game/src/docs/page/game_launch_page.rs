use std::fmt::Write;

use xrf_game_wire::{GameAvailability, GameLaunchDescription, GameLaunchOptionDescription, GameLaunchVerbDescription};
use xrf_text::Markdown;

use crate::docs::game_docs_text::GameDocsText;

/// Page of the command line: the bare one, which opens the menu, then every verb.
pub(crate) struct GameLaunchPage;

impl GameLaunchPage {
  const INTRODUCTION: &'static str = "# Command line

`xrf-game` alone opens the menu; a verb runs anything else. Options follow the verb. Every verb also takes `--help`.
";

  pub(crate) fn write(launch: &GameLaunchDescription) -> String {
    let mut page: String = String::from(Self::INTRODUCTION);
    let verbs: Vec<String> = launch
      .verbs
      .iter()
      .map(|verb| GameDocsText::format_section_link(&format!("xrf-game {}", verb.name)))
      .collect();

    // Writing to a `String` never fails.
    let _ = write!(
      page,
      "\nVerbs: {}.\n\n## `xrf-game`\n\nOpens the menu.\n{}",
      verbs.join(", "),
      Self::write_usage("xrf-game", &[], &launch.options)
    );

    for GameLaunchVerbDescription {
      name,
      about,
      arguments,
      options,
    } in &launch.verbs
    {
      let command: String = format!("xrf-game {name}");
      let _ = write!(
        page,
        "\n## `{command}`\n\n{}\n{}",
        GameDocsText::format_about(about, GameAvailability::Release),
        Self::write_usage(&command, arguments, options)
      );
    }

    page
  }

  /// Writes the usage of `command`, then the table of its arguments and options.
  fn write_usage(
    command: &str,
    arguments: &[GameLaunchOptionDescription],
    options: &[GameLaunchOptionDescription],
  ) -> String {
    let options: Vec<&GameLaunchOptionDescription> = options
      .iter()
      .filter(|option| !matches!(option.name.as_str(), "help" | "version"))
      .collect();
    let mut usage: String = String::from(command);
    let mut rows: String = String::new();

    for argument in arguments {
      let name: &str = Self::get_value_name(argument);

      usage.push_str(&if argument.is_required {
        format!(" <{name}>")
      } else {
        format!(" [{name}]")
      });
      rows.push_str(&Self::write_row(&format!("<{name}>"), argument));
    }

    if !options.is_empty() {
      usage.push_str(" [OPTIONS]");
    }

    for option in options {
      let display: String = if option.is_flag {
        format!("--{}", option.name)
      } else {
        format!("--{} <{}>", option.name, Self::get_value_name(option))
      };

      rows.push_str(&Self::write_row(&display, option));
    }

    let mut text: String = format!("\n```txt\n{usage}\n```\n");

    if !rows.is_empty() {
      text.push_str("\n| Option | Required | Default | Description |\n| ------ | -------- | ------- | ----------- |\n");
      text.push_str(&rows);
    }

    text
  }

  fn write_row(display: &str, option: &GameLaunchOptionDescription) -> String {
    let mut notes: Vec<String> = Vec::new();

    if !option.possible_values.is_empty() {
      notes.push(format!(
        "Possible values: {}.",
        GameDocsText::format_words(option.possible_values.iter().map(String::as_str))
      ));
    }

    if option.availability == GameAvailability::Development {
      notes.push(String::from(GameDocsText::DEVELOPMENT));
    }

    format!(
      "| `{}` | {} | {} | {} |\n",
      Markdown::escape_cell(display),
      GameDocsText::format_required(option.is_required),
      option
        .default
        .as_ref()
        .map(|value| format!("`{value}`"))
        .unwrap_or_default(),
      GameDocsText::format_cell(&option.help, &notes)
    )
  }

  fn get_value_name(option: &GameLaunchOptionDescription) -> &str {
    option.value_name.as_deref().unwrap_or(&option.name)
  }
}
