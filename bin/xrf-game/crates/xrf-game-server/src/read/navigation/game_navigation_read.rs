use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::navigation::game_navigation_polygon_reading::GameNavigationPolygonReading;
use crate::read::navigation::game_navigation_reading::GameNavigationReading;

/// Read of the navigation mesh's polygon under a point, or nearest to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GameNavigationRead {
  /// Point in engine space; the player's record when `None`.
  pub point: Option<Vec3>,
}

impl GameNavigationRead {
  /// Most metres a polygon may lie aside of the point.
  const REACH: f32 = 2.0;

  /// Most metres a polygon may lie over or under the point.
  const REACH_HEIGHT: f32 = 4.0;

  /// Reason for no polygon on a level without a mesh.
  pub(crate) const NO_MESH: &'static str = "the level has no AI map, so no navigation mesh";

  /// Reason for no polygon without a point.
  pub(crate) const NO_POINT: &'static str = "the player has no place on the level";

  /// Reason for no polygon near the point.
  pub(crate) const NO_GROUND: &'static str = "no polygon lies within 2 m aside and 4 m over or under the point";
}

impl GameRead for GameNavigationRead {
  type Report = GameNavigationReading;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameNavigationReading {
    let state: &GameState = stepper.get_state();
    let point: Option<Vec3> = self.point.or_else(|| {
      state
        .world
        .objects
        .get_records()
        .get(state.world.player)
        .map(|record| record.position)
    });
    let absent = |reason: &'static str| GameNavigationReading {
      point_m: point.map(|point| point.to_array()),
      polygon_absent: Some(reason),
      ..GameNavigationReading::default()
    };
    let Some(mesh) = state.level.navigation_mesh.as_deref() else {
      return absent(Self::NO_MESH);
    };
    let Some(place) = point else {
      return absent(Self::NO_POINT);
    };
    let polygon: Option<GameNavigationPolygonReading> = mesh
      .find_nearest_polygon(place, Self::REACH, Self::REACH_HEIGHT)
      .map(|id| GameNavigationPolygonReading::of(mesh, id, place));

    GameNavigationReading {
      point_m: Some(place.to_array()),
      polygon_absent: polygon.is_none().then_some(Self::NO_GROUND),
      polygon,
      polygons: mesh.get_polygon_count(),
      links: mesh.get_link_count(),
    }
  }

  fn describe(report: GameNavigationReading) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
