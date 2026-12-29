//! Material of a surface on the GPU, under water and dry.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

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
