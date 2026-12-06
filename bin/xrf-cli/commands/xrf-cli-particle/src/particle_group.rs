use xrf_cli_core::command::{CommandGroup, GenericCommand};
use xrf_cli_core::packed_file;

use crate::particles_file_format::ParticlesFileFormat;

/// The `particle` domain and the operations it exposes.
pub struct ParticleGroup;

impl ParticleGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "particle",
      label: "Particle",
      about: "Particle library tools",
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
