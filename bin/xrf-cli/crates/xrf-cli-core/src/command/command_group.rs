use clap::Command;

use crate::command::{CommandCategory, GenericCommand};

/// Domain of related commands, registered in the CLI and in the generated reference.
///
/// Each domain declares its group in its crate's `<domain>_group.rs`.
pub struct CommandGroup {
  /// Lowercase name of the domain on the command line.
  pub slug: &'static str,
  /// Display name of the domain, with acronyms in capitals.
  pub label: &'static str,
  /// Purpose of its commands, in the root help and the documentation.
  pub about: &'static str,
  /// Category in the documentation; `None` for an internal group, which help and documentation leave out.
  pub category: Option<CommandCategory>,
  pub commands: Vec<Box<dyn GenericCommand>>,
}

impl CommandGroup {
  /// Returns whether help and documentation leave the group out. Its commands still run.
  pub fn is_internal(&self) -> bool {
    self.category.is_none()
  }

  /// Builds the domain's clap command with its operations.
  pub fn init(&self) -> Command {
    self.commands.iter().fold(
      Command::new(self.slug)
        .about(self.about)
        .arg_required_else_help(true)
        .hide(self.is_internal()),
      |group, command| group.subcommand(command.init()),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::CommandGroup;
  use crate::command::CommandCategory;

  fn create_group(category: Option<CommandCategory>) -> CommandGroup {
    CommandGroup {
      slug: "example",
      label: "Example",
      about: "Read examples",
      category,
      commands: Vec::new(),
    }
  }

  #[test]
  fn help_leaves_out_a_group_without_a_category() {
    assert!(create_group(None).init().is_hide_set());
    assert!(!create_group(Some(CommandCategory::Levels)).init().is_hide_set());
  }
}
