use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// Command group of the `ltx` domain.
pub struct LtxGroup;

impl LtxGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "ltx",
      label: "LTX",
      about: "LTX configuration tools",
      commands: vec![
        crate::find::FindCommand::new_box(),
        crate::format::FormatCommand::new_box(),
        crate::inspect::InspectCommand::new_box(),
        crate::list::ListCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
