use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_image::{GenericImage, GenericImageView, RgbaImage};
use xrf_item::{ItemIconSheet, ItemIconSource};
use xrf_math::Rect;
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// Pictures a tree holds of its items, each read from its own texture or from its cells of the inventory sheet.
///
/// The sheet is decoded once, on first use. Reads are slow, so keep them off a thread that draws.
pub struct ItemIconPictures {
  search: XraySearch,
  layout: ItemIconSheet,
  /// Decoded sheet after its first use; `Err` holds the reason it did not decode, so it is tried only once.
  sheet: Option<Result<RgbaImage, String>>,
}

impl ItemIconPictures {
  /// Creates the pictures of `search`, whose inventory sheet is laid out by `layout`.
  pub fn new(search: XraySearch, layout: ItemIconSheet) -> Self {
    Self {
      search,
      layout,
      sheet: None,
    }
  }

  pub fn get_layout(&self) -> ItemIconSheet {
    self.layout
  }

  /// Reads the picture `source` names, at its stored size.
  ///
  /// # Errors
  ///
  /// Returns an error when its texture or the sheet cannot be read or decoded, its cells lie off the sheet, or only a
  /// model draws it.
  pub fn read(&mut self, source: &ItemIconSource) -> XrfResult<RgbaImage> {
    match source {
      ItemIconSource::File { texture } | ItemIconSource::Rendered { texture } => Self::decode(&self.search, texture),
      ItemIconSource::Sheet { cells } => {
        let rect: Rect<u32> = self.layout.get_pixels(cells);
        let sheet: &RgbaImage = self.read_sheet()?;

        if !rect.is_within(sheet.width(), sheet.height()) {
          return Err(XrfError::invalid(format!(
            "{cells:?} of the inventory sheet lies off it"
          )));
        }

        Ok(sheet.view(rect.x, rect.y, rect.width, rect.height).to_image())
      }
      ItemIconSource::Model => Err(XrfError::not_found("The tree holds no picture of it, only its model's")),
    }
  }

  /// Reads what the inventory sheet shows in `cells`, transparent wherever they lie off it or the tree holds no sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet cannot be read or decoded.
  pub fn read_slot(&mut self, cells: &Rect<u32>) -> XrfResult<RgbaImage> {
    let rect: Rect<u32> = self.layout.get_pixels(cells);
    let mut slot: RgbaImage = RgbaImage::new(rect.width, rect.height);

    if !self.has_sheet()? {
      return Ok(slot);
    }

    let sheet: &RgbaImage = self.read_sheet()?;

    if let Some(held) = rect.intersect(&Rect::new(0, 0, sheet.width(), sheet.height())) {
      slot
        .copy_from(&*sheet.view(held.x, held.y, held.width, held.height), 0, 0)
        .map_invalid_err()?;
    }

    Ok(slot)
  }

  /// Returns whether the tree holds an inventory sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn has_sheet(&self) -> XrfResult<bool> {
    Ok(self.search.find(ItemIconSheet::locate_texture()?.as_str())?.is_some())
  }

  /// Returns the whole inventory sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be read or decoded.
  pub fn read_sheet(&mut self) -> XrfResult<&RgbaImage> {
    let search: &XraySearch = &self.search;

    self
      .sheet
      .get_or_insert_with(|| {
        ItemIconSheet::locate_texture()
          .and_then(|texture| Self::decode(search, &texture))
          .inspect(|sheet| log::info!("Inventory sheet, {}x{}", sheet.width(), sheet.height()))
          .map_err(|error| error.to_string())
      })
      .as_ref()
      .map_err(|error| XrfError::invalid(error.clone()))
  }

  fn decode(search: &XraySearch, texture: &XrayLogicalPath) -> XrfResult<RgbaImage> {
    DdsFile::read_from_vec(search.read(texture.as_str())?)?.decode_rgba(0)
  }
}
