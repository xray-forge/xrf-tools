/// Share of the sky that an object sees, on each side and over all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectSkyVisibility {
  /// Visibility of the sky on each side, `+x +y +z -x -y -z` in renderer space.
  pub cube: [f32; 6],
  /// Visibility of the sky over every side at once.
  pub sky: f32,
}

impl StaticObjectSkyVisibility {
  /// Open sky on every side, for a viewer that shows an object without a level.
  pub const OPEN: Self = Self {
    cube: [1.0; 6],
    sky: 1.0,
  };
}
