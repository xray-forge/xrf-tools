//! Material of a surface on the GPU, under water and dry.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// Returns the head-on reflectance (red) and specular weight at the authored levels of a surface `wetted` by rain and
/// covered by a `puddle`, tagged and glossy as a metal where `is_metal`, or `None` without a GPU.
fn reflect_wetted(cases: &[(f32, f32, bool)]) -> Option<Vec<Vec3>> {
  let cases: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|(wetted, puddle, is_metal)| {
      let (gloss, slice): (f32, f32) = if *is_metal { (1.0, 0.875) } else { (0.3, 0.375) };

      (Vec4::new(*wetted, *puddle, gloss, slice), Vec4::ZERO)
    })
    .collect();

  run_gpu_probe(
    "common/reflection_trace",
    "let water: WaterFilm = water_film(vec4<f32>(first.y, first.y, 0.0, 0.0), vec4<f32>(0.0, 0.0, 0.0, first.x), 1.0);
  let surface: SurfaceMaterial = surface_material(vec4<f32>(0.5, 0.5, 0.5, first.z),
    vec4<f32>(1.0, 1.0, first.w, 0.0), water, 0.0, false);

  answer = vec3<f32>(surface.head_on.r, surface.specular_weight, 0.0);",
    &cases,
  )
}

#[test]
fn a_wetted_surface_reflects_less_than_dry_at_the_authored_levels() {
  let Some(answers) = reflect_wetted(&[(0.0, 0.0, false), (0.5, 0.0, false), (1.0, 0.0, false)]) else {
    return;
  };

  assert!((answers[0].x - 0.04).abs() < 1e-5, "a dry dielectric's: {}", answers[0]);
  assert_eq!(answers[0].y, 1.0, "a dry surface loses none");
  assert!((answers[2].x - 0.02).abs() < 1e-5, "water's: {}", answers[2]);

  for pair in answers.windows(2) {
    assert!(
      pair[1].x < pair[0].x && pair[1].y < pair[0].y,
      "{} then {}",
      pair[0],
      pair[1]
    );
  }
}

#[test]
fn a_wetted_puddle_or_metal_keeps_its_whole_reflection() {
  let Some(answers) = reflect_wetted(&[(1.0, 1.0, false), (0.0, 0.0, true), (1.0, 0.0, true)]) else {
    return;
  };

  assert!((answers[0].x - 0.02).abs() < 1e-5, "a puddle's water: {}", answers[0]);
  assert_eq!(answers[0].y, 1.0, "a puddle loses none");
  assert_eq!(answers[2], answers[1], "a wetted metal reflects as a dry one");
}

// Skipping the reads of a dry surface's variance rests on this: under the shared BRDF only water's lobe is widened.
#[test]
fn variance_widens_no_dry_surface_under_the_shared_brdf() {
  // Each case: gloss, material slice, film of water, and whether the BRDF is the shared one.
  let cases: Vec<(Vec4, Vec4)> = [0.3_f32, 0.6, 0.9]
    .iter()
    .flat_map(|gloss| [0.1_f32, 0.375, 0.875].map(|slice| (*gloss, slice)))
    .flat_map(|(gloss, slice)| {
      [(0.0_f32, 1.0_f32), (0.5, 1.0), (0.0, 0.0)].map(|(film, shared)| Vec4::new(gloss, slice, film, shared))
    })
    .map(|case| (case, Vec4::ZERO))
    .collect();
  let body: &str = "let albedo: vec4<f32> = vec4<f32>(0.4, 0.3, 0.2, first.x);
  let material: vec4<f32> = vec4<f32>(1.0, 1.0, first.y, 0.0);
  let water: WaterFilm = water_film(vec4<f32>(first.z, 0.0, 0.0, 0.0), vec4<f32>(0.0), 1.0);
  let even: SurfaceMaterial = surface_material(albedo, material, water, 0.0, first.w > 0.5);
  let uneven: SurfaceMaterial = surface_material(albedo, material, water, 0.2, first.w > 0.5);

  answer = vec3<f32>(
    abs(uneven.roughness - even.roughness),
    length(uneven.head_on - even.head_on),
    abs(uneven.specular_weight - even.specular_weight));";
  let Some(answers) = run_gpu_probe("common/reflection_trace", body, &cases) else {
    return;
  };

  for (change, (case, _)) in answers.iter().zip(&cases) {
    if case.z == 0.0 && case.w == 1.0 {
      assert_eq!(*change, Vec3::ZERO, "a dry surface: {case}");
    } else {
      assert!(change.x > 0.0, "its lobe widens: {case}");
    }
  }
}
