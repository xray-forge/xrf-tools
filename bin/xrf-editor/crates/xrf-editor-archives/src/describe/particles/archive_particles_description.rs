use serde::Serialize;
use xray_particles::ParticlesFile;
use xrf_collections::HashSet;
use xrf_error::XrfResult;

use crate::describe::particles::archive_particles_effect::ArchiveParticlesEffect;
use crate::describe::particles::archive_particles_group::ArchiveParticlesGroup;
use crate::describe::particles::archive_particles_library::ArchiveParticlesLibrary;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the particle library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveParticlesDescription {
  pub library: ArchiveParticlesLibrary,
  pub effects: Vec<ArchiveParticlesEffect>,
  pub groups: Vec<ArchiveParticlesGroup>,
}

impl ArchiveParticlesDescription {
  /// Reads the particle library of an entry and resolves its textures.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a particle library.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: ParticlesFile = ParticlesFile::read_from_bytes(source.read_bytes(name)?)?;

    let effects: Vec<ArchiveParticlesEffect> = ArchiveParticlesEffect::of_all(source, &file.effects.effects);
    let defined: HashSet<&str> = file.effects.effects.iter().map(|effect| effect.name.as_str()).collect();
    let groups: Vec<ArchiveParticlesGroup> = ArchiveParticlesGroup::of_all(&file.groups.groups, &defined);

    Ok(Self {
      library: ArchiveParticlesLibrary::of(file.header.version, &effects, &groups),
      effects,
      groups,
    })
  }
}
