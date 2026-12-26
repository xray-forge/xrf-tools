/// Noise granularity of zero or below, found by [`crate::PpeFile::find_refused_noise_granularity`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PpeRefusedNoiseGranularity {
  /// Effect time, in seconds.
  pub time: f32,
  /// Noise granularity at that time.
  pub granularity: f32,
}
