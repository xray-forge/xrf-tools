use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

// Every path that shadows a light, by atlas or traced, uses the fade of the face the point is in: by the direction's
// longest axis for a point light, the only one for a spot.
#[test]
fn a_shadowed_light_fades_by_the_face_a_point_stands_in() {
  const POINT: f32 = -1.0;
  const SPOT: f32 = 0.5;

  let Some(answers) = run_gpu_probe(
    "common/local_lights",
    "var record: LightRecord;
  record.axis.w = first.w;
  record.faces[0].w = 0.1;
  record.faces[1].w = 0.2;
  record.faces[2].w = 0.3;
  record.faces[3].w = 0.4;
  record.faces[4].w = 0.5;
  record.faces[5].w = 0.6;
  answer = vec3<f32>(shadow_fade(record, first.xyz));",
    &[
      (Vec4::new(3.0, 1.0, -2.0, POINT), Vec4::ZERO),
      (Vec4::new(-3.0, 1.0, 2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 3.0, -2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, -3.0, 2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, -2.0, 3.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 2.0, -3.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 2.0, -3.0, SPOT), Vec4::ZERO),
    ],
  ) else {
    return;
  };
  let fades: Vec<f32> = answers.iter().map(|answer: &Vec3| answer.x).collect();

  assert_eq!(fades, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.1]);
}
