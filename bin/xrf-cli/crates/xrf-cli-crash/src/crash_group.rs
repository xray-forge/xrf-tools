use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `crash` domain.
pub struct CrashGroup;

impl CrashGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "crash",
      label: "Crash",
      about: "Print the calls that led to a crash, from its report",
      category: Some(CommandCategory::Diagnostics),
      commands: vec![crate::info::InfoCommand::new_box()],
    }
  }
}
