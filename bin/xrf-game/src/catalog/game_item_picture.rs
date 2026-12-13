use xrf_game_config::ConfigReader;

/// An item's picture as a rectangle of inventory grid cells on the equipment sheet: its top left cell (`inv_grid_x`,
/// `inv_grid_y`) and how many it spans (`inv_grid_width`, `inv_grid_height`). Cells are layout units, not pixels: a
/// screen sizes a picture by its cells at whatever scale it lays out, and how many pixels a cell spans is a property
/// of the sheet alone (`GameItemPictures`), so a sheet of higher resolution needs that one number, never an item
/// changed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameItemPicture {
  pub(crate) x: u32,
  pub(crate) y: u32,
  /// Cells across.
  pub(crate) width: u32,
  /// Cells down.
  pub(crate) height: u32,
}

impl GameItemPicture {
  /// The picture `section` declares; `None` for one spanning no cell (OpenXRay's "fake item") or placed nowhere.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    let width: u32 = section.read::<u32>("inv_grid_width").filter(|cells| *cells > 0)?;
    let height: u32 = section.read::<u32>("inv_grid_height").filter(|cells| *cells > 0)?;

    Some(Self {
      x: section.read::<u32>("inv_grid_x")?,
      y: section.read::<u32>("inv_grid_y")?,
      width,
      height,
    })
  }
}
