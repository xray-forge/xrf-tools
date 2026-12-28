use xrf_math::glam::{Vec2, Vec3};

use crate::tests::fixtures::{CELL_SIZE, FloorPlan, at};
use crate::{
  NavigationFilter, NavigationLeg, NavigationLocation, NavigationMesh, NavigationObstacle, NavigationObstacles,
  NavigationPathSearch, NavigationTurn,
};

const RADIUS: f32 = 0.3;

fn stand(mesh: &NavigationMesh, column: f32, row: f32, height: f32) -> NavigationLocation {
  mesh.find_standing(at(column, row, height), None).expect("ground")
}

/// Whole path of a body of `radius`: the start, every turn and the goal.
fn walk(
  mesh: &NavigationMesh,
  from: NavigationLocation,
  goal: NavigationLocation,
  radius: f32,
  obstacles: &NavigationObstacles,
) -> Option<Vec<NavigationTurn>> {
  let mut search: NavigationPathSearch<'_> = NavigationPathSearch::new(mesh);
  let turn = |location: NavigationLocation| NavigationTurn {
    location,
    is_drop: false,
  };
  let mut path: Vec<NavigationTurn> = vec![turn(from)];

  for _ in 0..100 {
    let leg: NavigationLeg = search.find_leg(path.last()?.location, goal, NavigationFilter { radius, obstacles })?;

    path.extend(leg.turns);

    if leg.is_last {
      path.push(turn(goal));

      return Some(path);
    }
  }

  panic!("the path never ends");
}

/// Asserts that every stretch of `path` walked on foot is clear.
fn assert_clear(mesh: &NavigationMesh, path: &[NavigationTurn]) {
  for ends in path.windows(2).filter(|ends| !ends[1].is_drop) {
    assert!(
      !mesh.raycast(ends[0].location, ends[1].location.position).is_blocked,
      "{} to {}",
      ends[0].location.position,
      ends[1].location.position
    );
  }
}

fn measure(path: &[NavigationTurn]) -> f32 {
  path
    .windows(2)
    .map(|ends| {
      let [from, to]: [Vec3; 2] = [ends[0], ends[1]].map(|turn| turn.location.position);

      Vec2::new(to.x - from.x, to.z - from.z).length()
    })
    .sum()
}

/// Yard of 24 by 24 cells with a wall of one cell across, open over the last `gap` rows.
fn create_yard(gap: u32) -> NavigationMesh {
  FloorPlan::new(24, 24, |column, row| (column != 12 || row >= 24 - gap).then_some(0.0))
    .build()
    .1
}

#[test]
fn an_open_way_has_no_turns() {
  let mesh: NavigationMesh = create_yard(24);
  let path: Vec<NavigationTurn> = walk(
    &mesh,
    stand(&mesh, 2.0, 3.0, 0.0),
    stand(&mesh, 21.0, 17.0, 0.0),
    RADIUS,
    &NavigationObstacles::default(),
  )
  .unwrap();

  assert_eq!(path.len(), 2);
}

#[test]
fn a_way_turns_a_bodys_half_width_from_a_corner() {
  let mesh: NavigationMesh = create_yard(8);
  let path: Vec<NavigationTurn> = walk(
    &mesh,
    stand(&mesh, 4.0, 4.0, 0.0),
    stand(&mesh, 20.0, 4.0, 0.0),
    RADIUS,
    &NavigationObstacles::default(),
  )
  .unwrap();
  let corners: [Vec3; 2] = [at(12.0, 16.0, 0.0), at(13.0, 16.0, 0.0)];

  assert_clear(&mesh, &path);
  assert!((3..=6).contains(&path.len()), "{path:?}");

  for turn in &path[1..path.len() - 1] {
    let distance: f32 = corners
      .iter()
      .map(|corner| corner.distance(turn.location.position))
      .fold(f32::INFINITY, f32::min);

    assert!((RADIUS - 1e-3..RADIUS + 0.05).contains(&distance), "{distance}");
  }
}

#[test]
fn a_large_body_goes_round_a_narrow_gap_and_through_it_when_nothing_else_leads_on() {
  let create = |is_door: bool| {
    FloorPlan::new(24, 24, |column, row| {
      (column != 12 || row == 8 || (is_door && (10..13).contains(&row))).then_some(0.0)
    })
    .build()
    .1
  };
  let cross = |mesh: &NavigationMesh, radius: f32| -> f32 {
    let path: Vec<NavigationTurn> = walk(
      mesh,
      stand(mesh, 6.0, 8.5, 0.0),
      stand(mesh, 19.0, 8.5, 0.0),
      radius,
      &NavigationObstacles::default(),
    )
    .unwrap();

    assert_clear(mesh, &path);
    measure(&path)
  };
  let straight: f32 = 13.0 * CELL_SIZE;

  assert!((cross(&create(true), RADIUS) - straight).abs() < 0.01);
  assert!(cross(&create(true), 0.8) > straight + 0.1);
  assert!((cross(&create(false), 0.8) - straight).abs() < 0.1);
}

#[test]
fn a_body_in_a_doorway_is_gone_round_and_one_in_the_open_is_not() {
  let mesh: NavigationMesh = FloorPlan::new(24, 24, |column, row| {
    (!(8..16).contains(&column) || row == 8 || row == 12).then_some(0.0)
  })
  .build()
  .1;
  let (from, goal): (NavigationLocation, NavigationLocation) =
    (stand(&mesh, 4.0, 8.5, 0.0), stand(&mesh, 20.0, 8.5, 0.0));
  let find = |column: f32, row: f32| {
    let obstacles: NavigationObstacles = NavigationObstacles::new(vec![NavigationObstacle {
      location: stand(&mesh, column, row, 0.0),
      radius: RADIUS,
    }]);

    measure(&walk(&mesh, from, goal, RADIUS, &obstacles).unwrap())
  };
  let straight: f32 = 16.0 * CELL_SIZE;

  assert!(find(12.0, 8.5) > straight + 0.5, "round by the other way");
  assert!((find(5.0, 8.5) - straight).abs() < 0.01, "stepped round in the open");
}

#[test]
fn a_body_on_either_side_of_a_doorway_in_a_thin_wall_is_gone_round() {
  // Two rooms side by side with no ground between them, joined over rows 8 and 12.
  let mut plan: FloorPlan = FloorPlan::new(24, 24, |_, _| Some(0.0));

  for row in (0..24).filter(|row| ![8, 12].contains(row)) {
    plan.add_wall((11, row), (12, row));
  }

  let mesh: NavigationMesh = plan.build().1;
  let (from, goal): (NavigationLocation, NavigationLocation) =
    (stand(&mesh, 6.0, 8.5, 0.0), stand(&mesh, 18.0, 8.5, 0.0));
  let find = |column: f32| {
    let obstacles: NavigationObstacles = NavigationObstacles::new(vec![NavigationObstacle {
      location: stand(&mesh, column, 8.5, 0.0),
      radius: RADIUS,
    }]);

    measure(&walk(&mesh, from, goal, RADIUS, &obstacles).unwrap())
  };
  let straight: f32 = 12.0 * CELL_SIZE;

  assert!(find(11.6) > straight + 0.5, "before it");
  assert!(find(12.4) > straight + 0.5, "behind it");
  assert!((find(9.0) - straight).abs() < 0.01, "well before it, in the open");
}

#[test]
fn nothing_is_searched_for_a_way_that_does_not_exist() {
  let mesh: NavigationMesh = create_yard(0);
  let mut search: NavigationPathSearch<'_> = NavigationPathSearch::new(&mesh);
  let obstacles: NavigationObstacles = NavigationObstacles::default();

  assert_eq!(
    search.find_leg(
      stand(&mesh, 4.0, 4.0, 0.0),
      stand(&mesh, 20.0, 4.0, 0.0),
      NavigationFilter {
        radius: RADIUS,
        obstacles: &obstacles,
      },
    ),
    None
  );
  assert_eq!(search.get_expanded(), 0);
}

#[test]
fn a_ledge_is_walked_down_and_never_up() {
  let mut plan: FloorPlan = FloorPlan::new(20, 10, |column, _| Some(if column < 10 { 0.0 } else { -3.0 }));

  plan.add_link((9, 6), (10, 6));

  let mesh: NavigationMesh = plan.build().1;
  let (top, bottom): (NavigationLocation, NavigationLocation) =
    (stand(&mesh, 3.0, 3.0, 0.0), stand(&mesh, 17.0, 3.0, -3.0));
  let path: Vec<NavigationTurn> = walk(&mesh, top, bottom, RADIUS, &NavigationObstacles::default()).unwrap();
  let drops: Vec<usize> = (0..path.len()).filter(|index| path[*index].is_drop).collect();

  assert_clear(&mesh, &path);
  assert_eq!(drops.len(), 1);
  assert_eq!(path[drops[0] - 1].location.position.y, 0.0);
  assert_eq!(path[drops[0]].location.position.y, -3.0);
  assert_eq!(walk(&mesh, bottom, top, RADIUS, &NavigationObstacles::default()), None);
}

/// Level of `side` by `side` cells whose walls lead to and fro.
fn create_maze(side: u32) -> NavigationMesh {
  FloorPlan::new(side, side, |column, row| {
    let is_open: bool = if column / 16 % 2 == 0 {
      row % 64 >= 56
    } else {
      row % 64 < 8
    };

    (column % 16 != 15 || is_open).then_some(0.0)
  })
  .build()
  .1
}

#[test]
fn a_long_way_is_found_leg_by_leg_and_costs_as_much_on_a_larger_level() {
  let expand = |side: u32| {
    let mesh: NavigationMesh = create_maze(side);
    let (from, goal): (NavigationLocation, NavigationLocation) =
      (stand(&mesh, 4.0, 4.0, 0.0), stand(&mesh, 180.0, 20.0, 0.0));
    let path: Vec<NavigationTurn> = walk(&mesh, from, goal, RADIUS, &NavigationObstacles::default()).unwrap();
    let mut search: NavigationPathSearch<'_> = NavigationPathSearch::new(&mesh);
    let obstacles: NavigationObstacles = NavigationObstacles::default();
    let first: NavigationLeg = search
      .find_leg(
        from,
        goal,
        NavigationFilter {
          radius: RADIUS,
          obstacles: &obstacles,
        },
      )
      .unwrap();

    assert_clear(&mesh, &path);
    assert!(!first.is_last);
    search.get_expanded()
  };

  let (small, large): (usize, usize) = (expand(192), expand(384));

  assert!(large <= small * 2, "{small} grew to {large}");
}
