use std::fmt::Write;

use xrf_fs::GeneratedFile;
use xrf_game_wire::{GameAvailability, GameLaunchDescription, GameLaunchOptionDescription, GameLaunchVerbDescription};

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs::GameDocs;
use crate::docs::game_docs_text::GameDocsText;
use crate::docs::launch::game_launch_entry::GameLaunchEntry;
use crate::docs::launch::game_launch_shared_option::GameLaunchSharedOption;

/// Command line that a page describes: the bare one or a verb's.
struct CommandLine<'a> {
  /// Words that start it, such as `xrf-game start`.
  words: &'a str,
  arguments: &'a [GameLaunchOptionDescription],
  options: &'a [GameLaunchOptionDescription],
}

/// Pages of the command line, under `command-line/`.
pub(crate) struct GameLaunchPages<'a> {
  launch: &'a GameLaunchDescription,
  shared: Vec<GameLaunchSharedOption<'a>>,
}

impl<'a> GameLaunchPages<'a> {
  const INTRODUCTION: &'static str = "# Command line

`xrf-game` alone opens the menu, and a command does anything else. Options follow the command. Add `--help` to a command
to list its options.
";

  const SHARED_OPTIONS: &'static str = "# Shared options

Options that several commands take with the same meaning.
";

  pub(crate) fn list(launch: &'a GameLaunchDescription) -> Vec<GeneratedFile> {
    let pages: Self = Self {
      launch,
      shared: GameLaunchSharedOption::list(launch),
    };
    let mut files: Vec<GeneratedFile> = vec![
      GameDocs::create_page("command-line/index.md", &pages.write_index()),
      GameDocs::create_page("command-line/shared-options.md", &pages.write_shared_options()),
    ];

    files.extend(
      launch
        .verbs
        .iter()
        .map(|verb| GameDocs::create_page(&format!("command-line/{}.md", verb.name), &pages.write_verb(verb))),
    );

    files
  }

  fn write_index(&self) -> String {
    let mut page: String = format!("{}\n| Command | Purpose |\n| --- | --- |\n", Self::INTRODUCTION);

    for verb in &self.launch.verbs {
      // Writing to a `String` never fails.
      let _ = writeln!(
        page,
        "| {} | {} |",
        GameDocsText::format_link(&verb.name, &format!("./{}.md", verb.name)),
        GameDocsText::format_summary_cell(&verb.about)
      );
    }

    page.push_str("\n## `xrf-game` {#xrf-game}\n\nOpens the menu.\n");
    page.push_str(&self.write_usage(
      &CommandLine {
        words: "xrf-game",
        arguments: &[],
        options: &self.launch.options,
      },
      3,
    ));

    page
  }

  fn write_verb(&self, verb: &GameLaunchVerbDescription) -> String {
    let command: String = format!("xrf-game {}", verb.name);

    format!(
      "# `{command}`\n\n{}\n{}",
      GameDocsText::format_about(&verb.about, GameAvailability::Release),
      self.write_usage(
        &CommandLine {
          words: &command,
          arguments: &verb.arguments,
          options: &verb.options,
        },
        2,
      )
    )
  }

  /// Writes the usage of `line`, the shared options it takes, then the entries of the rest under headings of `level`.
  fn write_usage(&self, line: &CommandLine<'_>, level: usize) -> String {
    let CommandLine {
      words,
      arguments,
      options,
    } = line;
    let mut usage: String = String::from(*words);
    let (shared, own): (Vec<&GameLaunchOptionDescription>, Vec<&GameLaunchOptionDescription>) = options
      .iter()
      .filter(|option| GameLaunchSharedOption::is_documented(option))
      .partition(|option| self.is_shared(option));

    for argument in *arguments {
      let name: &str = GameLaunchEntry::get_value_name(argument);

      usage.push_str(&if argument.is_required {
        format!(" <{name}>")
      } else {
        format!(" [{name}]")
      });
    }

    if !shared.is_empty() || !own.is_empty() {
      usage.push_str(" [OPTIONS]");
    }

    let mut text: String = format!("\n```txt\n{usage}\n```\n");

    if !shared.is_empty() {
      let links: Vec<String> = shared
        .iter()
        .map(|option| {
          GameDocsText::format_link(
            &format!("--{}", option.name),
            &format!("./shared-options.md#{}", option.name),
          )
        })
        .collect();

      // Writing to a `String` never fails.
      let _ = writeln!(text, "\nShared options: {}.", links.join(", "));
    }

    text.push_str(&Self::write_entries(
      "Arguments",
      arguments.iter().map(GameLaunchEntry::create_argument),
      level,
    ));
    text.push_str(&Self::write_entries(
      "Options",
      own.into_iter().map(GameLaunchEntry::create_option),
      level,
    ));

    text
  }

  /// Writes `entries` under a heading `title` of `level`, or nothing when there are none.
  fn write_entries(title: &str, entries: impl Iterator<Item = GameDocsEntry>, level: usize) -> String {
    let entries: String = entries.map(|entry| entry.write(level + 1)).collect();

    if entries.is_empty() {
      entries
    } else {
      format!("\n{} {title}\n{entries}", "#".repeat(level))
    }
  }

  fn write_shared_options(&self) -> String {
    let mut page: String = String::from(Self::SHARED_OPTIONS);

    for GameLaunchSharedOption { option, verbs } in &self.shared {
      let commands: Vec<String> = verbs
        .iter()
        .map(|verb| match *verb {
          "" => GameDocsText::format_link("xrf-game", "./index.md#xrf-game"),
          verb => GameDocsText::format_link(verb, &format!("./{verb}.md")),
        })
        .collect();
      let mut entry: GameDocsEntry = GameLaunchEntry::create_option(option);

      entry.about.push_str(&format!("\n\nTaken by {}.", commands.join(", ")));
      page.push_str(&entry.write(2));
    }

    page
  }

  fn is_shared(&self, option: &GameLaunchOptionDescription) -> bool {
    self.shared.iter().any(|shared| shared.option.name == option.name)
  }
}
