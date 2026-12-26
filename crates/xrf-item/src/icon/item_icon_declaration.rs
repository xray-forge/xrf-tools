use xrf_ltx::Section;
use xrf_math::Rect;

use crate::icon::{ItemIconRender, ItemIconSheet};

/// Sources an item declares for its picture, in its config section or in a game's own data.
#[derive(Clone, Copy, Debug)]
pub struct ItemIconDeclaration<'a> {
  /// Texture reference of the item's own picture; an empty one counts as none.
  pub texture: Option<&'a str>,
  /// Cells of the picture on the inventory sheet.
  pub sheet: Option<Rect<u32>>,
  pub render: &'a ItemIconRender,
}

impl<'a> ItemIconDeclaration<'a> {
  /// Reads the declaration of `section`, given the `render` read from it.
  pub(crate) fn read(section: &'a Section, render: &'a ItemIconRender) -> Self {
    Self {
      texture: section.get("inv_icon"),
      sheet: ItemIconSheet::read_cells(section),
      render,
    }
  }
}
