/// Amount one light gives one point: `factor` times the ray's transmittance, times `scale`, over `divisor`.
///
/// It is evaluated left to right, as in `LightPoint`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightTerm {
  pub(crate) factor: f32,
  pub(crate) scale: f32,
  pub(crate) divisor: f32,
  /// Number of the term's ray, or [`Self::NO_RAY`].
  pub(crate) ray: u32,
}

impl LightTerm {
  /// Ray number of a term with no ray.
  pub(crate) const NO_RAY: u32 = u32::MAX;

  /// Term that gives nothing.
  pub(crate) const NOTHING: Self = Self {
    factor: 0.0,
    scale: 1.0,
    divisor: 1.0,
    ray: Self::NO_RAY,
  };

  /// Returns the amount, with the ray's transmittance read from `transmittances`.
  pub(crate) fn get_amount(&self, transmittances: &[f32]) -> f32 {
    match self.ray {
      Self::NO_RAY => 0.0,
      ray => self.factor * transmittances[ray as usize] * self.scale / self.divisor,
    }
  }
}
