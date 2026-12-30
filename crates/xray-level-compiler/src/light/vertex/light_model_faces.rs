use xray_level::BuildCformRaycastFace;

/// Faces each multi-use model shadows itself with, in model space and model order, as records for
/// `ShadowMaterials::load`.
#[derive(Clone, Debug, PartialEq)]
pub struct LightModelFaces {
  pub faces: Vec<BuildCformRaycastFace>,
  /// Index of each model's first face.
  pub starts: Vec<usize>,
}
