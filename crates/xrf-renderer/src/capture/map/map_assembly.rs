use xrf_error::{XrfError, XrfResult};
use xrf_image::{RgbaImage, imageops};
use xrf_renderer_contract::RenderCapture;

use crate::capture::capture_reducer::CaptureReducer;
use crate::capture::map::map_tile::MapTile;

/// Level map assembled from its tiles as they are read back, each reduced to map pixels.
pub struct MapAssembly {
  map: RgbaImage,
}

impl MapAssembly {
  /// Creates a transparent map of `width` by `height` pixels.
  pub fn new(width: u32, height: u32) -> Self {
    Self {
      map: RgbaImage::new(width, height),
    }
  }

  /// Reduces a drawn tile and copies it into the map.
  ///
  /// # Errors
  ///
  /// Returns an error when `drawn` does not have the tile's drawn size.
  pub fn place(&mut self, tile: &MapTile, drawn: RenderCapture) -> XrfResult {
    let (width, height): (u32, u32) = tile.get_drawn_size();

    if (drawn.width, drawn.height) != (width, height) {
      return Err(XrfError::invalid(format!(
        "A map tile came back {} by {} pixels, not the {width} by {height} it was drawn at",
        drawn.width, drawn.height
      )));
    }

    let drawn: RgbaImage = RgbaImage::from_raw(width, height, drawn.pixels)
      .ok_or_else(|| XrfError::invalid(format!("A map tile's pixels do not fill {width} by {height}")))?;
    let margin: u32 = tile.margin;
    let reduced: RgbaImage = if tile.supersampling > 1 {
      CaptureReducer::reduce(&drawn, tile.supersampling)
    } else {
      drawn
    };
    let kept: RgbaImage =
      imageops::crop_imm(&reduced, margin, margin, tile.placed.width, tile.placed.height).to_image();

    imageops::replace(&mut self.map, &kept, i64::from(tile.placed.x), i64::from(tile.placed.y));

    Ok(())
  }

  /// Returns the assembled map.
  pub fn finish(self) -> RgbaImage {
    self.map
  }
}
