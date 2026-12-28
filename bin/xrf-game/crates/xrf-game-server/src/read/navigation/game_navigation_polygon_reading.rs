use serde::Serialize;
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::{NavigationMesh, NavigationPolygon, NavigationPolygonId, NavigationReachability};

use crate::read::navigation::game_navigation_link_reading::GameNavigationLinkReading;

/// Polygon of the navigation mesh nearest to a point.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameNavigationPolygonReading {
  pub id: usize,
  /// Horizontal distance from the point, 0 when the polygon lies under it.
  pub distance_m: f32,
  /// Height of the ground at the point.
  pub height_m: f32,
  /// Whether a creature gets here on foot from the level's main ground.
  pub is_reachable: bool,
  pub corners_m: Vec<[f32; 3]>,
  /// Polygons a step leads to, once for each opening.
  pub neighbours: Vec<usize>,
  /// Links that start on the polygon.
  pub links: Vec<GameNavigationLinkReading>,
}

impl GameNavigationPolygonReading {
  /// Creates the reading of polygon `id` of `mesh` as seen from `point`.
  pub(crate) fn of(mesh: &NavigationMesh, id: NavigationPolygonId, point: Vec3) -> Self {
    let polygon: NavigationPolygon<'_> = mesh.get_polygon(id);
    let place: Vec2 = Vec2::new(point.x, point.z);

    Self {
      id: id.get_index(),
      distance_m: polygon.get_distance(place),
      height_m: polygon.get_height(place),
      is_reachable: NavigationReachability::of_main_island(mesh).is_reachable(id),
      corners_m: polygon.get_corners().map(|corner| corner.to_array()).collect(),
      neighbours: polygon
        .get_portals()
        .iter()
        .map(|portal| portal.polygon.get_index())
        .collect(),
      links: polygon.get_links().iter().map(GameNavigationLinkReading::of).collect(),
    }
  }
}
