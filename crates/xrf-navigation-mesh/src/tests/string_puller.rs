use xrf_math::glam::Vec2;

use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::path::leg_opening::LegOpening;
use crate::path::string_puller::StringPuller;

/// Turns of the string from `start` through openings given by their left and right ends.
fn pull(start: [f32; 2], openings: &[[[f32; 2]; 2]]) -> Vec<[f32; 2]> {
  let openings: Vec<LegOpening> = openings
    .iter()
    .map(|[left, right]| LegOpening {
      left: Vec2::from_array(*left),
      right: Vec2::from_array(*right),
      polygon: NavigationPolygonId::default(),
    })
    .collect();

  StringPuller::pull(Vec2::from_array(start), &openings)
    .into_iter()
    .map(|turn| turn.left.to_array())
    .collect()
}

#[test]
fn a_string_turns_on_the_ends_that_hold_it() {
  assert_eq!(
    pull([0.0, 0.0], &[[[2.0, 3.0], [2.0, -3.0]], [[8.0, 0.0], [8.0, 0.0]]]),
    Vec::<[f32; 2]>::new()
  );
  assert_eq!(
    pull(
      [0.0, 0.0],
      &[
        [[2.0, 4.0], [2.0, 2.0]],
        [[6.0, -2.0], [6.0, -4.0]],
        [[8.0, 0.0], [8.0, 0.0]]
      ]
    ),
    vec![[2.0, 2.0], [6.0, -2.0]]
  );
}

#[test]
fn a_string_that_goes_round_the_place_it_starts_at_turns_nowhere_for_it() {
  // Openings right round the start, then one to the left of it.
  let openings: [[[f32; 2]; 2]; 6] = [
    [[0.0, 5.0], [0.0, 0.0]],
    [[5.0, 0.0], [0.0, 0.0]],
    [[0.0, -5.0], [0.0, 0.0]],
    [[-5.0, 0.0], [0.0, 0.0]],
    [[-6.0, 1.0], [-6.0, 3.0]],
    [[-8.0, 8.0], [-8.0, 8.0]],
  ];

  assert_eq!(pull([0.0, 0.0], &openings), vec![[-6.0, 3.0]]);
}

#[test]
fn a_string_turns_round_the_end_of_an_opening_it_starts_in() {
  // Out through the opening and back below its lower end, which rounding leaves a hair off the line.
  for off in [-1e-5, 0.0, 1e-5] {
    let openings: [[[f32; 2]; 2]; 3] = [
      [[0.0, 7.0], [0.0, -1.0]],
      [[off, -3.0], [0.0, -1.0]],
      [[-20.0, -8.0], [-20.0, -8.0]],
    ];

    assert_eq!(pull([0.0, 0.0], &openings), vec![[0.0, -1.0]], "{off}");
  }
}
