use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};
use xrf_cli_core::packed_file;

use crate::particles_file_format::ParticlesFileFormat;

/// Command group of the `xray-particle` domain.
pub struct ParticleGroup;

impl ParticleGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "xray-particle",
      label: "X-Ray particle",
      about: "List, search, inspect, check, unpack and pack particle effects",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::find::FindCommand::new_box(),
        crate::info::InfoCommand::new_box(),
        crate::inspect::InspectCommand::new_box(),
        crate::list::ListCommand::new_box(),
        packed_file::PackCommand::<ParticlesFileFormat>::new_box(),
        packed_file::RepackCommand::<ParticlesFileFormat>::new_box(),
        packed_file::ReUnpackCommand::<ParticlesFileFormat>::new_box(),
        packed_file::UnpackCommand::<ParticlesFileFormat>::new_box(),
        packed_file::VerifyCommand::<ParticlesFileFormat>::new_box(),
      ],
    }
  }
}
