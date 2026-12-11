use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_ltx::DirectoryImportExport;
use xrf_particles::ParticlesFile;

use crate::form::directory_form::DirectoryForm;

/// A particle library as its effects, its groups and its header.
pub(crate) struct ParticlesForm;

impl DirectoryForm for ParticlesForm {
  fn holds(&self, name: &str) -> bool {
    ParticlesFile::UNPACKED_FILE_NAMES.contains(&name)
  }

  fn unpack(&self, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult {
    ParticlesFile::read_from_bytes(bytes)?.export(directory)
  }

  fn pack(&self, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    ParticlesFile::import(directory)?.write_to(&mut bytes)?;

    Ok(bytes)
  }
}
