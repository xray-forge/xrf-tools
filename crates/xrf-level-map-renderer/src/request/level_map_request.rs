use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::LevelMapArea;
use xrf_renderer_contract::{RENDER_MAP_MOST_PIXELS, RENDER_MAP_TILE, RENDER_MAP_TILE_MARGIN, RenderMapCapture};

use crate::request::{LEVEL_MAP_SUPERSAMPLINGS, LevelMapPlan};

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
  /// Largest texture side that every GPU draws, wgpu's default limit; a supersampled tile must fit in it.
  const MOST_DRAWN: u32 = 8192;

  /// Largest longer side that is supersampled by default; a larger map has too many tiles for it.
  const MOST_SUPERSAMPLED: u32 = 4096;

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

    if self.long_side == 0 || self.long_side > RENDER_MAP_MOST_PIXELS {
      return Err(XrfError::invalid(format!(
        "A level map's longer side is 1 to {RENDER_MAP_MOST_PIXELS} pixels, not {}",
        self.long_side
      )));
    }

    let supersamplings: Vec<u32> = self.list_supersamplings();
    let supersampling: u32 = self.get_supersampling();

    if !supersamplings.contains(&supersampling) {
      return Err(XrfError::invalid(format!(
        "A level map of {} pixels is supersampled one of {supersamplings:?} times, not {supersampling}",
        self.long_side
      )));
    }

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
      min_z: self.area.min_z,
      max_x: self.area.max_x,
      max_z: self.area.max_z,
      bottom: self.bottom,
      top: self.top,
      width,
      height,
      supersampling,
      settle_frames: self.settle_frames,
      is_grassed: self.is_grassed,
    })
  }

  /// Returns the supersampling factor of a tile on each side: the request's, or the default of its size.
  pub fn get_supersampling(&self) -> u32 {
    self
      .supersampling
      .unwrap_or(if self.long_side > Self::MOST_SUPERSAMPLED { 1 } else { 2 })
  }

  /// Lists the supersampling factors that every GPU can draw at the request's size, lowest first.
  ///
  /// They depend on the size alone, so a request without an area or heights has them too.
  pub fn list_supersamplings(&self) -> Vec<u32> {
    LEVEL_MAP_SUPERSAMPLINGS
      .into_iter()
      .filter(|factor| self.is_drawable(*factor))
      .collect()
  }

  /// Returns whether every GPU can draw the largest tile, with its margin, `factor` times over.
  fn is_drawable(&self, factor: u32) -> bool {
    (self.long_side.min(RENDER_MAP_TILE) + 2 * RENDER_MAP_TILE_MARGIN) * factor <= Self::MOST_DRAWN
  }
}
