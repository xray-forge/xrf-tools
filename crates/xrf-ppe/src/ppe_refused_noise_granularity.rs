/// Where a post-process effect's noise granularity falls to zero or below, which `CPostprocessAnimator::Process` stops
/// the game on with `R_ASSERT3`: see [`crate::PpeFile::find_refused_noise_granularity`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PpeRefusedNoiseGranularity {
  /// The time the effect plays at, in seconds.
  pub time: f32,
  /// The noise granularity there.
  pub granularity: f32,
}
