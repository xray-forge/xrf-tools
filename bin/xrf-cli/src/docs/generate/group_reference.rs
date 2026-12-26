use xrf_cli_core::arguments::ReportingArguments;
use xrf_cli_core::command::CommandGroup;

use super::command_reference::CommandReference;

/// Command group as its reference page shows it.
pub(crate) struct GroupReference {
  pub slug: &'static str,
  pub label: &'static str,
  pub commands: Vec<CommandReference>,
}

impl GroupReference {
  pub(crate) fn from_group(group: &CommandGroup) -> Self {
    Self {
      slug: group.slug,
      label: group.label,
      commands: group
        .commands
        .iter()
        // The reference includes the global reporting flags, which every command accepts.
        .map(|command| CommandReference::from_command(group.slug, ReportingArguments::declare(command.init())))
        .collect(),
    }
  }
}
