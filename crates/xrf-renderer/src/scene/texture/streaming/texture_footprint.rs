use xrf_math::glam::Vec2;

use crate::scene::texture::texture_mip_chain::TextureMipChain;

/// Smallest footprint of a pixel on a texture over everything the views may show of it, in widths and heights of the
/// texture.
///
/// It is measured at two distances around each view, so a view that moves back and forth does not load a mip again and
/// again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextureFootprint {
  /// Within `TextureStreamingView::LOAD_MARGIN`: the mip it selects must be resident.
  pub load: Vec2,
  /// Within `TextureStreamingView::KEEP_MARGIN`: a mip finer than the one it selects is let go.
  pub keep: Vec2,
}

impl TextureFootprint {
  /// Footprint of a texture no view shows.
  pub(crate) const NONE: Self = Self {
    load: Vec2::INFINITY,
    keep: Vec2::INFINITY,
  };

  /// Most samples of anisotropic filtering, which reads a stretched footprint at this part of its longer side.
  const ANISOTROPY: f32 = 16.0;

  /// Returns the smaller footprint on each axis at each distance.
  pub(crate) fn min(self, other: Self) -> Self {
    Self {
      load: self.load.min(other.load),
      keep: self.keep.min(other.keep),
    }
  }

  /// Returns the footprint on a texture repeated `scale` times as often. One that never repeats keeps no footprint.
  pub(crate) fn scaled(self, scale: f32) -> Self {
    let scale: f32 = scale.abs();

    if scale == 0.0 {
      return Self::NONE;
    }

    Self {
      load: self.load * scale,
      keep: self.keep * scale,
    }
  }

  /// Returns the mip of `chain` that a `footprint` selects: the finer of the two that trilinear filtering blends.
  pub(crate) fn find_mip(footprint: Vec2, chain: &TextureMipChain) -> u32 {
    let sides: Vec2 = footprint * Vec2::new(chain.width as f32, chain.height as f32);
    let texels: f32 = sides.min_element().max(sides.max_element() / Self::ANISOTROPY);

    // A footprint without a view is infinite, and the conversion saturates.
    (texels.max(1.0).log2() as u32).min(chain.max_first_mip)
  }
}
