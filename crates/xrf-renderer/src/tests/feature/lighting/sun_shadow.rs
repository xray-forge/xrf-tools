use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_mapped_gpu_probe;

/// A case's layers of the maps: its cascade's, and its translucent casters', none below nought.
const fn case(map: f32, translucent: f32) -> (Vec4, Vec4) {
  (Vec4::new(map, translucent, 0.0, 0.0), Vec4::ZERO)
}

// Translucent casters take their strength's share of the sun from the ground and from a plant alike, and none from the
// grass, which they are; what an opaque caster shades they darken no further, and a cascade without them is left alone.
#[test]
fn translucent_casters_take_their_strengths_share_of_the_sun_and_none_from_the_grass() {
  // A point halfway up the maps' reversed depth: open to the sun over the first layer, shaded by what the second holds.
  const OPEN: f32 = 0.0;
  const COVERED: f32 = 1.0;

  let Some(answers) = run_mapped_gpu_probe(
    "common/sun_shadow",
    &[0.0, 0.9],
    "var shadows: Shadows;
  let cascade: u32 = u32(first.x);
  let up: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

  // The cascade the case asks for holds the point, one before it nowhere near.
  shadows.count = cascade + 1u;
  shadows.resolution = 8.0;
  shadows.filter_reach = 1u;
  shadows.translucent_strength = 0.7;

  for (var view: u32 = 0u; view < 4u; view++) {
    shadows.matrices[view] = mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0),
      vec4<f32>(0.0, 0.0, 1.0, 0.0), vec4<f32>(select(9.0, 0.0, view == cascade), 0.0, 0.0, 1.0));
    shadows.static_layers[view] = NO_LAYER;
    shadows.translucent_layers[view] = select(u32(first.y), NO_LAYER, first.y < 0.0);
  }

  let point: vec3<f32> = vec3<f32>(0.0, 0.0, 0.5);

  answer = vec3<f32>(
    sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0, up),
    plant_sun_shadow(probe_maps, probe_maps, probe_compare, shadows, point, up, 1.0),
    grass_sun_shadow(probe_maps, probe_maps, probe_compare, shadows, point, up, 1.0));",
    &[
      case(OPEN, COVERED),
      case(OPEN, -1.0),
      case(OPEN, OPEN),
      case(COVERED, COVERED),
    ],
  ) else {
    return;
  };

  for (index, expected) in [Vec3::new(0.3, 0.3, 1.0), Vec3::ONE, Vec3::ONE].into_iter().enumerate() {
    assert!(
      answers[index].abs_diff_eq(expected, 1e-4),
      "case {index}: {}",
      answers[index]
    );
  }

  assert_eq!(answers[3].x, 0.0, "shaded whole already");
}
