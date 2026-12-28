use xray_particles::ParticlesFile;
use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_ltx::DirectoryImportExport;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_form::SourceForm;

/// Source form of a particle library: its effects, its groups and its header.
pub(crate) struct ParticlesForm;

impl SourceForm for ParticlesForm {
  fn holds(&self, _asset: &XrayLogicalPath, name: &str) -> bool {
    ParticlesFile::UNPACKED_FILE_NAMES.contains(&name)
  }

  fn unpack(&self, _asset: &XrayLogicalPath, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult {
    ParticlesFile::read_from_bytes(bytes)?.export(directory)
  }

  fn pack(&self, _asset: &XrayLogicalPath, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    ParticlesFile::import(directory)?.write_to(&mut bytes)?;

    Ok(bytes)
  }
}
