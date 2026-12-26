use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `externs` domain.
pub struct ExternsGroup;

impl ExternsGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "externs",
      label: "Externs",
      about: "Script extern export tools",
      commands: vec![crate::export::ExportCommand::new_box()],
    }
  }
}
