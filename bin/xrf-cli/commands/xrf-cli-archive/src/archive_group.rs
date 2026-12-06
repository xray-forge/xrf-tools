use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `archive` domain and the operations it exposes.
pub struct ArchiveGroup;

impl ArchiveGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "archive",
      label: "Archive",
      about: "X-Ray archive tools",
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
