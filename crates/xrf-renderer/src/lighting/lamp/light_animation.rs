use xrf_math::glam::Vec3;
use xrf_renderer_contract::get_interpolated_color;
use xrf_visual::LightAnimatorDescription;

use crate::scene::level::level_time::LevelTime;

/// `CLAItem::CalculateRGB`: the colour an animation holds at a time, each channel in `[0, 255]`, looping over its
/// frames.
pub(crate) fn get_animated_color(animator: &LightAnimatorDescription, time: LevelTime) -> Vec3 {
  let length: f64 = f64::from(animator.frame_count) / f64::from(animator.fps);
  let frame: f32 = if length > 0.0 && length.is_finite() {
    (time.get_phase(length) * animator.fps).floor()
  } else {
    0.0
  };

  get_interpolated_color(animator, frame)
}
