use xrf_cli_core::command::{CommandGroup, GenericCommand};
use xrf_cli_core::packed_file;

use crate::spawn_file_format::SpawnFileFormat;

/// The `spawn` domain and the operations it exposes.
pub struct SpawnGroup;

impl SpawnGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "spawn",
      label: "Spawn",
      about: "Spawn file tools",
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
