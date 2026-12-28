use xrf_cli_core::command::CommandExample;

use super::argument_entry::ArgumentEntry;
use super::prose::Prose;
use crate::docs::generate::reference::{ArgumentReference, CommandReference, RequiredChoiceReference};

/// Page of one command: its usage, examples and an entry for each of its arguments.
pub(super) struct CommandPage;

impl CommandPage {
  /// Renders the page; `shared` are the options that it only names, with a link to their page.
  pub(super) fn render(command: &CommandReference, shared: &[ArgumentReference]) -> String {
    let (summary, details): (&str, &str) = Prose::split_summary(&command.about);
    let mut page: String = format!("# `{}`\n\n{}\n", command.full_name, Prose::render(summary));

    if !details.is_empty() {
      page.push_str(&format!("\n{}\n", Prose::render(details)));
    }

    page.push_str(&format!("\n```txt\n{}\n```\n", command.usage));

    for choice in &command.required_choices {
      page.push_str(&format!("\n{}\n", Self::render_choice(choice)));
    }

    page.push_str(&format!("\n{}\n", Self::render_shared(shared)));
    page.push_str(&Self::render_examples(command.examples));
    page.push_str(&ArgumentEntry::render_section(
      "Arguments",
      command.arguments.iter().filter(|argument| argument.is_positional),
    ));
    page.push_str(&ArgumentEntry::render_section(
      "Options",
      command.arguments.iter().filter(|argument| !argument.is_positional),
    ));

    page
  }

  fn render_choice(choice: &RequiredChoiceReference) -> String {
    format!(
      "{} of {} is required.",
      if choice.is_multiple { "At least one" } else { "One" },
      Self::join_names(choice.arguments.iter())
    )
  }

  fn render_shared(shared: &[ArgumentReference]) -> String {
    let names: Vec<String> = shared.iter().map(|argument| format!("--{}", argument.id)).collect();

    format!(
      "It also takes the [shared options](../shared-options.md) {}.",
      Self::join_names(names.iter())
    )
  }

  fn render_examples(examples: &[CommandExample]) -> String {
    if examples.is_empty() {
      return String::new();
    }

    let items: String = examples
      .iter()
      .map(|example| format!("\n{}:\n\n```powershell\n{}\n```\n", example.about, example.line))
      .collect();

    format!("\n## Examples\n{items}")
  }

  /// Joins names as code: `a`, `b` and `c`.
  fn join_names<'a>(names: impl Iterator<Item = &'a String>) -> String {
    let names: Vec<String> = names.map(|name| format!("`{name}`")).collect();

    match names.split_last() {
      Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
      _ => names.concat(),
    }
  }
}

#[cfg(test)]
mod tests {
  use clap::builder::PossibleValue;
  use clap::{Arg, ArgAction, ArgGroup, Command};
  use xrf_cli_core::command::CommandExample;

  use super::CommandPage;
  use crate::docs::generate::reference::CommandReference;

  #[test]
  fn renders_an_entry_with_its_own_address_for_each_argument() {
    let command: CommandReference = CommandReference::new(
      "level",
      Command::new("build")
        .about("Build a scene. It writes level.game for <name>")
        .arg(Arg::new("path").help("Path to the .level").required(true))
        .arg(
          Arg::new("quality")
            .short('q')
            .long("quality")
            .help("Quality of the light")
            .default_value("scene")
            .value_parser([
              PossibleValue::new("scene").help("Reads build.prj"),
              PossibleValue::new("draft"),
            ]),
        )
        .arg(Arg::new("format").long("format").value_parser(["dds", "png"]))
        .arg(Arg::new("force").long("force").action(ArgAction::SetTrue))
        .group(ArgGroup::new("choice").args(["format", "force"]).required(true)),
      &[CommandExample {
        about: "Build a level",
        line: "xrf-cli level build ./zaton.level --force",
      }],
    );

    assert_eq!(
      CommandPage::render(&command, &CommandReference::list_shared_arguments()),
      "\
# `xrf-cli level build`

Build a scene.

It writes `level.game` for `<name>`.

```txt
xrf-cli level build [OPTIONS] <--format <format>|--force> <path>
```

One of `--format` and `--force` is required.

It also takes the [shared options](../shared-options.md) `--silent`, `--verbose`, `--json` and `--report`.

## Examples

Build a level:

```powershell
xrf-cli level build ./zaton.level --force
```

## Arguments

### `<path>` {#path}

Required.

Path to the `.level`.

## Options

### `-q, --quality <quality>` {#quality}

Default: `scene`.

Quality of the light.

Values:

- `scene`: Reads `build.prj`.
- `draft`

### `--format <format>` {#format}

Values: `dds`, `png`.

### `--force` {#force}
"
    );
  }
}
