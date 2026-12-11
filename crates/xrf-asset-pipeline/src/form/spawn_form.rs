use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_spawn::AnySpawnFile;

use crate::form::directory_form::DirectoryForm;

/// A spawn as its objects, and a game spawn's patrols and graph. Which of the two formats named `.spawn` a directory
/// holds is told by its files.
pub(crate) struct SpawnForm;

impl DirectoryForm for SpawnForm {
  fn holds(&self, name: &str) -> bool {
    AnySpawnFile::is_unpacked_name(name)
  }

  fn unpack(&self, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult {
    AnySpawnFile::read_from_bytes(bytes)?.export(directory)?;

    Ok(())
  }

  fn pack(&self, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    AnySpawnFile::import(directory)?.write_to(&mut bytes)?;

    Ok(bytes)
  }
}
