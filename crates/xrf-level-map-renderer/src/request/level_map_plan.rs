use serde::Serialize;

use crate::picture::{LevelMapFormat, LevelMapPicture};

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

impl LevelMapPlan {
  /// Returns the plan with the size and scale of the map's file in `format`, as a DDS has its sides rounded to whole
  /// blocks.
  #[must_use]
  pub fn with_format(self, format: LevelMapFormat) -> Self {
    let long_side: u32 = self.width.max(self.height);
    let (width, height): (u32, u32) = LevelMapPicture::get_size((self.width, self.height), format, long_side);

    Self {
      width,
      height,
      metres_per_pixel: self.metres_per_pixel * f64::from(long_side) / f64::from(width.max(height)),
      ..self
    }
  }
}
