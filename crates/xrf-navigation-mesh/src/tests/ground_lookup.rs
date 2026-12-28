use xrf_math::glam::Vec3;

use crate::tests::fixtures::{FloorPlan, at};
use crate::{NavigationLocation, NavigationMesh};

/// Two floors 3 m apart over the first ten columns, and the lower one alone over ten more.
fn create_floors() -> NavigationMesh {
  let mut plan: FloorPlan = FloorPlan::new(20, 10, |_, _| Some(0.0));

  plan.add_floor(10, 10, |_, _| Some(3.0));
  plan.build().1
}

#[test]
fn feet_stand_on_the_floor_nearest_in_height() {
  let mesh: NavigationMesh = create_floors();
  let height = |feet: f32| {
    mesh
      .find_standing(at(5.0, 5.0, feet), None)
      .map(|ground| ground.position.y)
  };

  assert_eq!(height(0.2), Some(0.0));
  assert_eq!(height(1.4), Some(0.0));
  assert_eq!(height(1.6), Some(3.0));
  assert_eq!(height(6.9), Some(3.0));
  assert_eq!(height(7.1), None, "further over the ground than a drop leads");
  assert_eq!(height(-1.6), None, "further under it than a step climbs");
  assert_eq!(mesh.project_point(at(5.0, 5.0, 50.0), None).unwrap().position.y, 3.0);
  assert_eq!(mesh.project_point(at(25.0, 5.0, 0.0), None), None);
}

#[test]
fn a_walker_keeps_the_floor_it_stood_on() {
  let mesh: NavigationMesh = create_floors();
  let lower: NavigationLocation = mesh.find_standing(at(12.0, 5.0, 0.0), None).unwrap();
  let under: Vec3 = at(9.5, 5.0, 2.0);

  assert_eq!(mesh.find_standing(under, None).unwrap().position.y, 3.0);
  assert_eq!(mesh.find_standing(under, Some(lower.polygon)).unwrap().position.y, 0.0);
}

#[test]
fn ground_beside_the_feet_holds_who_lands_and_not_who_stands() {
  let mesh: NavigationMesh = create_floors();
  let beside: Vec3 = at(20.5, 5.0, 1.0);
  let landed: NavigationLocation = mesh.find_landing(beside).unwrap();

  assert!(
    landed.position.abs_diff_eq(at(20.0, 5.0, 0.0), 1e-3),
    "{}",
    landed.position
  );
  assert_eq!(mesh.find_standing(beside, None), None);
  assert_eq!(
    mesh.find_standing(landed.position, None),
    Some(landed),
    "found again where it was put"
  );
  assert_eq!(mesh.find_landing(at(22.0, 5.0, 0.0)), None);
}

#[test]
fn a_floor_just_beside_a_point_wins_over_one_a_storey_off() {
  let mesh: NavigationMesh = create_floors();
  let beside: Vec3 = at(10.3, 5.0, 3.0);
  let ledge: Vec3 = at(10.0, 5.0, 3.0);

  assert_eq!(mesh.find_standing(beside, None).unwrap().position.y, 0.0);
  assert!(mesh.find_landing(beside).unwrap().position.abs_diff_eq(ledge, 1e-3));
  assert!(mesh.find_ground(beside, 2.0).unwrap().position.abs_diff_eq(ledge, 1e-3));
}

#[test]
fn the_nearest_ground_is_the_nearest_in_space() {
  let mesh: NavigationMesh = create_floors();

  assert_eq!(mesh.find_ground(at(5.0, 5.0, 1.4), 2.0).unwrap().position.y, 0.0);
  assert_eq!(mesh.find_ground(at(5.0, 5.0, 2.9), 2.0).unwrap().position.y, 3.0);
  assert_eq!(mesh.find_ground(at(5.0, 5.0, 2.9), 0.0).unwrap().position.y, 3.0);
  assert!(
    mesh
      .find_ground(at(22.0, 5.0, 0.0), 2.0)
      .unwrap()
      .position
      .abs_diff_eq(at(20.0, 5.0, 0.0), 1e-3)
  );
  assert_eq!(mesh.find_ground(at(24.0, 5.0, 0.0), 2.0), None);
}
