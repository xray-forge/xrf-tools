use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, Section};
use xrf_math::Rect;
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::icon::ItemCells;

/// The sheet the engine binds every inventory icon from, hardcoded in `UIInventoryUtilities.cpp`.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const INVENTORY_ICON_SHEET_REFERENCE: &str = "ui\\ui_icon_equipment";

/// Pixels a cell spans on the sheet of every X-Ray game (`INV_GRID_WIDTH`), whose engines read no other.
///
/// It is no multiple of four, so icon boundaries do not align with the 4x4 blocks of a BC compressed sheet.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const VANILLA_ICON_CELL_SIZE: u32 = 50;

/// The system config's section saying how the inventory is laid out.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const INVENTORY_SECTION: &str = "inventory";

/// Its field giving the pixels a cell spans on the sheet, [`VANILLA_ICON_CELL_SIZE`] where it is absent.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const ICON_CELL_SIZE_FIELD: &str = "icon_cell_size";

/// How a tree's inventory sheet is laid out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemIconSheet {
  /// Pixels a cell spans on it.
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
  /// The field giving the column of the first cell a section's icon lies on.
  pub const COLUMN_FIELD: &'static str = "inv_grid_x";

  /// The field giving its row.
  pub const ROW_FIELD: &'static str = "inv_grid_y";

  /// The cells of a sheet a section's icon lies on (`inv_grid_*`), or `None` for a section placing none.
  pub fn read_cells(section: &Section) -> Option<Rect<u32>> {
    let cells: ItemCells = ItemCells::read(section)?;

    Some(Rect::new(
      ItemCells::read_number(section, Self::COLUMN_FIELD)?,
      ItemCells::read_number(section, Self::ROW_FIELD)?,
      cells.columns,
      cells.rows,
    ))
  }

  /// The texture every sheet is, whatever its layout.
  ///
  /// # Errors
  ///
  /// Never in practice: the sheet's own reference makes a valid path.
  pub fn locate_texture() -> XrfResult<XrayLogicalPath> {
    XrayAssetType::Dds
      .get_rules()
      .ok_or_else(|| XrfError::invalid("textures have no home"))?
      .locate(INVENTORY_ICON_SHEET_REFERENCE)
  }

  /// The pixels `cells` of this sheet span.
  pub const fn get_pixels(&self, cells: &Rect<u32>) -> Rect<u32> {
    cells.scaled(self.cell_size)
  }

  /// Reads the layout a resolved `ltx` declares, the vanilla one where it declares none.
  ///
  /// # Errors
  ///
  /// Returns an error when the cell declared is no whole number of pixels, as no icon could then be told from another.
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
