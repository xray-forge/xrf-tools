use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

// A refractive drop lands at 0.85 of its period, which leaves the fastest less than a tenth of a second of it: the
// splash, which lasts three tenths, is still showing as the drop falls again.
#[test]
fn a_splash_shows_until_it_ends_though_its_drop_falls_again_before() {
  let never: f32 = 1e9;
  let Some(answers) = run_gpu_probe(
    "frame/rain",
    "answer = vec3<f32>(f32(splashing_back(first.x, first.y, first.z)));",
    &[
      (Vec4::new(0.55, 0.53, 1.0, 0.0), Vec4::ZERO),
      (Vec4::new(0.02, 0.53, 1.0, 0.0), Vec4::ZERO),
      (Vec4::new(0.02, never, 1.0, 0.0), Vec4::ZERO),
      (Vec4::new(0.31, 0.53, 1.0, 0.0), Vec4::ZERO),
      (Vec4::new(0.2, 0.53, 0.5, 0.0), Vec4::ZERO),
      (Vec4::new(0.1, 0.05, 1.0, 0.0), Vec4::ZERO),
    ],
  ) else {
    return;
  };
  let backs: Vec<f32> = answers.iter().map(|answer: &Vec3| answer.x).collect();

  assert_eq!(
    backs,
    [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
    "this fall's once it landed; the last one's just after it, whether or not this one will land; none once that ended, \
     sooner by the rain's clock where it runs slower; and this one's again however early it landed"
  );
}
