/// Gain of a spatial sound over distance, wet or dry.
///
/// It is full up to the minimum distance, then falls as the inverse of distance, and eases to silence over the outer
/// half of the range.
pub(crate) struct DistanceCurve;

impl DistanceCurve {
  /// Share of the range, measured from the maximum distance in, over which a sound eases to silence. A fifth is too
  /// short: a moving sound would drop from clearly heard to silent within a few metres.
  const TAPER: f32 = 0.5;

  /// Returns the gain at `distance` metres: full up to `min_distance`, zero from `max_distance` on.
  pub(crate) fn get_attenuation(min_distance: f32, max_distance: f32, distance: f32) -> f32 {
    let min_distance: f32 = min_distance.max(0.01);
    let max_distance: f32 = max_distance.max(min_distance);

    if !distance.is_finite() || distance >= max_distance {
      return 0.0;
    }

    let inverse: f32 = (min_distance / distance.max(min_distance)).min(1.0);
    let taper: f32 = (max_distance - min_distance) * Self::TAPER;
    let left: f32 = if taper > 0.0 {
      ((max_distance - distance) / taper).clamp(0.0, 1.0)
    } else {
      1.0
    };

    inverse * left * left * (3.0 - 2.0 * left)
  }
}
