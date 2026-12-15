use xrf_math::EPS;
use xrf_math::glam::Vec4;

/// Whether a straight line across the ground crosses a box on it, as xrAI tests each AI map cell a straight walk
/// steps into, in both the cover pass and the game spawn build.
pub struct Box2Pick;

impl Box2Pick {
  /// `Fbox2::pick_exact` (`xrCore/_fbox2.h`): whether the line through `start` along `direction`, both ways, meets
  /// the box from `min` to `max` on one of its four sides, within `EPS`, in single precision as the engine computes it.
  pub fn is_crossing(min: (f32, f32), max: (f32, f32), start: (f32, f32), direction: (f32, f32)) -> bool {
    // Where the line meets the box's two sides across the ground's x, then its two across z, each with the span of the
    // side it may meet. Along a side the division gives an infinity or a NaN, which no span holds.
    let (low_x, low_y): (f32, f32) = (min.0 - start.0, min.1 - start.1);
    let (high_x, high_y): (f32, f32) = (max.0 - start.0, max.1 - start.1);
    let sides: Vec4 = Vec4::new(low_x, high_x, low_y, high_y);
    let across: Vec4 = Vec4::new(direction.0, direction.0, direction.1, direction.1);
    let along: Vec4 = Vec4::new(direction.1, direction.1, direction.0, direction.0);
    let met: Vec4 = sides / across * along;
    let from: Vec4 = Vec4::new(low_y, low_y, low_x, low_x) - EPS;
    let to: Vec4 = Vec4::new(high_y, high_y, high_x, high_x) + EPS;

    (met.cmpge(from) & met.cmple(to)).any()
  }
}
