use xrf_math::Vector3d;

/// Points of a fuzzy point light, `CLight::SFuzzyData`. The build makes a static light of each, sharing the light's
/// energy (`SceneBuilder::BuildPointLight`).
#[derive(Clone, Debug, PartialEq)]
pub struct EditableLightFuzzy {
  /// `EShapeType` of the volume new points are spread through: 0 a sphere, 1 a box.
  pub shape: u8,
  pub sphere_radius: f32,
  pub box_dimensions: Vector3d,
  /// Points in the light's own space.
  pub points: Vec<Vector3d>,
}
