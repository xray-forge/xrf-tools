use xrf_cli_core::command::{CommandCategory, CommandGroup};

use super::command_reference::CommandReference;

/// Command group as the reference describes it.
pub(crate) struct GroupReference {
  pub slug: &'static str,
  pub label: &'static str,
  pub about: &'static str,
  pub category: Option<CommandCategory>,
  pub commands: Vec<CommandReference>,
}

impl From<&CommandGroup> for GroupReference {
  fn from(group: &CommandGroup) -> Self {
    Self {
      slug: group.slug,
      label: group.label,
      about: group.about,
      category: group.category,
      commands: group
        .commands
        .iter()
        .map(|command| CommandReference::new(group.slug, command.init(), command.list_examples()))
        .collect(),
    }
  }
}
