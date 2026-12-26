/// Rain, wind and openness at the camera in one frame, for the rain loop.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RainFrame {
  /// Weather's `rain_density`; zero while the rain is switched off or nothing plays.
  pub density: f32,
  /// Wind strength as a share of its maximum.
  pub wind_strength: f32,
  /// Brightest face of the camera's hemi cube except the one facing down; `None` when the level has no estimate, which
  /// counts as open sky.
  pub hemi: Option<f32>,
}
