use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `thm` domain.
pub struct ThmGroup;

impl ThmGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "thm",
      label: "THM",
      about: "Inspect, write and edit THM texture descriptors",
      category: Some(CommandCategory::Assets),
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
