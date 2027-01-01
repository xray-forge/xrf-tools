use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_fs::StagedBatch;

use crate::output::TextureFileWriter;

/// Writer that stages each file beside its path, creating parent directories, until [`Self::publish`] puts them in
/// place together. One dropped before that writes none.
#[derive(Debug, Default)]
#[must_use]
pub struct TextureDiskWriter {
  staged: StagedBatch,
}

impl TextureDiskWriter {
  /// Puts every file written so far at its path.
  ///
  /// # Errors
  ///
  /// Returns an IO error naming the first path that cannot be replaced. The files before it are in place, and the rest
  /// are as they were.
  pub fn publish(self) -> XrfResult {
    Ok(self.staged.publish()?)
  }
}

impl TextureFileWriter for TextureDiskWriter {
  fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult {
    Ok(self.staged.stage_creating_directories(path, &file.write_to_bytes()?)?)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};
  use xrf_testing::GeneratedTree;

  use crate::output::{TextureDiskWriter, TextureFileWriter};

  #[test]
  fn a_file_that_cannot_be_written_leaves_the_ones_before_it_as_they_were() -> XrfResult {
    let root: PathBuf = GeneratedTree::fill_with("xrf-texture/output/refused", &["stone.dds", "file"], "old")?;
    let picture: RgbaImage = RgbaImage::from_pixel(4, 4, Rgba([128; 4]));
    let texture: DdsFile = DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Fast)
      .encode(&DdsMipChain::build(picture, DdsMipmaps::Disabled)?)?;
    let mut writer: TextureDiskWriter = TextureDiskWriter::default();

    writer.write(&root.join("stone.dds"), &texture)?;

    // A file stands where its directory would be.
    assert!(writer.write(&root.join("file/stone.dds"), &texture).is_err());

    drop(writer);

    assert_eq!(xrf_fs::read(root.join("stone.dds"))?, b"old");

    let mut writer: TextureDiskWriter = TextureDiskWriter::default();

    writer.write(&root.join("stone.dds"), &texture)?;
    writer.publish()?;

    assert_eq!(xrf_fs::read(root.join("stone.dds"))?, texture.write_to_bytes()?);

    Ok(())
  }
}
