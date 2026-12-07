use std::path::Path;

use xrf_error::XrfResult;
use xrf_spawn::SpawnFile;

use crate::output::spawn_file_writer::SpawnFileWriter;

/// Writes the spawn atomically at its path.
#[derive(Debug, Default)]
pub struct SpawnDiskWriter;

impl SpawnFileWriter for SpawnDiskWriter {
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult {
    file.write_to_path(&path)
  }
}
