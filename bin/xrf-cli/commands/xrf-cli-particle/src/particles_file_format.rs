use std::path::Path;

use xrf_cli_core::packed_file::PackedFileFormat;
use xrf_error::XrfResult;
use xrf_particles::ParticlesFile;

/// A particle library as the shared packed-file commands read and write it.
pub(crate) struct ParticlesFileFormat;

impl PackedFileFormat for ParticlesFileFormat {
  const NOUN: &'static str = "particles file";
  const FILE_NAME: &'static str = ParticlesFile::FILE_NAME;
  const READ_CHECK: &'static str = "particles.read";

  type File = ParticlesFile;
  type Unpacked = ();

  fn read(path: &Path) -> XrfResult<ParticlesFile> {
    ParticlesFile::read_from_path(&path)
  }

  fn import(path: &Path) -> XrfResult<ParticlesFile> {
    ParticlesFile::import_from_path(&path)
  }

  fn write(file: &ParticlesFile, path: &Path) -> XrfResult {
    file.write_to_path(&path)
  }

  fn export(file: &ParticlesFile, path: &Path) -> XrfResult {
    file.export_to_path(&path)
  }
}
