use std::path::PathBuf;

use xrf_image::RgbaImage;

/// Icon that was drawn, and the file it is for.
pub(crate) struct DrawnIcon {
  pub(crate) path: PathBuf,
  pub(crate) image: RgbaImage,
}
