use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `omf` domain and the operations it exposes.
pub struct OmfGroup;

impl OmfGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "omf",
      label: "OMF",
      about: "OMF motion tools",
      commands: vec![
        crate::duplicate_motion::DuplicateMotionCommand::new_box(),
        crate::filter_motions::FilterMotionsCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::rename_motions::RenameMotionsCommand::new_box(),
        crate::repack::RepackCommand::new_box(),
      ],
    }
  }
}
