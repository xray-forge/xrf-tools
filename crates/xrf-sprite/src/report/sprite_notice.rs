use std::path::PathBuf;

use xrf_texture::ImageFileReshape;

use crate::report::SpriteListener;

/// Something a sprite run skipped or noticed without failing.
///
/// A run hands notices to its listener in the order met, and a run over many sheets once all are done.
/// [`crate::SpriteRunPrinter`] renders them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpriteNotice {
  /// Equipment icon that could not be read, left out of the sheet.
  IconUnreadable {
    path: PathBuf,
    section: String,
    reason: String,
  },
  /// Two sections claim one slot with different icons, and the one packed last wins; `x` and `y` are its cell.
  SlotConflict {
    x: u32,
    y: u32,
    previous: String,
    section: String,
  },
  /// Slots of items not marked with `$inventory_icon = true` left empty on a new sheet.
  UnmarkedSlotsEmpty { count: u32 },
  /// Equipment icon whose slot lies outside the sheet it is cut from, not written.
  IconOutsideSheet { section: String },
  /// Described sprite that could not be read, left out of the named sheet.
  SpriteUnreadable {
    path: PathBuf,
    sheet: String,
    reason: String,
  },
  /// Described sprite reaching past the sheet it is cut from, not written.
  SpriteOutsideSheet {
    id: String,
    max_x: u32,
    max_y: u32,
    width: u32,
    height: u32,
    sheet: PathBuf,
  },
  /// Described sheet that could not be read, skipped.
  SheetUnreadable { path: PathBuf, reason: String },
  /// Described sheet without a readable sprite, left as it is rather than written blank.
  SheetWithoutSprites { name: String },
  /// Sheet written over one of another shape, or over one that could not be read; the fields give the new shape.
  SheetReshaped {
    path: PathBuf,
    width: u32,
    height: u32,
    mipmap_levels: u32,
    replaced: ImageFileReshape,
  },
  /// Description file that is not valid XML, read as describing nothing.
  DescriptionUnparsable { path: PathBuf, reason: String },
  /// Description whose root is not the `<w>` element, read as describing nothing.
  DescriptionWithoutWindow { path: PathBuf },
  /// `<file>` node without a name, skipped.
  FileWithoutName,
  /// `<file>` node without a usable texture, skipped.
  FileWithoutTextures { name: String, path: PathBuf },
  /// `<texture>` node with a missing attribute or a place that is not in whole pixels, skipped; the fields give the
  /// attributes it has.
  TextureNodeIncomplete {
    id: Option<String>,
    attributes: Vec<(String, String)>,
  },
}

impl SpriteNotice {
  /// Passes the notice to the listener, if there is one.
  pub(crate) fn hand_to(&self, listener: Option<&SpriteListener>) {
    if let Some(listener) = listener {
      listener(self);
    }
  }
}
