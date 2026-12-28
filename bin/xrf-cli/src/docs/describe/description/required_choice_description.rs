use clap::{Arg, ArgGroup, Command};
use serde::Serialize;

use super::argument_description::ArgumentDescription;

/// Arguments of which a command requires at least one.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RequiredChoiceDescription {
  /// Name of each argument, such as `--to` or `<path>`.
  pub arguments: Vec<String>,
  /// Whether several can be given together.
  pub is_multiple: bool,
}

impl RequiredChoiceDescription {
  /// Lists the choices `command` requires, in declaration order.
  pub(super) fn list_of(command: &Command) -> Vec<Self> {
    command
      .get_groups()
      .filter(|group| group.is_required_set())
      .map(|group| Self {
        arguments: group
          .get_args()
          .filter_map(|id| command.get_arguments().find(|argument| argument.get_id() == id))
          .map(|argument: &Arg| ArgumentDescription::format_name(argument))
          .collect(),
        // Clap reads this flag through `&mut self`.
        is_multiple: ArgGroup::clone(group).is_multiple(),
      })
      .collect()
  }
}
