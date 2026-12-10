use xrf_math::glam::Vec3;
use xrf_visual::{LightAnimatorDescription, LightAnimatorKey};

use crate::lighting::lamp::interpolated_color::get_interpolated_color;

fn animator() -> LightAnimatorDescription {
  LightAnimatorDescription {
    fps: 10.0,
    frame_count: 20,
    keys: vec![
      LightAnimatorKey {
        frame: 0,
        color: [0.0, 0.0, 0.0],
      },
      LightAnimatorKey {
        frame: 10,
        color: [200.0, 100.0, 50.0],
      },
      LightAnimatorKey {
        frame: 15,
        color: [100.0, 100.0, 100.0],
      },
    ],
  }
}

#[test]
fn light_animation_holds_a_keys_colour_and_blends_between_keys() {
  assert_eq!(get_interpolated_color(&animator(), 10.0), Vec3::new(200.0, 100.0, 50.0));
  assert_eq!(get_interpolated_color(&animator(), 5.0), Vec3::new(100.0, 50.0, 25.0));
  assert_eq!(get_interpolated_color(&animator(), 12.0), Vec3::new(160.0, 100.0, 70.0));
  assert_eq!(
    get_interpolated_color(&animator(), 19.0),
    Vec3::new(100.0, 100.0, 100.0)
  );
}
