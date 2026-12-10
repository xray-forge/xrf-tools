/// How the level's sky and lights reach an object standing in it, as the game estimates it for a dynamic object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectHemisphere {
  /// Its hemisphere cube, `+x +y +z -x -y -z` in renderer space.
  pub cube: [f32; 6],
  /// Its scalar sky share, `hemi_value`.
  pub sky: f32,
}

impl StaticObjectHemisphere {
  /// The whole sky from every side: how a viewer lights what no level stands about.
  pub const OPEN: Self = Self {
    cube: [1.0; 6],
    sky: 1.0,
  };
}
