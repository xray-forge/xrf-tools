use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `dialog` domain.
pub struct DialogGroup;

impl DialogGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "dialog",
      label: "Dialog",
      about: "Dialog inspection tools",
      commands: vec![
        crate::find::FindCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::inspect::InspectCommand::new_box(),
        crate::list::ListCommand::new_box(),
      ],
    }
  }
}
