use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `xray-omf` domain.
pub struct OmfGroup;

impl OmfGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-omf",
      label: "X-Ray OMF",
      about: "Inspect, copy, filter, rename and repack OMF model animations",
      category: Some(CommandCategory::Assets),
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
