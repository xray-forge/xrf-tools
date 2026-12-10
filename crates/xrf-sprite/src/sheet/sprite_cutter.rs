use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use image::{GenericImageView, RgbaImage};
use xrf_dds::{DdsMipmaps, ImageFormat};
use xrf_error::XrfResult;
use xrf_fs::{HostDestination, HostRelativePath, StagedFile};
use xrf_texture::ImageFileWriter;

use crate::sheet::SpriteRect;

/// Cuts sprites out of a sheet into files of their own.
pub(crate) struct SpriteCutter<'a> {
  pub(crate) sheet: &'a RgbaImage,
  pub(crate) destination: &'a HostDestination,
  pub(crate) format: ImageFormat,
}

impl SpriteCutter<'_> {
  /// Whether the sheet holds the whole of `rect`.
  pub(crate) fn holds(&self, rect: SpriteRect) -> bool {
    rect.is_within(self.sheet.width(), self.sheet.height())
  }

  /// Writes what `rect` holds, which the sheet must, as the DDS file `relative` names below the destination.
  ///
  /// A sprite already there is replaced by a staged write, so a failure keeps it. A new one has nothing to keep, and
  /// goes straight into place: waiting on the disk for each of a sheet's thousands was nearly all of a run's time.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination refuses the path, or when the file cannot be encoded or written.
  pub(crate) fn cut(&self, rect: SpriteRect, relative: &HostRelativePath) -> XrfResult {
    // Unpacked sprites are packing input read at their base level, so a mip chain would only cost space.
    let bytes: Vec<u8> = ImageFileWriter::encode_dds(
      &self.sheet.view(rect.x, rect.y, rect.w, rect.h).to_image(),
      self.format,
      DdsMipmaps::Disabled,
    )?
    .write_to_bytes()?;
    let path: PathBuf = self.destination.prepare_file(relative)?;

    match File::create_new(&path) {
      Ok(mut file) => {
        if let Err(error) = file.write_all(&bytes) {
          drop(file);
          // Best effort: half a sprite left behind would be packed as if it were whole.
          let _ = fs::remove_file(&path);

          return Err(error.into());
        }
      }
      Err(error) if error.kind() == ErrorKind::AlreadyExists => StagedFile::write(&path, &bytes)?,
      Err(error) => return Err(error.into()),
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use image::{Rgba, RgbaImage};
  use xrf_dds::{DdsFile, ImageFormat};
  use xrf_fs::{HostDestination, HostRelativePath, StagingFaults};
  use xrf_testing::{GeneratedResources, RefusedPublication};

  use super::SpriteCutter;
  use crate::sheet::SpriteRect;

  const RECT: SpriteRect = SpriteRect { x: 4, y: 0, w: 4, h: 4 };

  #[test]
  fn replaces_a_sprite_whole_or_not_at_all() {
    let root: PathBuf = GeneratedResources::create_dir("sprite-cutter").expect("test root");
    let path: PathBuf = root.join("icon.dds");
    let relative: HostRelativePath = HostRelativePath::new("icon.dds", "Sprite").expect("a file name");
    let sheet: RgbaImage = RgbaImage::from_fn(8, 4, |x, _| Rgba([if x < 4 { 0 } else { 255 }, 0, 0, 255]));
    let cutter: SpriteCutter<'_> = SpriteCutter {
      sheet: &sheet,
      destination: &HostDestination::new(&root, Default::default()),
      format: ImageFormat::BC3RgbaUnorm,
    };

    fs::write(&path, b"previous").expect("an earlier sprite");
    StagingFaults::fail_next_write();

    assert!(cutter.cut(RECT, &relative).is_err());
    RefusedPublication::assert_left_previous(&path, b"previous");

    cutter.cut(RECT, &relative).expect("the sprite is replaced");

    let sprite: RgbaImage = DdsFile::read_from_path(&path)
      .and_then(|dds| dds.decode_rgba(0))
      .expect("the sprite");

    assert_eq!(sprite, RgbaImage::from_pixel(4, 4, Rgba([255, 0, 0, 255])));
  }
}
