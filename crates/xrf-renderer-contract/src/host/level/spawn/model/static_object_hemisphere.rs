/// Share of the level's sky and lights that reaches an object, as the game estimates it for a dynamic object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectHemisphere {
  /// Hemisphere cube, `+x +y +z -x -y -z` in renderer space.
  pub cube: [f32; 6],
  /// Scalar share of the sky, `hemi_value`.
  pub sky: f32,
}

impl StaticObjectHemisphere {
  /// Open sky on every side, for a viewer that shows an object without a level.
  pub const OPEN: Self = Self {
    cube: [1.0; 6],
    sky: 1.0,
  };
}
