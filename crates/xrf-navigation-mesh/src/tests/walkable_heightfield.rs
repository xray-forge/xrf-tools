use xrf_math::glam::Vec2;

use crate::fixtures::FloorPlan;
use crate::{WalkableCell, WalkableHeightfield};

fn create_cell(column: u32, row: u32) -> WalkableCell {
  WalkableCell {
    column,
    row,
    height: 0.0,
    links: [WalkableCell::NO_LINK; 4],
  }
}

fn get_error(cells: Vec<WalkableCell>) -> String {
  WalkableHeightfield::new(FloorPlan::CORNER, FloorPlan::CELL_SIZE, cells)
    .unwrap_err()
    .to_string()
}

#[test]
fn refuses_cells_out_of_order() {
  assert!(get_error(vec![create_cell(0, 1), create_cell(0, 0)]).contains("not sorted"));
}

#[test]
fn refuses_a_link_to_a_cell_not_beside_it() {
  let mut far: WalkableCell = create_cell(0, 0);
  let mut past: WalkableCell = create_cell(0, 0);

  far.links[2] = 1;
  past.links[2] = 7;

  assert!(get_error(vec![far, create_cell(2, 0)]).contains("links to 1"));
  assert!(get_error(vec![past]).contains("links to 7"));
}

#[test]
fn refuses_places_and_numbers_of_no_level() {
  let mut lost: WalkableCell = create_cell(0, 0);

  lost.height = f32::NAN;

  assert!(get_error(vec![lost]).contains("outside any level"));
  assert!(get_error(vec![create_cell(WalkableHeightfield::MAX_SIDE, 0)]).contains("outside any level"));
  assert!(WalkableHeightfield::new(FloorPlan::CORNER, 0.0, vec![]).is_err());
  assert!(WalkableHeightfield::new(Vec2::NAN, FloorPlan::CELL_SIZE, vec![]).is_err());
}

#[test]
fn finds_the_cells_of_a_row() {
  let cells: Vec<WalkableCell> = [(1, 0), (4, 0), (4, 0), (0, 2), (9, 2)]
    .map(|(column, row)| create_cell(column, row))
    .to_vec();
  let heightfield: WalkableHeightfield =
    WalkableHeightfield::new(FloorPlan::CORNER, FloorPlan::CELL_SIZE, cells).unwrap();

  assert_eq!((heightfield.get_columns(), heightfield.get_rows()), (10, 3));
  assert_eq!(heightfield.get_row(0, 2..5), 1..3);
  assert_eq!(heightfield.get_row(1, 0..10), 3..3);
  assert_eq!(heightfield.get_row(2, 0..9), 3..4);
  assert_eq!(heightfield.get_row(3, 0..10), 0..0);
}
