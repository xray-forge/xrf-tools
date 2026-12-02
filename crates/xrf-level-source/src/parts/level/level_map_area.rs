use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};

/// Ground a level map covers in engine space: minimum and maximum `x` and `z`, as `bound_rect` sets them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMapArea {
  /// Minimum `x`.
  pub min_x: f32,
  pub min_z: f32,
  /// Maximum `x`.
  pub max_x: f32,
  pub max_z: f32,
}

impl LevelMapArea {
  /// Refuses an empty area, which cannot place points on a map.
  ///
  /// # Errors
  ///
  /// Returns an error naming the corners when a minimum is not below its maximum.
  pub fn require_ground(&self) -> XrfResult<()> {
    let Self {
      min_x,
      min_z,
      max_x,
      max_z,
    } = *self;

    if min_x < max_x && min_z < max_z {
      Ok(())
    } else {
      Err(XrfError::new_invalid_error(format!(
        "A level map's area spans no ground: {min_x}, {min_z}, {max_x}, {max_z}"
      )))
    }
  }
}
