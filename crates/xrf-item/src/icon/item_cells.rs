use serde::Serialize;
use xrf_ltx::LtxSectionRead;

/// Size of an item's icon in inventory cells, which are layout units rather than pixels.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCells {
  pub columns: u32,
  pub rows: u32,
}

impl ItemCells {
  /// Reads the size from `inv_grid_width` and `inv_grid_height`; `None` when either is missing or zero.
  pub fn read(section: &impl LtxSectionRead) -> Option<Self> {
    let read_extent = |key: &str| Self::read_number(section, key).filter(|extent| *extent > 0);

    Some(Self {
      columns: read_extent("inv_grid_width")?,
      rows: read_extent("inv_grid_height")?,
    })
  }

  /// Reads a count of cells; `None` when `key` is missing or not a whole number.
  pub(crate) fn read_number(section: &impl LtxSectionRead, key: &str) -> Option<u32> {
    section.get(key)?.trim().parse::<u32>().ok()
  }
}
