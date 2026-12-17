use std::path::Path;

use image::{GenericImage, GenericImageView, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_item::{Item, ItemIconSheet, ItemIconSource};
use xrf_job::{JobHandle, JobScope};
use xrf_math::Rect;
use xrf_texture::{ImageAlpha, ImageFit};
use xrf_vfs::XrayLogicalPath;

use crate::composition::{
  EquipmentSheet, EquipmentSheetPicture, EquipmentSheetSlot, ItemIconPictures, SheetSlotContent, ShownPictureSource,
  SlotChoice, SlotKeptReason,
};
use crate::job_phases::SPRITE_PHASE_COMPOSE_EQUIPMENT;
use crate::sheet::SpriteSheet;

/// Composes an inventory sheet from the pictures a tree's items are shown by, laid out as its configs say.
///
/// It starts from the sheet the tree holds, so a slot nothing better is had for, and whatever no item claims, keeps
/// what it showed.
pub struct EquipmentSheetComposer {
  /// The pictures the tree holds.
  pub pictures: ItemIconPictures,
  /// Pixels a cell of the new sheet spans.
  pub density: u32,
  /// Where progress goes and cancellation comes from.
  pub job: JobHandle,
}

impl EquipmentSheetComposer {
  /// Composes the sheet of `slots`, each showing the item it chooses: its own file, else the picture the tree holds of
  /// its model, else what `draw` makes of the one `find_model` names for it.
  ///
  /// # Errors
  ///
  /// Returns an error when no slot is given, the sheet would be too large, or the one the tree holds does not decode;
  /// an internal error of `draw`, as that is no item's fault; and a cancelled one where the job is stopped between two
  /// slots.
  pub fn compose(
    mut self,
    slots: &[EquipmentSheetSlot<'_>],
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheet> {
    let mut image: RgbaImage = self.start(slots)?;
    let mut pictures: Vec<EquipmentSheetPicture> = Vec::with_capacity(slots.len());
    let working: JobScope = self.job.enter(SPRITE_PHASE_COMPOSE_EQUIPMENT, Some(slots.len() as u64));

    for slot in slots {
      self.job.check_cancelled()?;
      pictures.push(self.fill(&mut image, slot, find_model, draw)?);
      working.advance();
    }

    Ok(EquipmentSheet { image, pictures })
  }

  /// Composes `slots` of `sheet` again, one this made at the same density, for a change reaching no other of its slots.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`], and an error when the sheet has no such slot.
  pub fn recompose(
    mut self,
    mut sheet: EquipmentSheet,
    slots: &[EquipmentSheetSlot<'_>],
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheet> {
    for slot in slots {
      self.job.check_cancelled()?;

      let index: usize = sheet
        .pictures
        .iter()
        .position(|picture| picture.cells == slot.cells)
        .ok_or_else(|| XrfError::invalid(format!("The sheet has no slot of {:?}", slot.cells)))?;

      sheet.pictures[index] = self.fill(&mut sheet.image, slot, find_model, draw)?;
    }

    Ok(sheet)
  }

  /// Puts into `slot` of `image` the picture it shows, or leaves what is there, and answers which.
  fn fill(
    &mut self,
    image: &mut RgbaImage,
    slot: &EquipmentSheetSlot<'_>,
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheetPicture> {
    let rect: Rect<u32> = slot.cells.scaled(self.density);
    let content: SheetSlotContent = match slot.choose(find_model) {
      SlotChoice::Item { item, unlike } => {
        let source: ShownPictureSource = ShownPictureSource::from(&item.icon.source);
        let picture: XrfResult<RgbaImage> = match source {
          ShownPictureSource::File | ShownPictureSource::Rendered => self.pictures.read(&item.icon.source),
          ShownPictureSource::Model => draw(item),
        };

        match picture {
          Ok(picture) => {
            Self::place(image, picture, rect, &item.section)?;

            SheetSlotContent::Shown {
              section: item.section.clone(),
              source,
              unlike: Self::list_sections(&unlike),
            }
          }
          Err(error @ XrfError::Internal { .. }) => return Err(error),
          Err(error) => Self::keep(
            image,
            rect,
            SlotKeptReason::Failed {
              section: item.section.clone(),
              error: error.to_string(),
            },
          ),
        }
      }
      SlotChoice::Disputed => Self::keep(image, rect, SlotKeptReason::Disputed),
      SlotChoice::Unpictured => Self::keep(image, rect, SlotKeptReason::Unpictured),
    };

    Ok(EquipmentSheetPicture {
      cells: slot.cells,
      sections: Self::list_sections(&slot.items),
      content,
    })
  }

  /// What a slot left as it was holds: `rect` of the image as it stands.
  fn keep(image: &RgbaImage, rect: Rect<u32>, reason: SlotKeptReason) -> SheetSlotContent {
    SheetSlotContent::Kept {
      reason,
      is_blank: image
        .view(rect.x, rect.y, rect.width, rect.height)
        .pixels()
        .all(|(_, _, pixel)| pixel[3] == 0),
    }
  }

  fn list_sections(items: &[&Item]) -> Vec<String> {
    items.iter().map(|item| item.section.clone()).collect()
  }

  /// The sheet the tree holds on a canvas holding every one of `slots` too; nothing on it where the tree has none.
  fn start(&mut self, slots: &[EquipmentSheetSlot<'_>]) -> XrfResult<RgbaImage> {
    let density: u32 = self.density;
    let layout: ItemIconSheet = self.pictures.get_layout();
    let mut rects: Vec<Rect<u32>> = slots.iter().map(|slot| slot.cells.scaled(density)).collect();

    if !self.pictures.has_sheet()? {
      return SpriteSheet::create(rects);
    }

    let held: &RgbaImage = self.pictures.read_sheet()?;
    let scale = |side: u32| side.saturating_mul(density).div_ceil(layout.cell_size);
    let whole: Rect<u32> = Rect::new(0, 0, scale(held.width()), scale(held.height()));

    rects.push(whole);

    let mut image: RgbaImage = SpriteSheet::create(rects)?;

    if density == layout.cell_size {
      image.copy_from(held, 0, 0).map_invalid_err()?;

      return Ok(image);
    }

    Self::place(&mut image, held.clone(), whole, "the sheet held")?;

    // Each slot by itself after the whole, or its edges would take some of its neighbours' colour.
    for slot in slots {
      self.job.check_cancelled()?;

      if let Ok(picture) = self.pictures.read(&ItemIconSource::Sheet { cells: slot.cells }) {
        Self::place(
          &mut image,
          picture,
          slot.cells.scaled(density),
          "a slot of the sheet held",
        )?;
      }
    }

    Ok(image)
  }

  /// Puts `picture` of `name` over the whole of `rect`, fitted into it.
  fn place(image: &mut RgbaImage, picture: RgbaImage, rect: Rect<u32>, name: &str) -> XrfResult {
    let fitted: RgbaImage =
      ImageFit::fit_to_bounds(picture, rect.width, rect.height, ImageAlpha::Coverage, Path::new(name))?;

    image.copy_from(&fitted, rect.x, rect.y).map_invalid_err()
  }
}
