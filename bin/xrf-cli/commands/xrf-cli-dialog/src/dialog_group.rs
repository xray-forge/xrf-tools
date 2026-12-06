use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `dialog` domain and the operations it exposes.
pub struct DialogGroup;

impl DialogGroup {
  /// The group, as dispatch and `docs generate` register it.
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
