use xrf_ltx::Section;
use xrf_math::Rect;

use crate::icon::{ItemIconRender, ItemIconSheet};

/// What is said of where an item's picture comes from, by its config section or a game's own data.
#[derive(Clone, Copy, Debug)]
pub struct ItemIconDeclaration<'a> {
  /// The texture that is its picture whole, as a texture reference; an empty one is none.
  pub texture: Option<&'a str>,
  /// Its cells on the inventory sheet.
  pub sheet: Option<Rect<u32>>,
  pub render: &'a ItemIconRender,
}

impl<'a> ItemIconDeclaration<'a> {
  /// What `section` says, `render` read from it.
  pub(crate) fn read(section: &'a Section, render: &'a ItemIconRender) -> Self {
    Self {
      texture: section.get("inv_icon"),
      sheet: ItemIconSheet::read_cells(section),
      render,
    }
  }
}
