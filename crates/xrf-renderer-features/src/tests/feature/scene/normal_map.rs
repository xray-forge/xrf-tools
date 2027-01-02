use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

// One normal, leaning right and down the texture, as each packing stores it: an ordinary map's Y runs up.
#[test]
fn both_packings_of_a_normal_map_give_the_same_normal() {
  const ORDINARY: Vec4 = Vec4::ZERO;
  const WITH_GLOSS: Vec4 = Vec4::ONE;

  let half: Vec3 = Vec3::new(0.36, 0.48, 0.8) * 0.5;
  let Some(answers) = run_gpu_probe(
    "static/normal_map",
    "answer = unpack_normal(first, second.x > 0.5);",
    &[
      (Vec4::new(0.5 + half.x, 0.5 - half.y, 0.0, 1.0), ORDINARY),
      (Vec4::new(0.3, 0.5 + half.z, 0.5 + half.y, 0.5 + half.x), WITH_GLOSS),
    ],
  ) else {
    return;
  };

  for answer in answers {
    assert!(answer.abs_diff_eq(half, 1e-5), "{answer} not {half}");
  }
}
