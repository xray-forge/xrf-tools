use serde::{Deserialize, Serialize};

/// A sheet's size in whole cells, as a person grows or shrinks its grid.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSheetSize {
  pub columns: u32,
  pub rows: u32,
}

impl EquipmentSheetSize {
  /// The whole cells of a picture `width` by `height` pixels whose cells span `density`.
  pub fn of_pixels(width: u32, height: u32, density: u32) -> Self {
    Self {
      columns: width / density.max(1),
      rows: height / density.max(1),
    }
  }

  /// The pixel width of a picture of this size whose cells span `density`, made of one `read` pixels wide: its own where
  /// it has as many whole cells across, so a sheet keeps the part of a cell it ends in until its grid changes.
  pub fn get_width(&self, density: u32, read: u32) -> u32 {
    Self::fit_side(self.columns, density, read)
  }

  /// As [`Self::get_width`], down.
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
