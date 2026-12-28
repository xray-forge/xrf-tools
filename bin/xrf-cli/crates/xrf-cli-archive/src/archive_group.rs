use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `archive` domain.
pub struct ArchiveGroup;

impl ArchiveGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "archive",
      label: "Archive",
      about: "List, search, check, extract, unpack and pack game archives",
      category: Some(CommandCategory::Archives),
      commands: vec![
        crate::extract::ExtractCommand::new_box(),
        crate::find::FindCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::list::ListCommand::new_box(),
        crate::pack::PackCommand::new_box(),
        crate::pack_patch::PackPatchCommand::new_box(),
        crate::unpack::UnpackCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
