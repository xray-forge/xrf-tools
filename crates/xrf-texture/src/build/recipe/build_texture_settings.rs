use xrf_dds::{DdsEncoding, ImageFormat, Quality};

use crate::build::recipe::build_texture_layout::BuildTextureLayout;
use crate::build::recipe::build_texture_mipmaps::BuildTextureMipmaps;

/// Settings of one built texture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildTextureSettings {
  pub layout: BuildTextureLayout,
  pub format: ImageFormat,
  /// Whether BC1 cuts out the texels below half alpha; without it every block is opaque. Other formats ignore it.
  pub is_cut_out: bool,
  pub mipmaps: BuildTextureMipmaps,
}

impl BuildTextureSettings {
  /// Returns the encoding at `quality`, with BC1's cut-out where the settings ask for it.
  pub fn get_encoding(&self, quality: Quality) -> DdsEncoding {
    let encoding: DdsEncoding = DdsEncoding::new(self.format, quality);

    if self.is_cut_out {
      encoding.with_cut_out()
    } else {
      encoding
    }
  }
}
