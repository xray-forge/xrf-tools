use xrf_math::glam::Vec3;

use crate::fall::jump_arc::JumpArc;

#[test]
fn comes_down_on_its_goal_from_over_it_from_under_it_and_on_the_spot() {
  let from: Vec3 = Vec3::new(3.0, 2.0, -1.0);

  for to in [Vec3::new(5.0, 0.5, 1.0), Vec3::new(1.0, 3.5, -1.0), from] {
    let arc: JumpArc = JumpArc::over(from, to, 0.3);
    let highest: f32 = (0..=1000)
      .map(|part| arc.find_feet(arc.seconds * part as f32 / 1000.0).y)
      .fold(f32::MIN, f32::max);

    assert!(arc.find_feet(arc.seconds).abs_diff_eq(to, 1e-3), "{arc:?} for {to}");
    assert!((highest - from.y.max(to.y) - 0.3).abs() < 1e-3, "rose to {highest}");
  }
}
