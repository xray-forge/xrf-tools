use serde::{Deserialize, Serialize};

/// Size of a sheet in whole cells.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetSize {
  pub columns: u32,
  pub rows: u32,
}

impl EquipmentSheetSize {
  /// Returns the whole cells in a picture of `width` by `height` pixels whose cells span `density`.
  pub fn of_pixels(width: u32, height: u32, density: u32) -> Self {
    Self {
      columns: width / density.max(1),
      rows: height / density.max(1),
    }
  }

  /// Returns the width in pixels of a sheet of this size, made from one `read` pixels wide, whose cells span `density`.
  ///
  /// It is `read` when that has the same number of whole cells, so a sheet keeps its partial last cell until its grid
  /// changes.
  pub fn get_width(&self, density: u32, read: u32) -> u32 {
    Self::fit_side(self.columns, density, read)
  }

  /// Returns the height in pixels, by the rule of [`Self::get_width`].
  pub fn get_height(&self, density: u32, read: u32) -> u32 {
    Self::fit_side(self.rows, density, read)
  }

  fn fit_side(cells: u32, density: u32, read: u32) -> u32 {
    if read / density.max(1) == cells {
      read
    } else {
      cells * density
    }
  }
}
