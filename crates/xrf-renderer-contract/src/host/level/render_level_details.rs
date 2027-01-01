use xrf_visual::DetailsPackage;

/// Grass of a level as its loader reads it: packed slots, bins and models, with the alpha cutoff of each model.
#[derive(Debug)]
pub struct RenderLevelDetails {
  pub package: DetailsPackage,
  /// Alpha, in `[0, 1]`, below which a texel of each model is not drawn, in model order. A model past them has
  /// every texel drawn.
  ///
  /// The texture is read through [`crate::RenderAssetSource::read_texture`] by the name the model gives.
  pub cutoffs: Vec<f32>,
}
