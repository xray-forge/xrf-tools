use xrf_job::testing::create_test_pool;

use crate::fixtures::FloorPlan;
use crate::tests::fixtures::MeshProbe;
use crate::{NavigationMesh, NavigationMeshBuilder, WalkableCell, WalkableHeightfield};

/// Checks that every cell is covered and that each step, and nothing else, leads from a cell to the next. Returns the
/// number of parts no portal joins and the area in cells.
fn check_plan(plan: &FloorPlan) -> (usize, f32) {
  let (heightfield, mesh) = plan.build();
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };

  assert_eq!(probe.get_uncovered(), []);
  assert_eq!(probe.get_wrong_steps(), []);

  for id in mesh.get_polygon_ids() {
    assert!(mesh.get_polygon(id).get_area() > 0.0);
  }

  (probe.mesh.get_island_count(), probe.get_area())
}

#[test]
fn a_plain_is_one_piece_over_many_tiles() {
  let (islands, area): (usize, f32) = check_plan(&FloorPlan::new(70, 40, |_, _| Some(12.0)));

  assert_eq!(islands, 1);
  assert!((area - 2800.0).abs() < 0.5, "{area}");
}

#[test]
fn stairs_keep_their_height() {
  let plan: FloorPlan = FloorPlan::new(50, 8, |column, _| Some(column.clamp(10, 40) as f32 * 0.5));
  let (heightfield, mesh) = plan.build();

  assert_eq!(check_plan(&plan).0, 1);

  for cell in heightfield.get_cells() {
    let middle = heightfield.get_middle(cell);
    let polygon = mesh.find_nearest_polygon(middle, 0.0, 0.5).unwrap();
    let height: f32 = mesh.get_polygon(polygon).get_height([middle.x, middle.z].into());

    // Less than one stair.
    assert!((height - cell.height).abs() < 0.5, "{height} at {cell:?}");
  }
}

#[test]
fn floors_over_each_other_stay_apart() {
  let mut plan: FloorPlan = FloorPlan::new(40, 20, |_, _| Some(0.0));

  plan.add_floor(40, 20, |_, _| Some(3.0));

  let (islands, area): (usize, f32) = check_plan(&plan);

  assert_eq!(islands, 2);
  assert!((area - 1600.0).abs() < 0.5, "{area}");
}

#[test]
fn a_ramp_joins_two_floors_over_each_other() {
  let mut plan: FloorPlan = FloorPlan::new(20, 20, |_, _| Some(0.0));

  // Out of the lower floor's side, up, and back over it.
  plan.add_floor(28, 20, |column, row| match (column, row) {
    (20.., ..=2) => Some((column - 19) as f32 * 0.25),
    (27, 3..=16) => Some(2.0 + (row - 2) as f32 * 0.1),
    (20.., 17..) => Some(3.4 + (27 - column) as f32 * 0.05),
    (..20, _) => Some(4.0),
    _ => None,
  });

  assert_eq!(check_plan(&plan).0, 1);
}

#[test]
fn a_doorway_of_one_cell_stays_open() {
  // In the middle of a tile, and on the side of one, along both axes.
  for wall in [15, 31, 32] {
    let across: FloorPlan = FloorPlan::new(48, 20, |column, row| (column != wall || row == 9).then_some(0.0));
    let along: FloorPlan = FloorPlan::new(20, 48, |column, row| (row != wall || column == 9).then_some(0.0));

    assert_eq!(check_plan(&across).0, 1);
    assert_eq!(check_plan(&along).0, 1);
  }
}

#[test]
fn nobody_walks_through_a_thin_wall() {
  // A fence between two cells takes no cell of its own, so only the missing links tell of it.
  for column in [14, 31] {
    let mut fenced: FloorPlan = FloorPlan::new(48, 20, |_, _| Some(0.0));
    let mut gated: FloorPlan = FloorPlan::new(48, 20, |_, _| Some(0.0));

    for row in 0..20 {
      fenced.add_wall((column, row), (column + 1, row));

      if row != 9 {
        gated.add_wall((column, row), (column + 1, row));
      }
    }

    assert_eq!(check_plan(&fenced).0, 2);
    assert_eq!(check_plan(&gated).0, 1);
  }
}

#[test]
fn a_hole_stays_a_hole() {
  let plan: FloorPlan = FloorPlan::new(30, 30, |column, row| {
    (!(10..20).contains(&column) || !(12..18).contains(&row)).then_some(0.0)
  });
  let (islands, area): (usize, f32) = check_plan(&plan);

  assert_eq!(islands, 1);
  assert!((area - 840.0).abs() < 0.5, "{area}");
}

#[test]
fn a_seam_stays_open_over_a_dip() {
  // One straight edge spans the seam, so its middle lies metres over the ground.
  let plan: FloorPlan = FloorPlan::new(48, 24, |_, row| Some((row as f32 - 12.0).abs() * 0.3));

  assert_eq!(check_plan(&plan).0, 1);
}

#[test]
fn regions_that_meet_on_a_seam_keep_their_own_walls() {
  // Two halls side by side open to the next tile, with a wall between them that ends short of it.
  let mut plan: FloorPlan = FloorPlan::new(48, 24, |_, _| Some(0.0));

  for column in 0..30 {
    plan.add_wall((column, 11), (column, 12));
  }

  assert_eq!(check_plan(&plan).0, 1);
}

#[test]
fn ground_full_of_holes_opens_every_step() {
  let plan: FloorPlan = FloorPlan::new(70, 40, |column, row| {
    ((column * 7 + row * 13) % 11 != 0).then_some((column as f32 * 0.4).sin())
  });

  check_plan(&plan);
}

#[test]
fn any_number_of_threads_builds_the_same_mesh() {
  let plan: FloorPlan = FloorPlan::new(90, 40, |column, row| {
    ((column * 7 + row * 13) % 11 != 0).then_some((column % 9) as f32 * 0.1)
  });
  let heightfield: WalkableHeightfield = plan.create_heightfield();
  let [one, four]: [NavigationMesh; 2] =
    [1, 4].map(|workers| create_test_pool(workers).install(|| NavigationMeshBuilder::build(&heightfield).unwrap()));

  assert!(one.get_polygon_count() > 100);
  assert!(one == four);
}

#[test]
fn no_cells_build_an_empty_mesh() {
  let heightfield: WalkableHeightfield =
    WalkableHeightfield::new(FloorPlan::CORNER, FloorPlan::CELL_SIZE, vec![]).unwrap();
  let mesh: NavigationMesh = NavigationMeshBuilder::build(&heightfield).unwrap();

  assert_eq!(mesh.get_polygon_count(), 0);
}

#[test]
fn refuses_more_height_or_floors_than_the_builder_counts() {
  let create = |heights: Vec<f32>| {
    let cells: Vec<WalkableCell> = heights
      .into_iter()
      .map(|height| WalkableCell {
        column: 3,
        row: 3,
        height,
        links: [WalkableCell::NO_LINK; 4],
      })
      .collect();

    WalkableHeightfield::new(FloorPlan::CORNER, FloorPlan::CELL_SIZE, cells).unwrap()
  };
  let tall = NavigationMeshBuilder::build(&create(vec![0.0, 3001.0]));
  let stacked = NavigationMeshBuilder::build(&create((0..64).map(|floor| floor as f32 * 3.0).collect()));

  assert!(tall.unwrap_err().to_string().contains("too much height"));
  assert!(stacked.unwrap_err().to_string().contains("lie over each other"));
}
