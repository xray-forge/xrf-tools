use xray_spawn::AnySpawnFile;
use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_form::SourceForm;

/// Source form of a spawn: its objects, and for a game spawn also its patrols and graph. The files in the directory
/// tell which of the two `.spawn` formats it is.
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
