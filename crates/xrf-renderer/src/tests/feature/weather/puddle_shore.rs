//! Shore of a puddle on the GPU: the order in which ground turns into water, and the water's colour by its depth.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// Points from well above a puddle's waterline to deep under it, as shares of the relief's depth.
const SUBMERGED: [f32; 9] = [-1.0, -0.5, -0.3, -0.1, 0.0, 0.05, 0.1, 0.3, 0.7];

/// Returns the first three parts of the shore at each point (waterlogged, filmed and levelled ground), or, for
/// `is_open`, the levelled ground, open water and deep water. `None` without a GPU.
fn read_shore(blur: f32, is_open: bool) -> Option<Vec<Vec3>> {
  let cases: Vec<(Vec4, Vec4)> = SUBMERGED
    .iter()
    .map(|submerged| {
      (
        Vec4::new(*submerged, blur, f32::from(u8::from(is_open)), 0.0),
        Vec4::ZERO,
      )
    })
    .collect();

  run_gpu_probe(
    "common/puddle_shore",
    "let shore: PuddleShore = puddle_shore(first.x, first.y);

  answer = select(vec3<f32>(shore.soaked, shore.filmed, shore.levelled),
    vec3<f32>(shore.levelled, shore.open, shore.deep), first.z > 0.5);",
    &cases,
  )
}

/// Returns the water's factor on the albedo at each depth in metres beside ground of the factor `ground`, or `None`
/// without a GPU.
fn colour_water(ground: f32, depths: &[f32]) -> Option<Vec<Vec3>> {
  let cases: Vec<(Vec4, Vec4)> = depths
    .iter()
    .map(|depth| (Vec4::new(ground, *depth, 0.0, 0.0), Vec4::ZERO))
    .collect();

  run_gpu_probe(
    "common/puddle_shore",
    "answer = puddle_colour(vec3<f32>(first.x), first.y);",
    &cases,
  )
}

#[test]
fn each_part_of_a_shore_sets_in_after_the_wider_one() {
  for blur in [0.0, 0.2] {
    let (Some(ground), Some(water)) = (read_shore(blur, false), read_shore(blur, true)) else {
      return;
    };

    for ((ground, water), submerged) in ground.iter().zip(&water).zip(SUBMERGED) {
      let parts: [f32; 5] = [ground.x, ground.y, ground.z, water.y, water.z];

      assert!(
        parts.windows(2).all(|pair| pair[0] >= pair[1]),
        "{parts:?} at {submerged}"
      );
    }

    assert_eq!(ground[0], Vec3::new(0.0, 0.0, 0.0), "dry well above the water");
    assert_eq!(water[SUBMERGED.len() - 1].y, 1.0, "open water well under it");
  }
}

#[test]
fn the_water_starts_at_the_colour_of_the_ground_beside_it() {
  for ground in [0.4_f32, 0.65, 1.0] {
    let Some(colours) = colour_water(ground, &[0.0, 0.002, 0.004, 0.006]) else {
      return;
    };

    assert!(
      (colours[0] - Vec3::splat(ground)).abs().max_element() < 1e-5,
      "{} beside {ground}",
      colours[0]
    );
    assert!(
      colours.windows(2).all(|pair| pair[1].cmplt(pair[0]).all()),
      "darker with depth: {colours:?}"
    );
  }
}

#[test]
fn shallow_water_a_few_millimetres_deep_has_its_own_colour() {
  let (Some(over_dark), Some(over_pale)) = (colour_water(0.4, &[0.006, 0.012]), colour_water(1.0, &[0.006, 0.012]))
  else {
    return;
  };

  assert_eq!(over_dark, over_pale, "whatever the ground beside it");
  assert!(
    over_dark.iter().all(|colour| colour.max_element() < 0.34),
    "a dark floor: {over_dark:?}"
  );
}
