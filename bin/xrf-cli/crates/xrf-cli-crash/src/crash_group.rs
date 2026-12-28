use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `crash` domain.
pub struct CrashGroup;

impl CrashGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "crash",
      label: "Crash",
      about: "Crash report tools",
      commands: vec![crate::info::InfoCommand::new_box()],
    }
  }
}
