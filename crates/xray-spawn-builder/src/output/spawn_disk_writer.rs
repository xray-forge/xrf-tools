use std::path::Path;

use xray_spawn::SpawnFile;
use xrf_error::XrfResult;

use crate::output::spawn_file_writer::SpawnFileWriter;

/// Writes the spawn atomically to its path.
#[derive(Debug, Default)]
pub struct SpawnDiskWriter;

impl SpawnFileWriter for SpawnDiskWriter {
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult {
    file.write_to_path(&path)
  }
}
