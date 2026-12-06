use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `ltx` domain and the operations it exposes.
pub struct LtxGroup;

impl LtxGroup {
  /// The group, as dispatch and `docs generate` register it.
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
