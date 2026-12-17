use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_item::{ItemIcon, ItemIconSheet, ItemIconSource};
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// Decodes item icons' pixels from wherever each comes: a texture of its own, or its cells of the tree's inventory
/// sheet, decoded once on first use and kept. Slow work for a worker thread, never the main one. A picture comes at the
/// density asked, or at its source's where that has fewer pixels, so a tree's finer pictures are neither blurred nor
/// left to shimmer on a screen showing fewer.
pub(crate) struct GameItemPictures {
  search: XraySearch,
  sheet: ItemIconSheet,
  /// The most pixels a cell of a picture spans.
  density: u32,
  /// The decoded sheet once first asked; `Err` holds why it did not decode, so it is tried once.
  decoded_sheet: Option<Result<OverlayImage, String>>,
}

impl GameItemPictures {
  /// The pictures of `search`, whose inventory sheet is laid out as `sheet` says, of at most `density` pixels a cell.
  pub(crate) fn new(search: XraySearch, sheet: ItemIconSheet, density: u32) -> Self {
    Self {
      search,
      sheet,
      density,
      decoded_sheet: None,
    }
  }

  /// Decodes `icon`.
  ///
  /// # Errors
  ///
  /// Returns an error when its texture or the sheet does not read or decode, or its cells lie off the sheet.
  pub(crate) fn decode(&mut self, icon: &ItemIcon) -> XrfResult<OverlayImage> {
    let sheet: ItemIconSheet = self.sheet;
    let image: OverlayImage = match &icon.source {
      ItemIconSource::File { texture } | ItemIconSource::Rendered { texture } => {
        Self::decode_texture(&self.search, texture)?
      }
      ItemIconSource::Sheet { cells } => self
        .decode_sheet()?
        .crop(&sheet.get_pixels(cells))
        .ok_or_else(|| XrfError::invalid(format!("{cells:?} of the inventory sheet lies off it")))?,
      ItemIconSource::Model => return Err(XrfError::not_found("The tree holds no picture of it, only its model's")),
    };

    Ok(image.into_reduced(
      icon.cells.columns.saturating_mul(self.density),
      icon.cells.rows.saturating_mul(self.density),
    ))
  }

  fn decode_sheet(&mut self) -> XrfResult<&OverlayImage> {
    let search: &XraySearch = &self.search;

    self
      .decoded_sheet
      .get_or_insert_with(|| {
        ItemIconSheet::locate_texture()
          .and_then(|texture| Self::decode_texture(search, &texture))
          .inspect(|sheet| log::info!("Inventory sheet, {}x{}", sheet.width, sheet.height))
          .map_err(|error| error.to_string())
      })
      .as_ref()
      .map_err(|error| XrfError::invalid(error.clone()))
  }

  fn decode_texture(search: &XraySearch, texture: &XrayLogicalPath) -> XrfResult<OverlayImage> {
    let image = DdsFile::read_from_vec(search.read(texture.as_str())?)?.decode_rgba(0)?;
    let (width, height): (u32, u32) = image.dimensions();

    Ok(OverlayImage {
      width,
      height,
      rgba: image.into_raw(),
    })
  }
}
