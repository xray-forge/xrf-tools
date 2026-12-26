use xrf_math::glam::Vec3;
use xrf_visual::LightAnimatorDescription;

/// Returns a light animator's colour at `frame`, as `CLAItem::InterpolateRGB` does.
///
/// It blends linearly between two keys, holds the last key's colour past the end, and is black without keys.
pub fn get_interpolated_color(animator: &LightAnimatorDescription, frame: f32) -> Vec3 {
  let keys = &animator.keys;
  let next: Option<usize> = keys.iter().position(|key| key.frame as f32 > frame);

  match (next, keys.first(), keys.last()) {
    (_, None, _) | (_, _, None) => Vec3::ZERO,
    // `None` is past the last key; `Some(0)` has no key before it to blend from.
    (None, _, Some(last)) => Vec3::from(last.color),
    (Some(0), Some(first), _) => Vec3::from(first.color),
    (Some(next), _, _) => {
      let (from, to) = (&keys[next - 1], &keys[next]);
      let blend: f32 = (frame - from.frame as f32) / (to.frame as f32 - from.frame as f32);

      Vec3::from(from.color).lerp(Vec3::from(to.color), blend)
    }
  }
}
