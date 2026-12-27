use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxSectionRead};
use xrf_math::Rect;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::icon::ItemCells;

/// Texture reference of the inventory icon sheet, hardcoded in the engine's `UIInventoryUtilities.cpp`.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const INVENTORY_ICON_SHEET_REFERENCE: &str = "ui\\ui_icon_equipment";

/// Pixels per sheet cell in X-Ray engines (`INV_GRID_WIDTH`), which support no other size.
///
/// It is not a multiple of four, so icon boundaries do not align with the 4x4 blocks of a BC compressed sheet.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const VANILLA_ICON_CELL_SIZE: u32 = 50;

/// System config section with the inventory layout.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const INVENTORY_SECTION: &str = "inventory";

/// Field of [`INVENTORY_SECTION`] with the pixels per sheet cell; [`VANILLA_ICON_CELL_SIZE`] when absent.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const ICON_CELL_SIZE_FIELD: &str = "icon_cell_size";

/// Layout of a tree's inventory sheet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemIconSheet {
  /// Pixels per cell.
  pub cell_size: u32,
}

impl Default for ItemIconSheet {
  fn default() -> Self {
    Self {
      cell_size: VANILLA_ICON_CELL_SIZE,
    }
  }
}

impl ItemIconSheet {
  /// Field with the column of an icon's first cell.
  pub const COLUMN_FIELD: &'static str = "inv_grid_x";

  /// Field with the row of an icon's first cell.
  pub const ROW_FIELD: &'static str = "inv_grid_y";

  /// Reads the sheet cells of a section's icon (`inv_grid_*`); `None` when any of the four fields is missing or
  /// invalid.
  pub fn read_cells(section: &impl LtxSectionRead) -> Option<Rect<u32>> {
    let cells: ItemCells = ItemCells::read(section)?;

    Some(Rect::new(
      ItemCells::read_number(section, Self::COLUMN_FIELD)?,
      ItemCells::read_number(section, Self::ROW_FIELD)?,
      cells.columns,
      cells.rows,
    ))
  }

  /// Returns the logical path of the sheet's texture.
  ///
  /// # Errors
  ///
  /// Never fails in practice, since the sheet's reference makes a valid path.
  pub fn locate_texture() -> XrfResult<XrayLogicalPath> {
    XrayAssetType::Dds
      .get_rules()
      .ok_or_else(|| XrfError::invalid("textures have no home"))?
      .locate(INVENTORY_ICON_SHEET_REFERENCE)
  }

  /// Returns the pixels that `cells` cover on this sheet.
  pub const fn get_pixels(&self, cells: &Rect<u32>) -> Rect<u32> {
    cells.scaled(self.cell_size)
  }

  /// Reads the layout from a resolved `ltx`, the vanilla one when it declares none.
  ///
  /// # Errors
  ///
  /// Returns an error when the cell size is not a whole number of pixels from 1.
  pub fn read(ltx: &Ltx) -> XrfResult<Self> {
    let Some(text) = ltx
      .section(INVENTORY_SECTION)
      .and_then(|section| section.get(ICON_CELL_SIZE_FIELD))
    else {
      return Ok(Self::default());
    };

    text
      .trim()
      .parse::<u32>()
      .ok()
      .filter(|cell_size| *cell_size > 0)
      .map(|cell_size| Self { cell_size })
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "'{text}' is no size of an icon cell: give [{INVENTORY_SECTION}] {ICON_CELL_SIZE_FIELD} a whole number of pixels \
           from 1"
        ))
      })
  }
}
