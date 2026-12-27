use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::{run_gpu_probe, run_mapped_gpu_probe};

const OPEN: f32 = 0.0;
const COVERED: f32 = 0.9;
/// Four cascades with and without solid casters and leaves, then a translucent layer for each: open, then shading.
const LAYERS: [f32; 10] = [
  OPEN, COVERED, OPEN, COVERED, OPEN, OPEN, COVERED, COVERED, OPEN, COVERED,
];

const fn cascade(is_solid: bool, is_leafy: bool) -> f32 {
  match (is_solid, is_leafy) {
    (false, false) => 0.0,
    (true, false) => 1.0,
    (false, true) => 2.0,
    (true, true) => 3.0,
  }
}

const fn case(cascade: f32, translucent: f32) -> (Vec4, Vec4) {
  (Vec4::new(cascade, translucent, 0.0, 0.0), Vec4::ZERO)
}

// Leaves and translucent casters each take their strength's share of the sun from the ground and plants, but grass,
// itself a translucent caster, loses only the leaves' share. A cascade without a translucent layer is unchanged, and
// solid shade is final. A shaft's one tap takes the leaves' share too.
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

  // The requested cascade holds the point; the one before it is nowhere near.
  shadows.count = cascade + 1u;
  shadows.resolution = 8.0;
  shadows.filter_reach = 1u;
  shadows.translucent_strength = 0.7;
  shadows.foliage_strength = 0.6;

  for (var view: u32 = 0u; view < 4u; view++) {
    // A map 100 m deep, so the leaves are far enough off to shade a plant whole.
    shadows.matrices[view] = mat4x4<f32>(vec4<f32>(1.0, 0.0, 0.0, 0.0), vec4<f32>(0.0, 1.0, 0.0, 0.0),
      vec4<f32>(0.0, 0.0, 0.01, 0.0), vec4<f32>(select(9.0, 0.0, view == cascade), 0.0, 0.0, 1.0));
    shadows.translucent_layers[view] = select(u32(first.y), NO_LAYER, first.y < 0.0);
  }

  let point: vec3<f32> = vec3<f32>(0.0, 0.0, 50.0);
  let ground: f32 = sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0, up, 0u);

  answer = vec3<f32>(
    ground,
    select(-1.0, ground, abs(ground - plant_sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0, 0u)) < 1e-3),
    grass_sun_shadow(probe_maps, probe_compare, shadows, point, up, 1.0, 0u) + 10.0 *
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

// A quarter into the band from its edge, a quarter of the noise keeps the nearest cascade and the rest takes the next,
// which is what the blend weighs them by. Inside the band's inner side, or where the next does not hold the point, the
// nearest is kept.
#[test]
fn the_noise_picks_a_cascade_by_its_share_of_the_blend() {
  const HELD: f32 = 0.5;
  const MISSED: f32 = 2.0;

  let cases: [(f32, f32, f32, f32); 7] = [
    (0.0, 1.0, HELD, 0.0),
    (0.86, 0.2, HELD, 0.0),
    (0.86, 0.3, HELD, 1.0),
    (0.86, 1.0, HELD, 1.0),
    (0.86, 1.0, MISSED, 0.0),
    (0.99, 0.0, HELD, 1.0),
    (0.99, 0.0, MISSED, 2.0),
  ];
  let points: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|&(across, noise, next, _)| (Vec4::new(across, noise, next, 0.0), Vec4::ZERO))
    .collect();

  let Some(answers) = run_gpu_probe(
    "common/sun_shadow",
    "var shadows: Shadows;

  shadows.count = 2u;
  shadows.blends = vec4<f32>(0.2);

  for (var view: u32 = 0u; view < 2u; view++) {
    let scale: f32 = select(1.0, first.z, view == 1u);

    shadows.matrices[view] = mat4x4<f32>(vec4<f32>(scale, 0.0, 0.0, 0.0), vec4<f32>(0.0, scale, 0.0, 0.0),
      vec4<f32>(0.0, 0.0, 0.01, 0.0), vec4<f32>(0.0, 0.0, 0.0, 1.0));
  }

  answer = vec3<f32>(f32(dithered_sun_cascade(shadows, vec3<f32>(first.x, 0.0, 50.0), first.y)));",
    &points,
  ) else {
    return;
  };

  for (case, answer) in cases.iter().zip(answers) {
    assert_eq!(answer.x, case.3, "{case:?}");
  }
}
