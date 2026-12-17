use image::{GenericImage, GenericImageView, RgbaImage};
use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_item::{ItemIconSheet, ItemIconSource};
use xrf_math::Rect;
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// The pictures a tree holds of its items, each read from wherever it comes: a texture of its own, or its cells of the
/// inventory sheet, decoded once on first use and kept. Slow work, never for a thread that draws.
pub struct ItemIconPictures {
  search: XraySearch,
  layout: ItemIconSheet,
  /// The decoded sheet once first asked; `Err` holds why it did not decode, so it is tried once.
  sheet: Option<Result<RgbaImage, String>>,
}

impl ItemIconPictures {
  /// The pictures of `search`, whose inventory sheet is laid out as `layout` says.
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

  /// Reads the picture `source` names, as many pixels as it was made with.
  ///
  /// # Errors
  ///
  /// Returns an error when its texture or the sheet does not read or decode, when its cells lie off the sheet, or when
  /// only a model draws it.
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

  /// What the inventory sheet shows in `cells`, transparent wherever they lie off it, and all of it where the tree holds
  /// no sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet does not read or decode.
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

  /// Whether the tree holds an inventory sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub fn has_sheet(&self) -> XrfResult<bool> {
    Ok(self.search.find(ItemIconSheet::locate_texture()?.as_str())?.is_some())
  }

  /// The whole inventory sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not read or decode.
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
