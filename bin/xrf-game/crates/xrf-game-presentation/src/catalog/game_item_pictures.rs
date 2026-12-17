use image::RgbaImage;
use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_item::ItemIcon;
use xrf_sprite::ItemIconPictures;

/// Decodes item icons for the overlay. A picture comes at the density asked, or at its source's where that has fewer
/// pixels, so a tree's finer pictures are neither blurred nor left to shimmer on a screen showing fewer. Slow work for
/// a worker thread, never the main one.
pub(crate) struct GameItemPictures {
  pub(crate) pictures: ItemIconPictures,
  /// The most pixels a cell of a picture spans.
  pub(crate) density: u32,
}

impl GameItemPictures {
  /// Decodes `icon`.
  ///
  /// # Errors
  ///
  /// Returns an error where the tree holds no picture of it that decodes.
  pub(crate) fn decode(&mut self, icon: &ItemIcon) -> XrfResult<OverlayImage> {
    let picture: RgbaImage = self.pictures.read(&icon.source)?;
    let (width, height): (u32, u32) = picture.dimensions();

    Ok(
      OverlayImage {
        width,
        height,
        rgba: picture.into_raw(),
      }
      .into_reduced(
        icon.cells.columns.saturating_mul(self.density),
        icon.cells.rows.saturating_mul(self.density),
      ),
    )
  }
}
