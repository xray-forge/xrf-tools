//! Reflections of puddles and other surfaces as `frame/combine` joins them to a surface's light, on the GPU.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// Dark soaked ground, and a bright overcast sky, in linear light.
const GROUND: f32 = 0.01;
const SKY: f32 = 0.6;

/// Joins the sky to the ground at a light level, for cases of the reflection's share and the share a puddle covers.
fn joined(is_summed: bool, cases: &[(f32, f32)]) -> Option<Vec<f32>> {
  let cases: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|(share, puddle)| (Vec4::new(*share, *puddle, GROUND, SKY), Vec4::ZERO))
    .collect();
  let body: String = format!(
    "var state: Lighting;
  state.pre_exposure = vec4<f32>(1.0);
  state.summed_light = vec4<f32>({}, 0.0, 0.0, 0.0);
  let ground: vec3<f32> = vec3<f32>(first.z);

  let water: WaterFilm = water_film(vec4<f32>(first.y, first.y, 0.0, 0.0), vec4<f32>(0.0), 1.0);

  answer = reflection_joined(state, ground, ground, vec3<f32>(first.w), vec3<f32>(first.x), water);",
    if is_summed { "1.0" } else { "0.0" }
  );

  run_gpu_probe("frame/combine", &body, &cases).map(|answers| answers.iter().map(|answer| answer.x).collect())
}

fn assert_close(found: f32, expected: f32, what: &str) {
  assert!(
    (found - expected).abs() <= expected * 1e-3,
    "{what}: {found} against {expected}"
  );
}

#[test]
fn a_puddle_reflects_as_light_at_the_authored_levels() {
  let share: f32 = 0.2;
  let light: f32 = GROUND + (SKY - GROUND) * share;
  let (Some(summed), Some(linear)) = (
    joined(true, &[(share, 0.0), (share, 0.5), (share, 1.0)]),
    joined(false, &[(share, 0.0), (share, 1.0)]),
  ) else {
    return;
  };

  assert_close(summed[2], light, "a puddle at the authored levels");
  assert_close(linear[0], light, "bare ground at the other levels");
  assert_close(linear[1], light, "a puddle at the other levels");
  assert!(
    summed[0] < light * 0.5,
    "bare ground sums display values: {}",
    summed[0]
  );
  assert_close(summed[1], summed[0].midpoint(summed[2]), "half a puddle");
}

#[test]
fn a_surface_without_a_puddle_keeps_the_display_encoded_sum_to_the_bit() {
  // Dry, then soaked to a full film of the wet reach.
  let cases: Vec<(Vec4, Vec4)> = [
    (0.0_f32, 0.0_f32),
    (0.04, 0.0),
    (0.37, 0.0),
    (1.0, 0.0),
    (0.04, 1.0),
    (0.37, 1.0),
  ]
  .iter()
  .flat_map(|(share, soaked)| {
    [(0.01_f32, 0.6_f32), (0.3, 0.02), (0.18, 3.0)]
      .map(|(ground, sky)| (Vec4::new(*share, *soaked, ground, sky), Vec4::ZERO))
  })
  .collect();
  let Some(changes) = run_gpu_probe(
    "frame/combine",
    "var state: Lighting;
  state.pre_exposure = vec4<f32>(0.7, 0.7, 3.0, 3.0);
  state.summed_light = vec4<f32>(1.0, 0.0, 0.0, 0.0);
  let unit: f32 = light_scale(state);
  let shaded: vec3<f32> = vec3<f32>(first.z, first.z * 0.8, first.z * 0.5);
  let diffuse: vec3<f32> = shaded * 0.9;
  let radiance: vec3<f32> = vec3<f32>(first.w);
  let brdf: vec3<f32> = vec3<f32>(first.x);
  let shown: vec3<f32> = srgb_encoded(max(shaded, vec3<f32>(0.0)) / unit) +
    (srgb_encoded(radiance / unit) - srgb_encoded(max(diffuse, vec3<f32>(0.0)) / unit)) * brdf;
  let summed: vec3<f32> = srgb_decoded(shown) * unit;

  let water: WaterFilm = water_film(vec4<f32>(0.0), vec4<f32>(0.0, 0.0, first.y, 0.0), 1.0);

  answer = vec3<f32>(bitcast<vec3<u32>>(reflection_joined(state, shaded, diffuse, radiance, brdf, water)) !=
    bitcast<vec3<u32>>(summed));",
    &cases,
  ) else {
    return;
  };

  assert_eq!(changes, vec![Vec3::ZERO; cases.len()]);
}

#[test]
fn a_surface_without_a_puddle_keeps_the_occlusion_of_the_display_encoded_sum_to_the_bit() {
  let cases: Vec<(Vec4, Vec4)> = [0.0_f32, 0.13, 0.5, 0.97, 1.0]
    .map(|visible| (Vec4::new(visible, 0.0, 0.0, 0.0), Vec4::ZERO))
    .to_vec();
  let Some(answers) = run_gpu_probe(
    "frame/combine",
    "var state: Lighting;
  state.summed_light = vec4<f32>(1.0, 0.0, 0.0, 0.0);

  answer = vec3<f32>(reflected_visibility(state, first.x, 0.0), pow(saturate(first.x), SRGB_DISPLAY_POWER),
    reflected_visibility(state, first.x, 1.0));",
    &cases,
  ) else {
    return;
  };

  for (answer, (case, _)) in answers.iter().zip(&cases) {
    assert_eq!(answer.x.to_bits(), answer.y.to_bits(), "without a puddle at {}", case.x);
    assert_eq!(answer.z, case.x, "a puddle keeps it plain");
  }
}

#[test]
fn a_puddles_reflection_scales_with_its_strength_up_to_a_mirror_at_every_level() {
  // Each case: the share of a puddle, its strength, the cosine of the view to the normal, and whether the BRDF is the
  // shared one.
  let cases: Vec<(Vec4, Vec4)> = [0.0_f32, 1.0]
    .iter()
    .flat_map(|shared| {
      [
        (0.0_f32, 2.5_f32, 0.2_f32),
        (1.0, 0.0, 0.2),
        (1.0, 1.0, 0.2),
        (1.0, 2.5, 0.2),
        (1.0, 2.5, 0.02),
      ]
      .map(|(puddle, strength, facing)| (Vec4::new(puddle, strength, facing, *shared), Vec4::ZERO))
    })
    .collect();
  let Some(answers) = run_gpu_probe(
    "common/reflection_trace",
    "let wet: vec4<f32> = vec4<f32>(first.x, first.x, 0.0, 0.0);
  let albedo: vec4<f32> = vec4<f32>(0.2, 0.2, 0.2, 0.9);
  let material: vec4<f32> = vec4<f32>(1.0, 1.0, 0.375, 0.0);
  let scaled: SurfaceMaterial = surface_material(albedo, material, water_film(wet, vec4<f32>(0.0), first.y), 0.0,
    first.w > 0.5);
  let plain: SurfaceMaterial = surface_material(albedo, material, water_film(wet, vec4<f32>(0.0), 1.0), 0.0,
    first.w > 0.5);

  answer = vec3<f32>(reflected_share(scaled, first.z).x, reflected_share(plain, first.z).x, scaled.specular_weight);",
    &cases,
  ) else {
    return;
  };

  for (answer, (case, _)) in answers.iter().zip(&cases) {
    if case.x == 0.0 {
      assert_eq!(answer.x.to_bits(), answer.y.to_bits(), "off a puddle: {case}");
    } else {
      assert_eq!(answer.z, case.y, "the weight is the strength: {case}");
      assert!(
        (answer.x - (answer.y * case.y).min(1.0)).abs() < 1e-5,
        "{case}: {answer}"
      );
    }
  }

  assert_eq!(answers[4].x, 1.0, "no more than a mirror");
}
