use xrf_math::glam::Vec3;

/// Sway of the trees in a weather keyframe (`CEnvDescriptor::m_fTree*`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderTreeWind {
  /// `trees_amplitude`: lean of a tree, as a share of its height.
  pub amplitude: f32,
  /// `trees_speed`: speed of the wave through the level.
  pub speed: f32,
  /// `trees_rotation`: time the wind takes for a full turn, in seconds.
  pub rotation: f32,
  /// `trees_wave`: direction of the wave through the level, in engine axes.
  pub wave: Vec3,
}

impl Default for RenderTreeWind {
  /// Returns the sway the engine uses when a weather sets none (`CEnvDescriptor::load`).
  fn default() -> Self {
    Self {
      amplitude: 0.005,
      speed: 1.0,
      rotation: 10.0,
      wave: Vec3::new(0.1, 0.01, 0.11),
    }
  }
}
