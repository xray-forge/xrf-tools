use serde::Serialize;
use xrf_ltx::Section;

/// How many inventory cells an item takes: units of layout, whatever the pixels of its picture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCells {
  pub columns: u32,
  pub rows: u32,
}

impl ItemCells {
  /// The cells a section takes (`inv_grid_width`, `inv_grid_height`), or `None` for one taking none.
  pub fn read(section: &Section) -> Option<Self> {
    let read_extent = |key: &str| Self::read_number(section, key).filter(|extent| *extent > 0);

    Some(Self {
      columns: read_extent("inv_grid_width")?,
      rows: read_extent("inv_grid_height")?,
    })
  }

  /// A count of cells, or `None` where `key` is missing or no whole number of them.
  pub(crate) fn read_number(section: &Section, key: &str) -> Option<u32> {
    section.get(key)?.trim().parse::<u32>().ok()
  }
}
