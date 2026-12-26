use xrf_material::XraySurfaceDescriptor;
use xrf_visual::DetailsPackage;

/// Grass of a level as its loader reads it: packed slots, bins and models, with the surface of each model.
#[derive(Debug)]
pub struct RenderLevelDetails {
  pub package: DetailsPackage,
  /// Surface of each model, in model order.
  ///
  /// Its base texture is read through [`crate::RenderAssetSource::read_texture`] by the name the model gives.
  pub surfaces: Vec<XraySurfaceDescriptor>,
}
