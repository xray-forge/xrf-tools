use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `externs` domain and the operations it exposes.
pub struct ExternsGroup;

impl ExternsGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "externs",
      label: "Externs",
      about: "Script extern export tools",
      commands: vec![crate::export::ExportCommand::new_box()],
    }
  }
}
