/// Height of the real sun and kind of the directional light, for the physical light levels.
///
/// A weather may light the day from elsewhere than the sun stands at that hour, so the sun's height is given apart from
/// the light's direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderDaylight {
  /// Height of the sun over the horizon in degrees, negative by night, from the place, the season and the hour.
  pub sun_elevation: f32,
  /// Whether the directional light is the moon's.
  pub is_moonlight: bool,
  /// Brightest channel of the light's colour under a clear sky, above 0; a darker light is dimmed by clouds.
  pub clear_level: f32,
}

impl Default for RenderDaylight {
  /// Returns the sun of a clear spring noon at a middle latitude.
  fn default() -> Self {
    Self {
      sun_elevation: 51.468387,
      is_moonlight: false,
      clear_level: 1.0,
    }
  }
}
