use serde::{Deserialize, Serialize};

/// Largest width or height of a level map tile, in map pixels.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAP_TILE: u32 = 2048;

/// Map pixels a level map tile is drawn past each side, the reach of the screen-space passes around a pixel.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAP_TILE_MARGIN: u32 = 64;

/// Largest width or height of a level map, in map pixels.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAP_MOST_PIXELS: u32 = 16384;

/// Highest supersampling factor of a level map tile, on each side.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAP_MOST_SUPERSAMPLING: u32 = 4;

/// Request for a level map: an area in engine space seen from directly above, at `width` by `height` pixels.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMapCapture {
  /// Smallest `x` and `z` of the area in metres, the map's left and bottom edges.
  pub min_x: f32,
  pub min_z: f32,
  /// Largest `x` and `z` of the area in metres, the map's right and top edges.
  pub max_x: f32,
  pub max_z: f32,
  /// Height range that is drawn, in metres; everything below `bottom` or above `top` is cut away.
  pub bottom: f32,
  pub top: f32,
  /// Map size in pixels.
  pub width: u32,
  pub height: u32,
  /// Supersampling factor of a tile on each side, reduced to the map's pixels afterwards.
  pub supersampling: u32,
  /// Frames drawn at each tile before the one that is kept, so effects that accumulate over frames settle.
  pub settle_frames: u32,
  /// Whether grass is planted over each tile; experimental, as the engine's own map (`CDemoRecord`) draws none.
  pub is_grassed: bool,
}
