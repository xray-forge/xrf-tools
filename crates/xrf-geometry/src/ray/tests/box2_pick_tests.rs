use xrf_math::EPS;
use xrf_testing::SyntheticNoise;

use crate::ray::box2_pick::Box2Pick;

#[test]
fn crosses_a_box_the_line_runs_through_either_way() {
  assert!(Box2Pick::is_crossing((2.0, 0.0), (3.0, 1.0), (0.0, 0.5), (1.0, 0.0)));
  assert!(
    Box2Pick::is_crossing((2.0, 0.0), (3.0, 1.0), (5.0, 0.5), (1.0, 0.0)),
    "behind the start"
  );
  assert!(
    Box2Pick::is_crossing((2.0, 2.0), (3.0, 3.0), (0.0, 0.0), (1.0, 1.0)),
    "along a diagonal"
  );
}

#[test]
fn misses_a_box_beside_the_line() {
  assert!(!Box2Pick::is_crossing((2.0, 0.0), (3.0, 1.0), (0.0, 5.0), (1.0, 0.0)));
  assert!(!Box2Pick::is_crossing((2.0, 0.0), (3.0, 1.0), (0.0, 5.0), (0.0, 1.0)));
  assert!(
    !Box2Pick::is_crossing((2.0, 0.0), (3.0, 1.0), (0.0, 0.5), (0.0, 0.0)),
    "no direction"
  );
}

// `Fbox2::pick_exact` as the engine writes it, a side at a time.
fn pick_exact(min: (f32, f32), max: (f32, f32), start: (f32, f32), direction: (f32, f32)) -> bool {
  let low: (f32, f32) = (min.0 - start.0, min.1 - start.1);
  let high: (f32, f32) = (max.0 - start.0, max.1 - start.1);
  let is_met = |side: f32, across: f32, along: f32, from: f32, to: f32| {
    let met: f32 = side / across * along;

    across != 0.0 && met >= from - EPS && met <= to + EPS
  };

  [low.0, high.0]
    .into_iter()
    .any(|side| is_met(side, direction.0, direction.1, low.1, high.1))
    || [low.1, high.1]
      .into_iter()
      .any(|side| is_met(side, direction.1, direction.0, low.0, high.0))
}

#[test]
fn answers_as_the_engine_side_by_side_does() {
  // Coordinates on a coarse grid, so lines run along sides, through corners and nowhere as often as across.
  let coordinate = |index: u32, field: u32| (SyntheticNoise::hash(index, field) >> 16) as f32 % 9.0 * 0.35 - 1.4;
  let mut crossed: usize = 0;

  for index in 0..100_000 {
    let min: (f32, f32) = (coordinate(index, 0), coordinate(index, 1));
    let max: (f32, f32) = (min.0 + 0.7, min.1 + 0.7);
    let start: (f32, f32) = (coordinate(index, 2), coordinate(index, 3));
    let direction: (f32, f32) = (coordinate(index, 4), coordinate(index, 5));
    let is_crossing: bool = pick_exact(min, max, start, direction);

    assert_eq!(
      Box2Pick::is_crossing(min, max, start, direction),
      is_crossing,
      "{min:?} {start:?} {direction:?}"
    );
    crossed += usize::from(is_crossing);
  }

  assert!((10_000..90_000).contains(&crossed), "both answers are tried: {crossed}");
}
