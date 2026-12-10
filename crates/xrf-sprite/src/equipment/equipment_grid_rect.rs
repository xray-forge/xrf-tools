use xrf_ltx::Section;

use crate::equipment::{
  LTX_FIELD_INV_GRID_HEIGHT, LTX_FIELD_INV_GRID_WIDTH, LTX_FIELD_INV_GRID_X, LTX_FIELD_INV_GRID_Y,
};

/// Where a section sits on the inventory grid, in cells rather than pixels.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) struct EquipmentGridRect {
  pub(crate) x: u32,
  pub(crate) y: u32,
  pub(crate) w: u32,
  pub(crate) h: u32,
}

impl EquipmentGridRect {
  /// The slot a section places itself in, or `None` when it places itself nowhere usable.
  pub(crate) fn new_optional_from_section(section: &Section) -> Option<Self> {
    Some(Self {
      x: Self::read_cells(section, LTX_FIELD_INV_GRID_X)?,
      y: Self::read_cells(section, LTX_FIELD_INV_GRID_Y)?,
      w: Self::read_extent(section, LTX_FIELD_INV_GRID_WIDTH)?,
      h: Self::read_extent(section, LTX_FIELD_INV_GRID_HEIGHT)?,
    })
  }

  /// The cells this rectangle and another both cover, or `None` where they share none.
  pub(crate) fn intersect(&self, other: &Self) -> Option<Self> {
    let x: u32 = self.x.max(other.x);
    let y: u32 = self.y.max(other.y);
    let right: u32 = self.x.saturating_add(self.w).min(other.x.saturating_add(other.w));
    let bottom: u32 = self.get_bottom().min(other.get_bottom());

    (x < right && y < bottom).then(|| Self {
      x,
      y,
      w: right - x,
      h: bottom - y,
    })
  }

  /// The row after its last one, saturating as a config may declare any.
  pub(crate) fn get_bottom(&self) -> u32 {
    self.y.saturating_add(self.h)
  }

  /// A coordinate in cells, or `None` when the field is absent or is not a whole number of them.
  fn read_cells(section: &Section, field: &str) -> Option<u32> {
    section.get(field)?.parse::<u32>().ok()
  }

  /// An extent in cells, which must cover at least one.
  fn read_extent(section: &Section, field: &str) -> Option<u32> {
    Self::read_cells(section, field).filter(|extent| *extent > 0)
  }
}
