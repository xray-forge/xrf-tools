use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RENDER_MAP_MOST_PIXELS, RENDER_MAP_TILE, RENDER_MAP_TILE_MARGIN};

use crate::request::LEVEL_MAP_SUPERSAMPLINGS;

/// Supersampling that a level map can have: how many times each side of a tile is drawn larger and then reduced. It
/// depends on the map's size alone, so a host can refuse a size before it opens a level.
#[derive(Clone, Copy, Debug)]
pub struct LevelMapSupersampling {
  /// Pixels of the map's longer side.
  long_side: u32,
}

impl LevelMapSupersampling {
  /// Largest texture side that every GPU draws, wgpu's default limit; a supersampled tile must fit in it.
  const MOST_DRAWN: u32 = 8192;

  /// Largest longer side that is supersampled by default; a larger map has too many tiles for it.
  const MOST_SUPERSAMPLED: u32 = 4096;

  /// Returns what a map of `long_side` pixels can have.
  pub fn of_size(long_side: u32) -> Self {
    Self { long_side }
  }

  /// Returns the factor of a map for which none is asked.
  pub fn get_default(self) -> u32 {
    if self.long_side > Self::MOST_SUPERSAMPLED { 1 } else { 2 }
  }

  /// Lists the factors by which every GPU can draw the map's largest tile with its margin, lowest first.
  pub fn list(self) -> Vec<u32> {
    LEVEL_MAP_SUPERSAMPLINGS
      .into_iter()
      .filter(|factor| (self.long_side.min(RENDER_MAP_TILE) + 2 * RENDER_MAP_TILE_MARGIN) * factor <= Self::MOST_DRAWN)
      .collect()
  }

  /// Returns the factor of the map: the one `asked` for, or the default.
  ///
  /// # Errors
  ///
  /// Returns an error when the size or the factor is past its limit.
  pub fn resolve(self, asked: Option<u32>) -> XrfResult<u32> {
    let long_side: u32 = self.long_side;

    if long_side == 0 || long_side > RENDER_MAP_MOST_PIXELS {
      return Err(XrfError::invalid(format!(
        "A level map's longer side is 1 to {RENDER_MAP_MOST_PIXELS} pixels, not {long_side}"
      )));
    }

    let drawable: Vec<u32> = self.list();
    let supersampling: u32 = asked.unwrap_or(self.get_default());

    if !drawable.contains(&supersampling) {
      return Err(XrfError::invalid(format!(
        "A level map of {long_side} pixels is supersampled one of {drawable:?} times, not {supersampling}"
      )));
    }

    Ok(supersampling)
  }
}
