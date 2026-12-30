use xrf_error::XrfResult;
use xrf_game_overlay::OverlayImage;
use xrf_image::RgbaImage;
use xrf_item::ItemIcon;
use xrf_sprite::ItemIconPictures;

/// Decodes item icons for the overlay, reduced to the requested density but never enlarged.
///
/// It belongs on a worker thread, since decoding is slow.
pub(crate) struct GameItemPictures {
  pub(crate) pictures: ItemIconPictures,
  /// Highest number of pixels per cell of a picture.
  pub(crate) density: u32,
}

impl GameItemPictures {
  /// Decodes `icon`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree holds no picture of the icon that decodes.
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
