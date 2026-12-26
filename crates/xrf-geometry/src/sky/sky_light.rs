use xrf_math::Vector3d;

/// One directional light of a level's generated sky or sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyLight {
  /// Direction the light travels, a unit vector.
  pub direction: Vector3d,
  /// Share of the sky's or the sun's energy, the value of each colour channel.
  pub energy: f32,
}
