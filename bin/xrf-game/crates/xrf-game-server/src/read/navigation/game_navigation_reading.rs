use serde::Serialize;

use crate::read::navigation::game_navigation_polygon_reading::GameNavigationPolygonReading;

/// Navigation mesh of the played level at a point.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameNavigationReading {
  /// Point asked about; null without a player to take it from.
  pub point_m: Option<[f32; 3]>,
  /// Polygon under or nearest to the point; null when none is in reach.
  pub polygon: Option<GameNavigationPolygonReading>,
  /// Why there is no polygon; null when there is one.
  pub polygon_absent: Option<&'static str>,
  /// Polygons of the whole mesh.
  pub polygons: usize,
  /// Links of the whole mesh.
  pub links: usize,
}

impl GameNavigationReading {
  /// Describes the polygon, or why there is none.
  pub fn describe(&self) -> Vec<String> {
    let polygon: String = match &self.polygon {
      Some(polygon) => format!(
        "polygon {} at height {:.2} m, {:.2} m aside, {} neighbours, {} links",
        polygon.id,
        polygon.height_m,
        polygon.distance_m,
        polygon.neighbours.len(),
        polygon.links.len()
      ),
      None => String::from(self.polygon_absent.unwrap_or_default()),
    };

    vec![
      polygon,
      format!("{} polygons and {} links on the level", self.polygons, self.links),
    ]
  }
}
