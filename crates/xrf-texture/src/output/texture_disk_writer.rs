use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;
use xrf_fs::StagedBatch;

use crate::output::TextureFileWriter;

/// Writer that stages each file beside its path, creating parent directories, and puts them in place together.
#[derive(Debug)]
pub struct TextureDiskWriter {
  staged: StagedBatch,
}

impl TextureDiskWriter {
  /// Runs `build` with a writer and then puts every file written to it at its path.
  ///
  /// # Errors
  ///
  /// Returns the error of `build`, which leaves every path as it was, or an IO error naming the first path that cannot
  /// be replaced. The files before that one are in place, and the rest are as they were.
  pub fn write_together<T>(build: impl FnOnce(&mut Self) -> XrfResult<T>) -> XrfResult<T> {
    let mut writer: Self = Self {
      staged: StagedBatch::default(),
    };
    let built: T = build(&mut writer)?;

    writer.staged.publish()?;

    Ok(built)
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
    let refused: XrfResult = TextureDiskWriter::write_together(|writer| {
      writer.write(&root.join("stone.dds"), &texture)?;
      // A file stands where its directory would be.
      writer.write(&root.join("file/stone.dds"), &texture)
    });

    assert!(refused.is_err());
    assert_eq!(xrf_fs::read(root.join("stone.dds"))?, b"old");

    TextureDiskWriter::write_together(|writer| writer.write(&root.join("stone.dds"), &texture))?;

    assert_eq!(xrf_fs::read(root.join("stone.dds"))?, texture.write_to_bytes()?);

    Ok(())
  }
}
