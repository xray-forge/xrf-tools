use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{navigation_mesh, state};
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::navigation::game_navigation_read::GameNavigationRead;
use crate::read::navigation::game_navigation_reading::GameNavigationReading;

fn read(has_mesh: bool, point: Option<Vec3>) -> GameNavigationReading {
  let mut state: GameState = state();

  state.level.navigation_mesh = has_mesh.then(|| Arc::new(navigation_mesh()));

  GameNavigationRead { point }.read(&LoopStepper::new(Duration::from_millis(10), state))
}

#[test]
fn reads_the_floor_nearest_the_point_with_the_links_that_start_on_it() {
  let roof: GameNavigationReading = read(true, Some(Vec3::new(6.0, 2.9, 2.5)));
  let floor: GameNavigationReading = read(true, Some(Vec3::new(6.0, 0.4, 2.5)));
  let (on_roof, on_floor) = (roof.polygon.expect("a roof"), floor.polygon.expect("a floor"));
  let written: Value = serde_json::to_value(&on_roof.links).expect("written");

  assert_eq!((on_roof.height_m, on_roof.distance_m), (3.0, 0.0));
  assert_eq!((on_floor.height_m, on_floor.distance_m), (0.0, 0.0));
  assert_ne!(on_roof.id, on_floor.id);
  assert!(on_floor.links.is_empty());
  // The roof is only dropped from.
  assert_eq!((on_roof.is_reachable, on_floor.is_reachable), (false, true));
  assert_eq!(written[0]["kind"], "drop");
  assert_eq!(written[0]["startM"], json!([4.5, 3.0, 2.5]));
  assert_eq!(written[0]["endM"], json!([3.5, 0.0, 2.5]));
  assert_eq!(floor.links, 1);
  assert_eq!(floor.polygon_absent, None);
}

#[test]
fn tells_why_there_is_no_polygon() {
  let far: GameNavigationReading = read(true, Some(Vec3::new(-3.0, 0.0, 2.5)));
  let without: GameNavigationReading = read(false, None);

  assert_eq!(far.polygon_absent, Some(GameNavigationRead::NO_GROUND));
  assert!(far.polygons > 0);
  assert_eq!(without.polygon_absent, Some(GameNavigationRead::NO_MESH));
  // The player's own place, when none is given.
  assert!(without.point_m.is_some());
}
