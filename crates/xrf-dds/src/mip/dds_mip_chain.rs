use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::mip::dds_mip_resampler::DdsMipResampler;
use crate::mip::dds_mipmaps::DdsMipmaps;

/// Base image and the reduced levels below it, ready to be encoded.
///
/// Every level is reduced from the base, so a kernel is applied once and rounding to bytes does not accumulate.
/// Channels are resampled independently and alpha is never premultiplied, because X-Ray packs a bump pair's normal,
/// gloss, error and height into the four channels of two textures.
pub struct DdsMipChain {
  levels: Vec<RgbaImage>,
}

impl DdsMipChain {
  /// Creates the chain `mipmaps` asks for, with `base` moved in as its first level.
  ///
  /// # Errors
  ///
  /// Returns an error when the base has no pixels.
  pub fn build(base: RgbaImage, mipmaps: DdsMipmaps) -> XrfResult<Self> {
    let (width, height): (u32, u32) = base.dimensions();

    if width == 0 || height == 0 {
      return Err(XrfError::invalid(
        "Cannot build a mip chain from an image with no pixels",
      ));
    }

    let count: u32 = match mipmaps {
      DdsMipmaps::Filtered(_) => Self::level_count(width, height),
      DdsMipmaps::Disabled => 1,
    };
    let mut levels: Vec<RgbaImage> = Vec::with_capacity(count as usize);

    levels.push(base);

    if let DdsMipmaps::Filtered(filter) = mipmaps {
      for level in 1..count {
        let size: (u32, u32) = Self::level_size(width, height, level);
        let reduced: RgbaImage = DdsMipResampler::new((width, height), size, filter).resample(&levels[0]);

        levels.push(reduced);
      }
    }

    Ok(Self { levels })
  }

  /// Creates a chain from levels the caller reduced itself, base first.
  ///
  /// The chain may stop early, but each level must have the size [`Self::build`] would give it.
  ///
  /// # Errors
  ///
  /// Returns an error when there is no base, the base has no pixels, there are more levels than its size allows, or a
  /// level has another size.
  pub fn from_levels(levels: Vec<RgbaImage>) -> XrfResult<Self> {
    let Some(base) = levels.first() else {
      return Err(XrfError::invalid("Cannot build a mip chain holding no levels"));
    };
    let (width, height): (u32, u32) = base.dimensions();

    if width == 0 || height == 0 {
      return Err(XrfError::invalid(
        "Cannot build a mip chain from an image with no pixels",
      ));
    }

    if levels.len() > Self::level_count(width, height) as usize {
      return Err(XrfError::invalid(format!(
        "A {width}x{height} base carries at most {} levels, not {}",
        Self::level_count(width, height),
        levels.len()
      )));
    }

    for (level, image) in (0u32..).zip(&levels) {
      let expected: (u32, u32) = Self::level_size(width, height, level);

      if image.dimensions() != expected {
        return Err(XrfError::invalid(format!(
          "Mip level {level} of a {width}x{height} base is {}x{}, not {}x{}",
          image.width(),
          image.height(),
          expected.0,
          expected.1
        )));
      }
    }

    Ok(Self { levels })
  }

  /// Returns the levels, base first.
  pub fn levels(&self) -> &[RgbaImage] {
    &self.levels
  }

  /// Returns the levels, base first, to change in place.
  pub fn into_levels(self) -> Vec<RgbaImage> {
    self.levels
  }

  /// Returns the base level and frees the rest, or `None` for a chain without levels, which no constructor makes.
  pub fn into_base(self) -> Option<RgbaImage> {
    self.levels.into_iter().next()
  }

  /// Returns the size of one mip level of a base this size, halved on each axis and never below one pixel.
  ///
  /// It accepts any `level`; past a side's last bit that side is one texel.
  pub(crate) fn level_size(width: u32, height: u32, level: u32) -> (u32, u32) {
    let halve = |side: u32| side.checked_shr(level).unwrap_or(0).max(1);

    (halve(width), halve(height))
  }

  /// Returns the levels of a full chain for this size, base included; at least one side must hold a texel.
  pub(crate) fn level_count(width: u32, height: u32) -> u32 {
    width.max(height).ilog2() + 1
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};

  use super::DdsMipChain;
  use crate::mip::dds_mip_filter::DdsMipFilter;
  use crate::mip::dds_mipmaps::DdsMipmaps;

  fn steps(values: &[u8]) -> RgbaImage {
    RgbaImage::from_fn(values.len() as u32, 1, |x, _| {
      let value: u8 = values[x as usize];

      Rgba([value, value, value, u8::MAX])
    })
  }

  fn reds(chain: &DdsMipChain, level: usize) -> Vec<u8> {
    chain.levels()[level].pixels().map(|pixel| pixel.0[0]).collect()
  }

  #[test]
  fn sizes_a_level_past_every_halving_as_one_texel() {
    // A header may claim more levels than a `u32` has bits, which must not overflow a shift.
    assert_eq!(DdsMipChain::level_size(4096, 2048, 12), (1, 1));
    assert_eq!(DdsMipChain::level_size(u32::MAX, 1, 32), (1, 1));
    assert_eq!(DdsMipChain::level_size(u32::MAX, u32::MAX, 40), (1, 1));
  }

  #[test]
  fn builds_a_level_for_every_halving() -> XrfResult {
    let chain: DdsMipChain = DdsMipChain::build(steps(&[0, 10, 20, 30]), DdsMipmaps::Filtered(DdsMipFilter::Box))?;

    assert_eq!(
      chain
        .levels()
        .iter()
        .map(|level| level.dimensions())
        .collect::<Vec<(u32, u32)>>(),
      vec![(4, 1), (2, 1), (1, 1)],
      "Expect the shorter axis to stop at one pixel while the longer one keeps halving"
    );

    // An oblong keeps reducing until its longer side reaches one.
    assert_eq!(
      DdsMipChain::build(RgbaImage::new(4, 4), DdsMipmaps::Filtered(DdsMipFilter::Box))?
        .levels()
        .len(),
      3
    );
    assert_eq!(
      DdsMipChain::build(RgbaImage::new(8, 2), DdsMipmaps::Filtered(DdsMipFilter::Box))?
        .levels()
        .len(),
      4
    );
    assert_eq!(
      DdsMipChain::build(RgbaImage::new(1, 1), DdsMipmaps::Filtered(DdsMipFilter::Box))?
        .levels()
        .len(),
      1
    );

    Ok(())
  }

  #[test]
  fn every_level_is_reduced_from_the_base() -> XrfResult {
    // Reducing the base straight to one pixel puts the centre at source pixel 2; reducing twice in a row would give 3.
    let chain: DdsMipChain = DdsMipChain::build(steps(&[0, 10, 20, 30]), DdsMipmaps::Filtered(DdsMipFilter::Point))?;

    assert_eq!(reds(&chain, 2), vec![20]);

    Ok(())
  }

  #[test]
  fn a_flat_chain_carries_the_base_alone() -> XrfResult {
    let chain: DdsMipChain = DdsMipChain::build(steps(&[0, 10, 20, 30]), DdsMipmaps::Disabled)?;

    assert_eq!(chain.levels().len(), 1);

    Ok(())
  }

  #[test]
  fn takes_a_callers_own_levels_when_each_halves_the_one_above() -> XrfResult {
    // The chain stops early, as the SDK's own reduction does once the shorter side reaches one.
    let chain: DdsMipChain = DdsMipChain::from_levels(vec![RgbaImage::new(8, 2), RgbaImage::new(4, 1)])?;

    assert_eq!(chain.levels().len(), 2);
    assert!(DdsMipChain::from_levels(vec![RgbaImage::new(8, 2), RgbaImage::new(3, 1)]).is_err());
    assert!(DdsMipChain::from_levels(vec![RgbaImage::new(1, 1), RgbaImage::new(1, 1)]).is_err());
    assert!(DdsMipChain::from_levels(Vec::new()).is_err());

    Ok(())
  }

  #[test]
  fn refuses_an_image_with_no_pixels() {
    assert!(DdsMipChain::build(RgbaImage::new(0, 4), DdsMipmaps::Filtered(DdsMipFilter::Box)).is_err());
    assert!(DdsMipChain::build(RgbaImage::new(4, 0), DdsMipmaps::Filtered(DdsMipFilter::Box)).is_err());
  }
}
