use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_game_overlay::OverlayImage;
use xrf_vfs::XraySearch;

use crate::catalog::game_item_picture::GameItemPicture;

/// Cuts item pictures' pixels out of the tree's equipment sheet, decoded once on first use and kept: slow work for a
/// worker thread, never the main one. Pixels a cell spans are this reader's alone (`cell`), so a sheet with more of
/// them yields sharper pictures of the same cells. No tree declares its sheet's yet, so every sheet is read at the
/// vanilla's: a finer one cuts the wrong rectangles until one does.
pub(crate) struct GameItemPictures {
  search: XraySearch,
  /// Pixels a grid cell spans on the sheet.
  cell: u32,
  /// The decoded sheet once first asked; `Err` holds why it did not decode, so it is tried once.
  sheet: Option<Result<OverlayImage, String>>,
}

impl GameItemPictures {
  /// The sheet every picture is cut from, under the tree's textures.
  pub(crate) const SHEET: &'static str = "textures\\ui\\ui_icon_equipment.dds";

  /// Pixels a grid cell spans on the vanilla sheet (`INV_GRID_WIDTH`).
  pub(crate) const VANILLA_CELL: u32 = 50;

  /// The pictures of the sheet in `search`, at the vanilla sheet's resolution.
  pub(crate) fn new(search: XraySearch) -> Self {
    Self {
      search,
      cell: Self::VANILLA_CELL,
      sheet: None,
    }
  }

  /// Cuts `picture`'s pixels out of the sheet at the sheet's own resolution.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet does not read or decode, or the picture's cells lie off it.
  pub(crate) fn decode(&mut self, picture: &GameItemPicture) -> XrfResult<OverlayImage> {
    let search: &XraySearch = &self.search;
    let sheet: &OverlayImage = self
      .sheet
      .get_or_insert_with(|| Self::decode_sheet(search).map_err(|error| error.to_string()))
      .as_ref()
      .map_err(|error| XrfError::invalid(error.clone()))?;

    Self::cut(sheet, self.cell, picture).ok_or_else(|| {
      XrfError::invalid(format!(
        "cells {}, {} to {}, {} lie off the sheet {}",
        picture.x,
        picture.y,
        picture.x.saturating_add(picture.width),
        picture.y.saturating_add(picture.height),
        Self::SHEET
      ))
    })
  }

  /// Copies `picture`'s cells, `cell` pixels each, out of `sheet`; `None` where they do not lie wholly on it.
  pub(crate) fn cut(sheet: &OverlayImage, cell: u32, picture: &GameItemPicture) -> Option<OverlayImage> {
    let x: u32 = picture.x.checked_mul(cell)?;
    let y: u32 = picture.y.checked_mul(cell)?;
    let width: u32 = picture.width.checked_mul(cell)?;
    let height: u32 = picture.height.checked_mul(cell)?;

    if x.checked_add(width)? > sheet.width || y.checked_add(height)? > sheet.height {
      return None;
    }

    let stride: usize = sheet.width as usize * 4;
    let row: usize = width as usize * 4;
    let mut rgba: Vec<u8> = Vec::with_capacity(row * height as usize);

    for line in y..y + height {
      let start: usize = line as usize * stride + x as usize * 4;

      rgba.extend_from_slice(sheet.rgba.get(start..start + row)?);
    }

    Some(OverlayImage { width, height, rgba })
  }

  fn decode_sheet(search: &XraySearch) -> XrfResult<OverlayImage> {
    let image = DdsFile::read_from_vec(search.read(Self::SHEET)?)?.decode_rgba(0)?;
    let (width, height): (u32, u32) = image.dimensions();

    log::info!("Equipment sheet '{}', {width}x{height}", Self::SHEET);

    Ok(OverlayImage {
      width,
      height,
      rgba: image.into_raw(),
    })
  }
}
