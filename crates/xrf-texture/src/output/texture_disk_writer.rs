use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;

use crate::output::TextureFileWriter;

/// Writer that puts each file at its path atomically, creating parent directories.
#[derive(Debug, Default)]
pub struct TextureDiskWriter;

impl TextureFileWriter for TextureDiskWriter {
  fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult {
    file.write_to_path(path)
  }
}
