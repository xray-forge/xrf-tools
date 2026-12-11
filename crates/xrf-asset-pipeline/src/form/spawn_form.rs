use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_spawn::AnySpawnFile;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_form::SourceForm;

/// A spawn as its objects, and a game spawn's patrols and graph. Which of the two formats named `.spawn` a directory
/// holds is told by its files.
pub(crate) struct SpawnForm;

impl SourceForm for SpawnForm {
  fn holds(&self, _asset: &XrayLogicalPath, name: &str) -> bool {
    AnySpawnFile::is_unpacked_name(name)
  }

  fn unpack(&self, _asset: &XrayLogicalPath, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult {
    AnySpawnFile::read_from_bytes(bytes)?.export(directory)?;

    Ok(())
  }

  fn pack(&self, _asset: &XrayLogicalPath, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    AnySpawnFile::import(directory)?.write_to(&mut bytes)?;

    Ok(bytes)
  }
}
