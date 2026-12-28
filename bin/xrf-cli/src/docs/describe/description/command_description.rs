use clap::{Arg, Command};
use serde::Serialize;
use xrf_cli_core::arguments::ReportingArguments;
use xrf_cli_core::command::CommandExample;

use super::argument_description::ArgumentDescription;
use super::required_choice_description::RequiredChoiceDescription;

/// Command as its clap definition states it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CommandDescription {
  pub name: String,
  /// Name with the binary and the group, as typed.
  pub full_name: String,
  pub about: String,
  pub usage: String,
  pub examples: &'static [CommandExample],
  pub required_choices: Vec<RequiredChoiceDescription>,
  /// The command's own arguments, in declaration order.
  pub arguments: Vec<ArgumentDescription>,
}

impl CommandDescription {
  /// Reads `command` of the group `slug`. Its usage line counts the options every command shares, and its arguments
  /// leave them out.
  pub(crate) fn new(slug: &str, command: Command, examples: &'static [CommandExample]) -> Self {
    let mut command: Command = ReportingArguments::declare(command);

    command.build();

    let usage: String = command.render_usage().to_string();

    Self {
      name: command.get_name().to_owned(),
      full_name: format!("xrf-cli {slug} {}", command.get_name()),
      about: command.get_about().map(ToString::to_string).unwrap_or_default(),
      usage: format!("xrf-cli {slug} {}", usage.trim_start_matches("Usage: ")),
      examples,
      required_choices: RequiredChoiceDescription::list_of(&command),
      arguments: command
        .get_arguments()
        .filter(|argument| !argument.is_global_set() && Self::is_described(argument))
        .map(ArgumentDescription::from)
        .collect(),
    }
  }

  /// Lists the options every command shares.
  pub(crate) fn list_shared_arguments() -> Vec<ArgumentDescription> {
    ReportingArguments::declare(Command::new("xrf-cli"))
      .get_arguments()
      .map(ArgumentDescription::from)
      .collect()
  }

  fn is_described(argument: &Arg) -> bool {
    !argument.is_hide_set() && !matches!(argument.get_id().as_str(), "help" | "version")
  }
}

#[cfg(test)]
mod tests {
  use clap::builder::PossibleValue;
  use clap::{Arg, ArgAction, ArgGroup, Command};

  use super::CommandDescription;
  use crate::docs::describe::description::ArgumentDescription;
  use crate::docs::describe::description::required_choice_description::RequiredChoiceDescription;

  fn build_description() -> CommandDescription {
    CommandDescription::new(
      "example",
      Command::new("run")
        .about("Example command")
        .arg(Arg::new("root").help("Positional path").value_name("ROOT"))
        .arg(
          Arg::new("language")
            .short('l')
            .long("language")
            .default_value("all")
            .value_parser([
              PossibleValue::new("all").help("Every language"),
              PossibleValue::new("ukr"),
            ]),
        )
        .arg(Arg::new("checks").long("checks").required(true).num_args(1..))
        .arg(Arg::new("sort").long("no-sort").action(ArgAction::SetFalse))
        .group(ArgGroup::new("order").args(["root", "sort"]).required(true)),
      &[],
    )
  }

  #[test]
  fn reads_the_command_with_its_group_and_leaves_shared_options_out() {
    let description: CommandDescription = build_description();

    assert_eq!(description.full_name, "xrf-cli example run");
    assert_eq!(description.about, "Example command");
    assert!(
      description.usage.starts_with("xrf-cli example run [OPTIONS]"),
      "{}",
      description.usage
    );
    assert_eq!(
      description
        .arguments
        .iter()
        .map(|argument| argument.id.as_str())
        .collect::<Vec<&str>>(),
      ["ROOT", "language", "checks", "no-sort"]
    );
  }

  #[test]
  fn reads_the_shape_of_each_argument() {
    let description: CommandDescription = build_description();
    let [root, language, checks, sort] = description.arguments.as_slice() else {
      panic!("four arguments are declared");
    };

    assert_eq!(root.display, "<ROOT>");
    assert!(root.is_positional && !root.is_required);
    assert_eq!(language.display, "-l, --language <language>");
    assert_eq!(language.default_value.as_deref(), Some("all"));
    assert_eq!(
      language
        .values
        .iter()
        .map(|value| (value.name.as_str(), value.help.as_deref()))
        .collect::<Vec<(&str, Option<&str>)>>(),
      [("all", Some("Every language")), ("ukr", None)]
    );
    assert_eq!(checks.display, "--checks <checks>...");
    assert!(checks.is_required);
    assert_eq!(sort.display, "--no-sort");
    assert!(sort.default_value.is_none() && sort.values.is_empty());
  }

  #[test]
  fn reads_a_required_choice_between_arguments() {
    let description: CommandDescription = build_description();
    let choices: &[RequiredChoiceDescription] = &description.required_choices;

    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].arguments, ["<ROOT>", "--no-sort"]);
    assert!(!choices[0].is_multiple);
  }

  #[test]
  fn lists_the_shared_options() {
    let shared: Vec<ArgumentDescription> = CommandDescription::list_shared_arguments();

    assert_eq!(
      shared
        .iter()
        .map(|argument| argument.id.as_str())
        .collect::<Vec<&str>>(),
      ["silent", "verbose", "json", "report"]
    );
  }
}
