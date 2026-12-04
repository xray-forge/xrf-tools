use xrf_math::glam::{Mat4, Vec3};

use crate::camera::camera_frame::CameraFrame;

fn assert_near(actual: Option<Vec3>, expected: Vec3) {
  let actual: Vec3 = actual.expect("placed");

  assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} is not {expected}");
}

// A first-person place shows where the first-person lens draws it: through an equal lens where it stands, through a
// narrower one with its `x` and `y` magnified by the focal ratio at its own depth, then carried out of the view.
#[test]
fn places_a_first_person_point_where_its_lens_draws_it() {
  let eye: Vec3 = Vec3::new(0.1, -0.2, -0.5);
  let equal: CameraFrame = CameraFrame {
    first_person_field_of_view: Some(60.0),
    ..CameraFrame::default()
  };
  let narrower: CameraFrame = CameraFrame {
    field_of_view: 90.0,
    ..equal
  };
  let ratio: f32 = 1.0 / 30.0_f32.to_radians().tan();
  let moved: CameraFrame = CameraFrame {
    view: Mat4::from_translation(Vec3::new(0.0, 0.0, -2.0)),
    ..equal
  };

  assert_near(equal.place_first_person(eye), eye);
  assert_near(
    narrower.place_first_person(eye),
    Vec3::new(0.1 * ratio, -0.2 * ratio, -0.5),
  );
  assert_near(moved.place_first_person(eye), Vec3::new(0.1, -0.2, 1.5));
  assert_eq!(
    CameraFrame::default().place_first_person(eye),
    None,
    "no first-person lens"
  );
}
