use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_cover_gpu_probe;
use crate::tests::support::test_depth_pyramid::TestDepthLevel;

/// Texels across the test's map, a quarter of a metre each, and the metres it is seen from and reaches down.
const SIDE: u32 = 128;
const TEXEL: f32 = 0.25;
const REACH: f32 = 100.0;

/// Creates a map of flat ground at 0 m with a thin wall 4 m high at `x` 10 to 10.25 m and a roof 5 m up from 18 m to
/// 22 m.
fn create_level() -> TestDepthLevel {
  let height = |x: u32| match x as f32 * TEXEL {
    10.0 => 4.0,
    x if (18.0..22.0).contains(&x) => 5.0,
    _ => 0.0,
  };

  TestDepthLevel {
    size: (SIDE, SIDE),
    texels: (0..SIDE * SIDE).map(|at| height(at % SIDE) / REACH).collect(),
  }
}

#[test]
fn slanted_rain_never_falls_through_a_cover_upwind_of_it() {
  let half: f32 = SIDE as f32 * TEXEL / 2.0;
  let body: String = format!(
    "let window: vec4<f32> = vec4<f32>({half:?}, {half:?}, {half:?}, {REACH:?});
     answer.x = f32(is_path_open(probe_cover, probe_pyramid, window, vec2<f32>({SIDE}.0, {REACH:?}), first.xyz, \
       normalize(second.xyz), 50.0, COVER_BIAS));"
  );
  let level: TestDepthLevel = create_level();
  let falls: [(&str, Vec3, Vec3, bool); 9] = [
    (
      "onto open ground",
      Vec3::new(5.1, 0.0, 16.1),
      Vec3::new(-0.5, 1.0, 0.0),
      true,
    ),
    ("straight down by the roof", Vec3::new(22.1, 0.0, 16.1), Vec3::Y, true),
    (
      "straight down under the roof",
      Vec3::new(20.1, 1.0, 16.1),
      Vec3::Y,
      false,
    ),
    (
      "through the roof beside its edge",
      Vec3::new(23.1, 0.0, 16.1),
      Vec3::new(-0.7, 1.0, 0.0),
      false,
    ),
    (
      "clear of the roof's edge",
      Vec3::new(26.1, 0.0, 16.1),
      Vec3::new(-0.7, 1.0, 0.0),
      true,
    ),
    (
      "away from the roof",
      Vec3::new(23.1, 0.0, 16.1),
      Vec3::new(0.7, 1.0, 0.0),
      true,
    ),
    (
      "through the thin wall",
      Vec3::new(11.6, 0.0, 16.1),
      Vec3::new(-0.7, 1.0, 0.0),
      false,
    ),
    (
      "over the thin wall",
      Vec3::new(13.6, 0.0, 16.1),
      Vec3::new(-0.7, 1.0, 0.0),
      true,
    ),
    (
      "onto the roof",
      Vec3::new(20.1, 5.0, 16.1),
      Vec3::new(-0.7, 1.0, 0.2),
      true,
    ),
  ];
  let cases: Vec<(Vec4, Vec4)> = falls
    .iter()
    .map(|(_, point, back, _)| (point.extend(0.0), back.extend(0.0)))
    .collect();
  let Some(answers) = run_cover_gpu_probe("common/rain_shadow_map", &level, &body, &cases) else {
    return;
  };

  for ((name, _, _, is_open), answer) in falls.iter().zip(answers) {
    assert_eq!(answer.x > 0.5, *is_open, "rain falling {name}");
  }
}
