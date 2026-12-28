use serde::Serialize;
use xrf_cli_core::command::{CommandCategory, CommandGroup};

use super::command_description::CommandDescription;

/// Command group with its commands.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GroupDescription {
  pub slug: &'static str,
  pub label: &'static str,
  pub about: &'static str,
  /// Title of the category it is listed under.
  pub category: Option<&'static str>,
  pub commands: Vec<CommandDescription>,
}

impl From<&CommandGroup> for GroupDescription {
  fn from(group: &CommandGroup) -> Self {
    Self {
      slug: group.slug,
      label: group.label,
      about: group.about,
      category: group.category.map(CommandCategory::get_title),
      commands: group
        .commands
        .iter()
        .map(|command| CommandDescription::new(group.slug, command.init(), command.list_examples()))
        .collect(),
    }
  }
}
