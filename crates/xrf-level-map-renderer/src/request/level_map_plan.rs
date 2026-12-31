use serde::Serialize;

/// Size and quality of a level map, worked out from its request.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMapPlan {
  /// Map size in pixels, in the proportions of its area.
  pub width: u32,
  pub height: u32,
  /// Metres of ground one pixel covers.
  pub metres_per_pixel: f64,
  /// Tiles the renderer draws the map in.
  pub tiles: u32,
  /// Supersampling factor of a tile on each side.
  pub supersampling: u32,
}
