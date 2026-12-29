use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::RenderViewOptions;

use crate::tests::feature::lighting::vbao::lighting_with;
use crate::tests::shader::gpu_probe::run_gpu_probe;

#[test]
fn hands_the_lighting_the_plants_share() {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.features.ambient_occlusion.plant_strength = 0.3;

  assert_eq!(lighting_with(&options).flora.w, 0.3);
}

// A plant takes only its share of the occlusion found around it, and every other surface takes it whole.
#[test]
fn a_plant_takes_its_share_of_the_occlusion() {
  let case = |visible: f32, share: f32| (Vec4::new(visible, share, 0.0, 0.0), Vec4::ZERO);
  let Some(answers) = run_gpu_probe(
    "common/occlusion",
    "let plant: f32 = f32(GBUFFER_FLAG_PLANT) / 255.0;

  answer = vec3<f32>(received_occlusion(first.x, plant, first.y), received_occlusion(first.x, 0.0, first.y), 0.0);",
    &[case(0.2, 0.5), case(0.2, 1.0), case(0.2, 0.0), case(1.0, 0.5)],
  ) else {
    return;
  };

  for (answer, plant, other) in [
    (answers[0], 0.6, 0.2),
    (answers[1], 0.2, 0.2),
    (answers[2], 1.0, 0.2),
    (answers[3], 1.0, 1.0),
  ] {
    assert!(
      answer.abs_diff_eq(Vec3::new(plant, other, 0.0), 1e-4),
      "{answer} for a plant's {plant}"
    );
  }
}
