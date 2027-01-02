//! Sunlight on and through plants on the GPU: what a leaf gives off against what reaches it, and a clump's highlight
//! under a low sun.

use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::RenderFoliageSettings;
use xrf_setting_schema::SettingSchema;

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// Sine of the sun's height over a leaf whose normal stands up, from the horizon to near its zenith.
const SUN_HEIGHTS: [f32; 6] = [0.0, 0.1, 0.3, 0.5, 0.8, 0.98];

// A sun of irradiance `π` lights a leaf square to it by one. The light through the leaf is summed over every direction,
// each `4π / N` of solid angle, and Lambert's lit side gives its cosine.
#[test]
fn a_leaf_gives_off_little_more_than_the_sun_it_takes() {
  let mut settings: RenderFoliageSettings = RenderFoliageSettings {
    sss_intensity: f32::MAX,
    ..Default::default()
  };

  settings.hold_to_bounds();

  let highest: f32 = settings.sss_intensity;
  let cases: Vec<(Vec4, Vec4)> = [highest, highest * 4.0]
    .iter()
    .flat_map(|strength| SUN_HEIGHTS.map(|height| (Vec4::new(height, *strength, 0.0, 0.0), Vec4::ZERO)))
    .collect();
  let body: &str = "let normal: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);
  let to_light: vec3<f32> = vec3<f32>(sqrt(1.0 - first.x * first.x), 0.0, first.x);
  let turn: f32 = 6.2831853;
  let steps: vec2<u32> = vec2<u32>(512u, 128u);
  let cell: f32 = 2.0 * turn / f32(steps.x * steps.y);
  var state: Lighting;
  var passed: f32 = 0.0;
  var brightest: f32 = 0.0;

  state.sun = vec4<f32>(1.0);
  state.flora = vec4<f32>(1.0, first.y, 1.0, 0.0);

  for (var i: u32 = 0u; i < steps.x; i++) {
    let cosine: f32 = 2.0 * (f32(i) + 0.5) / f32(steps.x) - 1.0;
    let sine: f32 = sqrt(1.0 - cosine * cosine);

    for (var j: u32 = 0u; j < steps.y; j++) {
      let azimuth: f32 = turn * (f32(j) + 0.5) / f32(steps.y);
      let to_eye: vec3<f32> = vec3<f32>(sine * cos(azimuth), sine * sin(azimuth), cosine);
      let through: f32 = flora_through(state, to_eye, to_light, normal).x;

      passed += through * abs(cosine) * cell * 2.0 / turn;
      brightest = max(brightest, through);
    }
  }

  answer = vec3<f32>(first.x + passed, brightest, THROUGH_PEAK);";
  let Some(answers) = run_gpu_probe("common/lighting", body, &cases) else {
    return;
  };

  for (answer, (case, _)) in answers.iter().zip(&cases) {
    let most: f32 = if case.y > highest { 1.4 } else { 1.2 };

    assert_eq!(answer.z, highest, "the peak is the highest strength");
    assert!(
      answer.x <= most,
      "strength {} height {}: gives {}",
      case.y,
      case.x,
      answer.x
    );
    assert!(
      answer.y <= highest * (1.0 - case.x) + 1e-4,
      "strength {} height {}: peak {}",
      case.y,
      case.x,
      answer.y
    );
  }
}

// A clump's upright normal is seen edge on against a low sun, where the material table's lobe reflects a tenth of the
// sun.
#[test]
fn a_clump_under_a_low_sun_keeps_its_own_colour() {
  let cases: Vec<(Vec4, Vec4)> = [(0.2_f32, 0.3_f32), (0.1, 0.4), (0.3, 0.2)]
    .iter()
    .map(|(facing, height)| (Vec4::new(*facing, *height, 2.0 / 255.0, 0.375), Vec4::ZERO))
    .collect();
  // The view and the sun face each other over the clump; the same surface is taken as a plant and as none.
  let body: &str = "let normal: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);
  let to_eye: vec3<f32> = vec3<f32>(-sqrt(1.0 - first.x * first.x), 0.0, first.x);
  let to_sun: vec3<f32> = vec3<f32>(sqrt(1.0 - first.y * first.y), 0.0, first.y);
  let albedo: vec4<f32> = vec4<f32>(0.01, 0.01, 0.01, first.z);
  let dry: WaterFilm = water_film(vec4<f32>(0.0), vec4<f32>(0.0), 1.0);
  let plant: SurfaceMaterial = surface_material(albedo,
    vec4<f32>(1.0, 1.0, first.w, f32(GBUFFER_FLAG_PLANT) / 255.0), dry, 0.0, true);
  let solid: SurfaceMaterial = surface_material(albedo, vec4<f32>(1.0, 1.0, first.w, 0.0), dry, 0.0, true);

  answer = vec3<f32>(
    PI * plant.specular_weight * sun_glint(normal, to_eye, to_sun, plant.roughness, plant.head_on).x,
    PI * solid.specular_weight * sun_glint(normal, to_eye, to_sun, solid.roughness, solid.head_on).x,
    solid.roughness);";
  let Some(answers) = run_gpu_probe("common/reflection_trace", body, &cases) else {
    return;
  };

  for (answer, (case, _)) in answers.iter().zip(&cases) {
    let Vec3 {
      x: plant,
      y: solid,
      z: roughness,
    } = *answer;

    assert!(
      plant > 0.0 && plant < 0.01,
      "facing {} height {}: a plant's {plant}",
      case.x,
      case.y
    );
    assert!(
      solid > plant * 5.0 && roughness < 0.6,
      "facing {} height {}: another surface's {solid} at a roughness of {roughness}",
      case.x,
      case.y
    );
  }
}
