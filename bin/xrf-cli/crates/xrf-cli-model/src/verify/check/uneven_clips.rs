/// Clips of one rate that have keys between the frames.
pub(crate) struct UnevenClips {
  /// Keys a second that the clips should have.
  pub(crate) rate: f32,
  pub(crate) names: Vec<String>,
  /// Rates of an editor's scene that all keys fit.
  pub(crate) fitting: Vec<f32>,
}

impl UnevenClips {
  /// Rates an editor's scene may have, the likely ones first.
  const SCENE_RATES: [f32; 9] = [24.0, 25.0, 30.0, 60.0, 50.0, 12.0, 15.0, 48.0, 120.0];

  pub(crate) fn new(rate: f32) -> Self {
    Self {
      rate,
      names: Vec::new(),
      fitting: Vec::from(Self::SCENE_RATES),
    }
  }
}
