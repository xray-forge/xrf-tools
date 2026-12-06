use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `thm` domain and the operations it exposes.
pub struct ThmGroup;

impl ThmGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "thm",
      label: "THM",
      about: "THM texture metadata tools",
      commands: vec![
        crate::bump_alignment::BumpAlignmentCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::patch_bump::PatchBumpCommand::new_box(),
        crate::set_field::SetFieldCommand::new_box(),
        crate::write::WriteCommand::new_box(),
      ],
    }
  }
}
