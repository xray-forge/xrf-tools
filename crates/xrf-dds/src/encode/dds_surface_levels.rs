use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::mip::dds_mip_chain::DdsMipChain;

/// Levels of one surface in the order the encoder writes them, borrowed from their chains.
///
/// Each layer's levels follow in turn, base first, and every layer has the same level sizes.
pub(crate) struct DdsSurfaceLevels<'a> {
  layers: usize,
  levels: Vec<&'a RgbaImage>,
}

impl<'a> DdsSurfaceLevels<'a> {
  /// Creates a surface of one layer from a chain.
  ///
  /// # Errors
  ///
  /// Returns an error when the chain holds no level.
  pub(crate) fn of_chain(chain: &'a DdsMipChain) -> XrfResult<Self> {
    Self::of_layers(std::slice::from_ref(chain))
  }

  /// Creates a cube from six chains, in the order `+x -x +y -y +z -z`.
  ///
  /// # Errors
  ///
  /// Returns an error unless there are six square faces with the same level sizes.
  pub(crate) fn of_cube(faces: &'a [DdsMipChain]) -> XrfResult<Self> {
    let surface: Self = Self::of_layers(faces)?;
    let (width, height): (u32, u32) = surface.base().dimensions();

    if surface.layers != 6 || width != height {
      return Err(XrfError::invalid(format!(
        "A cube is six square faces, not {} of {width} by {height}",
        surface.layers
      )));
    }

    Ok(surface)
  }

  /// Creates a surface with one layer per chain.
  ///
  /// # Errors
  ///
  /// Returns an error when there is no layer or level, or the layers differ in level sizes.
  fn of_layers(layers: &'a [DdsMipChain]) -> XrfResult<Self> {
    let [first, ..] = layers else {
      return Err(XrfError::invalid("Cannot encode a surface holding no layers"));
    };

    if first.levels().is_empty() {
      return Err(XrfError::invalid("Cannot encode a mip chain holding no levels"));
    }

    let is_alike = |layer: &DdsMipChain| {
      layer
        .levels()
        .iter()
        .map(RgbaImage::dimensions)
        .eq(first.levels().iter().map(RgbaImage::dimensions))
    };

    if !layers.iter().all(is_alike) {
      return Err(XrfError::invalid(
        "Layers of one surface must share the size of every level",
      ));
    }

    Ok(Self {
      layers: layers.len(),
      levels: layers.iter().flat_map(DdsMipChain::levels).collect(),
    })
  }

  /// Returns the first layer's base level, which has the surface's size.
  pub(crate) fn base(&self) -> &'a RgbaImage {
    self.levels[0]
  }

  /// Returns the number of layers.
  pub(crate) fn layers(&self) -> usize {
    self.layers
  }

  /// Returns the number of levels in each layer, base included.
  pub(crate) fn mipmaps(&self) -> usize {
    self.levels.len() / self.layers
  }

  /// Returns every layer's levels in turn, base first.
  pub(crate) fn levels(&self) -> &[&'a RgbaImage] {
    &self.levels
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_image::RgbaImage;

  use super::DdsSurfaceLevels;
  use crate::mip::dds_mip_chain::DdsMipChain;
  use crate::mip::dds_mip_filter::DdsMipFilter;
  use crate::mip::dds_mipmaps::DdsMipmaps;

  fn chain(width: u32, height: u32) -> XrfResult<DdsMipChain> {
    DdsMipChain::build(RgbaImage::new(width, height), DdsMipmaps::Filtered(DdsMipFilter::Box))
  }

  #[test]
  fn lays_a_chain_out_as_one_layer_base_first() -> XrfResult {
    let chain: DdsMipChain = chain(4, 4)?;
    let surface: DdsSurfaceLevels<'_> = DdsSurfaceLevels::of_chain(&chain)?;

    assert_eq!((surface.layers(), surface.mipmaps()), (1, 3));
    assert_eq!(surface.base().dimensions(), (4, 4));
    assert_eq!(
      surface
        .levels()
        .iter()
        .map(|level| level.dimensions())
        .collect::<Vec<(u32, u32)>>(),
      vec![(4, 4), (2, 2), (1, 1)]
    );

    Ok(())
  }

  #[test]
  fn lays_six_faces_out_as_one_cube_and_refuses_anything_else() -> XrfResult {
    let faces: Vec<DdsMipChain> = (0..6).map(|_| chain(4, 4)).collect::<XrfResult<_>>()?;
    let cube: DdsSurfaceLevels<'_> = DdsSurfaceLevels::of_cube(&faces)?;

    assert_eq!((cube.layers(), cube.mipmaps(), cube.levels().len()), (6, 3, 18));
    assert!(DdsSurfaceLevels::of_cube(&faces[..5]).is_err());
    assert!(DdsSurfaceLevels::of_cube(&[]).is_err());

    let oblong: Vec<DdsMipChain> = (0..6).map(|_| chain(8, 4)).collect::<XrfResult<_>>()?;
    let uneven: Vec<DdsMipChain> = [4, 4, 4, 4, 4, 8]
      .into_iter()
      .map(|side| chain(side, side))
      .collect::<XrfResult<_>>()?;

    assert!(DdsSurfaceLevels::of_cube(&oblong).is_err());
    assert!(DdsSurfaceLevels::of_cube(&uneven).is_err());

    Ok(())
  }
}
