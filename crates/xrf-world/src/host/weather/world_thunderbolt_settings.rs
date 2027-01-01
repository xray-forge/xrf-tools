/// Settings of thunderbolt strikes, as `CEffect_Thunderbolt` loads them; angles are in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldThunderboltSettings {
  /// Lowest and highest angle above the horizon.
  pub altitude: [f32; 2],
  /// Largest angle to either side of the heading opposite the sun.
  pub delta_longitude: f32,
  /// Shortest distance of a strike, as a share of the far plane.
  pub min_distance: f32,
  /// Largest tilt of a bolt from the vertical.
  pub tilt: f32,
  /// Chance that a second strike follows at once.
  pub second_probability: f32,
  /// Shares of the strike's colour that light the sky, the sun and the fog.
  pub sky_color: f32,
  pub sun_color: f32,
  pub fog_color: f32,
}
