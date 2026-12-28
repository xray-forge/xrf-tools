use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `externs` domain.
pub struct ExternsGroup;

impl ExternsGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "externs",
      label: "Externs",
      about: "Export the script functions that TypeScript code declares for a game",
      category: Some(CommandCategory::Configs),
      commands: vec![crate::export::ExportCommand::new_box()],
    }
  }
}
