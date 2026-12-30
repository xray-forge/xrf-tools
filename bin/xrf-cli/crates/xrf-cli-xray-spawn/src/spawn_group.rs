use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};
use xrf_cli_core::packed_file;

use crate::spawn_file_format::SpawnFileFormat;

/// Command group of the `xray-spawn` domain.
pub struct SpawnGroup;

impl SpawnGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-spawn",
      label: "X-Ray spawn",
      about: "Inspect, check, unpack, pack and build spawn files, which place objects on levels",
      category: Some(CommandCategory::Levels),
      commands: vec![
        crate::build::BuildCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        packed_file::PackCommand::<SpawnFileFormat>::new_box(),
        packed_file::RepackCommand::<SpawnFileFormat>::new_box(),
        packed_file::ReUnpackCommand::<SpawnFileFormat>::new_box(),
        packed_file::UnpackCommand::<SpawnFileFormat>::new_box(),
        packed_file::VerifyCommand::<SpawnFileFormat>::new_box(),
      ],
    }
  }
}
