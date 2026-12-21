use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_mapped_gpu_probe;

/// A layer open to the sun at a point halfway up the maps' reversed depth, and one shading it.
const OPEN: f32 = 0.0;
const COVERED: f32 = 0.9;
/// Layers for four cascades, the first two casting something solid or not and leaves or not, and a translucent layer
/// for each: open, then shading.
const LAYERS: [f32; 10] = [
  OPEN, COVERED, OPEN, COVERED, OPEN, OPEN, COVERED, COVERED, OPEN, COVERED,
];

/// The cascade standing for whether something solid and whether leaves shade the point, by [`LAYERS`].
const fn cascade(is_solid: bool, is_leafy: bool) -> f32 {
  match (is_solid, is_leafy) {
    (false, false) => 0.0,
    (true, false) => 1.0,
    (false, true) => 2.0,
    (true, true) => 3.0,
  }
}

/// A case's cascade, and its translucent casters' layer, none below nought.
const fn case(cascade: f32, translucent: f32) -> (Vec4, Vec4) {
  (Vec4::new(cascade, translucent, 0.0, 0.0), Vec4::ZERO)
}

// Leaves and translucent casters each take their strength's share of the sun from the ground and a plant alike, the
// grass losing the leaves' alone, being the translucent casters itself; a cascade without a layer of the latter is left
// alone, and what something solid shades nothing darkens or lights. A shaft's one tap takes the leaves' share too.
#[test]
fn leaves_and_translucent_casters_take_their_strengths_share_of_the_sun() {
  const NONE: f32 = -1.0;
  const GRASSY: f32 = 9.0;

  let Some(answers) = run_mapped_gpu_probe(
    "common/sun_shadow",
    &LAYERS,
    "var shadows: Shadows;
  let cascade: u32 = u32(first.x);
  let up: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

  // The cascade the case asks for holds the point, one before it nowhere near.
  shadows.count = cascade + 1u;
  shadows.resolution = 8.0;
  shadows.filter_reach = 1u;
  shadows.translucent_strength = 0.7;
  shadows.foliage_strength = 0.6;

  for (var view: u32 = 0u; view < 4u; view++) {
    // A map a hundred metres deep, so the leaves stand far enough off to shade a plant whole.
    shadows.matrices[view] = mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0),
      vec4<f32>(0.0, 0.0, 0.01, 0.0), vec4<f32>(select(9.0, 0.0, view == cascade), 0.0, 0.0, 1.0));
    shadows.translucent_layers[view] = select(u32(first.y), NO_LAYER, first.y < 0.0);
  }

  let point: vec3<f32> = vec3<f32>(0.0, 0.0, 50.0);
  let ground: f32 = sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0, up);

  answer = vec3<f32>(
    ground,
    select(-1.0, ground, abs(ground - plant_sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0)) < 1e-3),
    grass_sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0) + 10.0 *
      sun_shadow_tap(probe_maps, shadows, point));",
    &[
      case(cascade(false, false), NONE),
      case(cascade(false, false), GRASSY),
      case(cascade(false, true), NONE),
      case(cascade(false, true), GRASSY),
      case(cascade(true, false), NONE),
      case(cascade(true, true), GRASSY),
    ],
  ) else {
    return;
  };

  for (index, (ground, grass, tap)) in [
    (1.0, 1.0, 1.0),
    (0.3, 1.0, 1.0),
    (0.4, 0.4, 0.4),
    (0.12, 0.4, 0.4),
    (0.0, 0.0, 0.0),
    (0.0, 0.0, 0.0),
  ]
  .into_iter()
  .enumerate()
  {
    let expected: Vec3 = Vec3::new(ground, ground, grass + 10.0 * tap);

    assert!(
      answers[index].abs_diff_eq(expected, 1e-3),
      "case {index}: {} for {expected}",
      answers[index]
    );
  }
}
