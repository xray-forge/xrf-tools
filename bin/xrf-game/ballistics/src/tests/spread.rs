use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::system::ballistics::Ballistics;

fn stream() -> RandomStream {
  RandomStream::new(7, RandomAddress::default())
}

// A third of the dispersion is the draw's deviation, so most of a thousand draws fall within it and none past the
// whole.
#[test]
fn dispersion_draws_about_normally_within_its_bound() {
  let mut random: RandomStream = stream();
  let axis: Vec3 = Vec3::new(0.3, 0.2, -0.9).normalize();
  let angles: Vec<f32> = (0..1000)
    .map(|_| Ballistics::disperse(axis, (0.06, &mut random)).angle_between(axis))
    .collect();
  let within_third: usize = angles.iter().filter(|angle| **angle <= 0.02).count();

  assert!(angles.iter().all(|angle| *angle <= 0.06 + 1e-4));
  assert!((550..850).contains(&within_third), "{within_third}");
  assert_eq!(Ballistics::disperse(axis, (0.0, &mut random)), axis);
}

#[test]
fn scatter_stays_within_its_cone() {
  let mut random: RandomStream = stream();

  assert!((0..1000).all(|_| Ballistics::scatter(Vec3::Z, (0.035, &mut random)).angle_between(Vec3::Z) <= 0.035 + 1e-4));
}
