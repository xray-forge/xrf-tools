use clap::{Arg, ArgAction};
use serde::Serialize;

use super::argument_value_description::ArgumentValueDescription;

/// Argument as an entry of the description.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArgumentDescription {
  /// Name in its address on a page: the long flag without its dashes, or the name of a positional's value.
  pub id: String,
  /// Every flag of the argument with its value, such as `-d, --dest <dest>`.
  pub display: String,
  pub help: Option<String>,
  pub is_positional: bool,
  pub is_required: bool,
  pub default_value: Option<String>,
  pub values: Vec<ArgumentValueDescription>,
}

impl ArgumentDescription {
  /// Formats the name that stands for `argument` in a sentence: `--dest` or `<path>`.
  pub(super) fn format_name(argument: &Arg) -> String {
    match argument.get_long() {
      Some(long) => format!("--{long}"),
      None => format!("<{}>", Self::get_value_name(argument)),
    }
  }

  fn get_value_name(argument: &Arg) -> String {
    argument
      .get_value_names()
      .and_then(|names| names.first())
      .map_or_else(|| argument.get_id().to_string(), ToString::to_string)
  }

  fn format_display(argument: &Arg, takes_value: bool) -> String {
    let is_multiple: bool = matches!(argument.get_action(), ArgAction::Append)
      || argument.get_num_args().is_some_and(|range| range.max_values() > 1);
    let value: String = format!(
      "<{}>{}",
      Self::get_value_name(argument),
      if is_multiple { "..." } else { "" }
    );

    if argument.is_positional() {
      return value;
    }

    let flags: String = [
      argument.get_short().map(|short| format!("-{short}")),
      argument.get_long().map(|long| format!("--{long}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<String>>()
    .join(", ");

    if takes_value { format!("{flags} {value}") } else { flags }
  }
}

impl From<&Arg> for ArgumentDescription {
  fn from(argument: &Arg) -> Self {
    let takes_value: bool = matches!(argument.get_action(), ArgAction::Set | ArgAction::Append);
    let defaults: Vec<String> = argument
      .get_default_values()
      .iter()
      .map(|value| value.to_string_lossy().into_owned())
      .collect();

    Self {
      id: argument
        .get_long()
        .map_or_else(|| Self::get_value_name(argument), ToOwned::to_owned),
      display: Self::format_display(argument, takes_value),
      help: argument.get_help().map(ToString::to_string),
      is_positional: argument.is_positional(),
      is_required: argument.is_required_set(),
      // A switch has an implicit default of "false", which says nothing.
      default_value: (takes_value && !defaults.is_empty()).then(|| defaults.join(",")),
      // Clap gives a switch the values "true" and "false".
      values: argument
        .get_possible_values()
        .iter()
        .filter(|value| takes_value && !value.is_hide_set())
        .map(ArgumentValueDescription::from)
        .collect(),
    }
  }
}
