use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::LevelMapArea;
use xrf_renderer_contract::{RENDER_MAP_TILE, RenderMapCapture};

use crate::request::{LevelMapPlan, LevelMapSupersampling};

/// Request for a level map: the area and heights drawn, and the size and quality to draw them at.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMapRequest {
  /// Area of the map, in engine space.
  pub area: LevelMapArea,
  /// Lowest and highest height that is drawn, in metres.
  pub bottom: f32,
  pub top: f32,
  /// Pixels of the longer side; the shorter follows the area's proportions.
  pub long_side: u32,
  /// Supersampling factor of a tile on each side; absent for the default of the size.
  pub supersampling: Option<u32>,
  /// Frames drawn at each tile before the one that is kept.
  pub settle_frames: u32,
  /// Whether grass is drawn; the engine's own map has none.
  pub is_grassed: bool,
}

impl LevelMapRequest {
  /// Plans the map's size and quality.
  ///
  /// # Errors
  ///
  /// Returns an error when the area or heights span nothing or are not finite, or the size or supersampling is past its
  /// limit.
  pub fn plan(&self) -> XrfResult<LevelMapPlan> {
    self.area.require_ground()?;

    let ground_width: f64 = f64::from(self.area.max_x) - f64::from(self.area.min_x);
    let ground_height: f64 = f64::from(self.area.max_z) - f64::from(self.area.min_z);
    let longest: f64 = ground_width.max(ground_height);

    if !longest.is_finite() {
      return Err(XrfError::invalid("A level map's area has no end"));
    }

    let height_range: f32 = self.top - self.bottom;

    if !height_range.is_finite() || height_range <= 0.0 {
      return Err(XrfError::invalid(format!(
        "A level map's heights are no range: {} to {}",
        self.bottom, self.top
      )));
    }

    let supersampling: u32 = LevelMapSupersampling::of_size(self.long_side).resolve(self.supersampling)?;
    let side = |ground: f64| -> u32 { ((f64::from(self.long_side) * ground / longest).round() as u32).max(1) };
    let (width, height): (u32, u32) = (side(ground_width), side(ground_height));

    Ok(LevelMapPlan {
      width,
      height,
      metres_per_pixel: longest / f64::from(self.long_side),
      tiles: width.div_ceil(RENDER_MAP_TILE) * height.div_ceil(RENDER_MAP_TILE),
      supersampling,
    })
  }

  /// Returns the renderer's request for the map.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::plan`].
  pub fn to_capture(self) -> XrfResult<RenderMapCapture> {
    let LevelMapPlan {
      width,
      height,
      supersampling,
      ..
    } = self.plan()?;

    Ok(RenderMapCapture {
      min_x: self.area.min_x,
      // The renderer's `z` runs against the engine's.
      min_z: -self.area.max_z,
      max_x: self.area.max_x,
      max_z: -self.area.min_z,
      bottom: self.bottom,
      top: self.top,
      width,
      height,
      supersampling,
      settle_frames: self.settle_frames,
      is_grassed: self.is_grassed,
    })
  }
}
