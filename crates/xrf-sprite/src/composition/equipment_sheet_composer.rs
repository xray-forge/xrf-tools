use std::path::Path;
use std::sync::Arc;

use image::{GenericImage, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_item::{Item, ItemIconSheet};
use xrf_job::{JobHandle, JobScope};
use xrf_math::Rect;
use xrf_texture::{ImageAlpha, ImageFit};
use xrf_vfs::XrayLogicalPath;

use crate::composition::{
  EquipmentSheet, EquipmentSheetEntry, EquipmentSheetPicture, EquipmentSheetSlot, ItemIconPictures, SheetSlotContent,
  ShownPictureSource, SlotChoice, SlotKeptReason,
};
use crate::job_phases::SPRITE_PHASE_COMPOSE_EQUIPMENT;
use crate::sheet::SpriteSheet;

/// Composes an inventory sheet from the pictures of a tree's items, laid out by its configs.
///
/// A slot without a better picture, and any area no item claims, keeps what the tree's current sheet shows there.
pub struct EquipmentSheetComposer {
  /// Pictures the tree holds.
  pub pictures: ItemIconPictures,
  /// Pixels per cell of the new sheet.
  pub density: u32,
  /// Receiver of progress and source of cancellation.
  pub job: JobHandle,
}

impl EquipmentSheetComposer {
  /// Composes the sheet of `slots`, each showing the item it chooses.
  ///
  /// The picture is the item's own file, else the one the tree holds of its model, else what `draw` makes of the model
  /// `find_model` names.
  ///
  /// # Errors
  ///
  /// Returns an error when no slot is given, the sheet would be too large, the tree's sheet does not decode, `draw`
  /// fails with an internal error, or the job is cancelled between two slots.
  pub fn compose(
    mut self,
    slots: &[EquipmentSheetSlot<'_>],
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheet> {
    let ground: Arc<RgbaImage> = Arc::new(self.compose_ground(slots)?);
    let mut entries: Vec<EquipmentSheetEntry> = Vec::with_capacity(slots.len());
    let working: JobScope = self.job.enter(SPRITE_PHASE_COMPOSE_EQUIPMENT, Some(slots.len() as u64));

    for slot in slots {
      self.job.check_cancelled()?;
      entries.push(self.compose_entry(slot, find_model, draw)?);
      working.advance();
    }

    Ok(EquipmentSheet {
      density: self.density,
      ground,
      entries,
    })
  }

  /// Composes the entry of `slot` alone, to replace one in a sheet of this density.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's sheet does not decode, or `draw` fails with an internal error.
  pub fn compose_entry(
    &mut self,
    slot: &EquipmentSheetSlot<'_>,
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheetEntry> {
    let reason: SlotKeptReason = match slot.choose(find_model) {
      SlotChoice::Item {
        item,
        unlike,
        is_picked,
      } => {
        let source: ShownPictureSource = ShownPictureSource::from(&item.icon.source);
        let picture: XrfResult<RgbaImage> = match source {
          ShownPictureSource::File | ShownPictureSource::Rendered => self.pictures.read(&item.icon.source),
          ShownPictureSource::Model => draw(item),
        };

        match picture {
          Ok(picture) => {
            let content: SheetSlotContent = SheetSlotContent::Shown {
              section: item.section.clone(),
              source,
              unlike: unlike.iter().map(|item| item.section.clone()).collect(),
              is_picked,
            };

            return self.create_entry(slot, content, picture);
          }
          Err(error @ XrfError::Internal { .. }) => return Err(error),
          Err(error) => SlotKeptReason::Failed {
            section: item.section.clone(),
            error: error.to_string(),
          },
        }
      }
      SlotChoice::Disputed => SlotKeptReason::Disputed,
      SlotChoice::Unpictured => SlotKeptReason::Unpictured,
    };
    // The current sheet shows the slot where its configs lay it.
    let held: RgbaImage = self.pictures.read_slot(&slot.read)?;
    let is_blank: bool = held.pixels().all(|pixel| pixel[3] == 0);

    self.create_entry(slot, SheetSlotContent::Kept { reason, is_blank }, held)
  }

  /// Creates the entry of `slot` showing `image`, fitted into its cells.
  fn create_entry(
    &self,
    slot: &EquipmentSheetSlot<'_>,
    content: SheetSlotContent,
    image: RgbaImage,
  ) -> XrfResult<EquipmentSheetEntry> {
    let rect: Rect<u32> = slot.cells.scaled(self.density);

    Ok(EquipmentSheetEntry {
      image: Arc::new(Self::fit(image, rect.width, rect.height)?),
      picture: EquipmentSheetPicture {
        cells: slot.cells,
        sections: slot.list_sections(),
        content,
      },
    })
  }

  /// Composes the image under `slots`: the tree's sheet with every slot emptied, both where its configs lay it and
  /// where it lies now.
  ///
  /// The canvas holds that sheet and every slot as the configs lay it. It is empty where the tree has no sheet.
  ///
  /// # Errors
  ///
  /// Returns an error when the canvas would be empty or too large, or the tree's sheet does not decode.
  pub fn compose_ground(&mut self, slots: &[EquipmentSheetSlot<'_>]) -> XrfResult<RgbaImage> {
    let density: u32 = self.density;
    let layout: ItemIconSheet = self.pictures.get_layout();
    let mut rects: Vec<Rect<u32>> = slots.iter().map(|slot| slot.read.scaled(density)).collect();

    if !self.pictures.has_sheet()? {
      return SpriteSheet::create(rects);
    }

    let mut held: RgbaImage = self.pictures.read_sheet()?.clone();
    let scale = |side: u32| side.saturating_mul(density).div_ceil(layout.cell_size);
    let (width, height): (u32, u32) = (scale(held.width()), scale(held.height()));
    let bounds: Rect<u32> = Rect::new(0, 0, held.width(), held.height());

    rects.push(Rect::new(0, 0, width, height));

    // Emptied before scaling, or the edges of a slot would leave some of their colour around it.
    for cells in slots.iter().flat_map(|slot| [slot.read, slot.cells]) {
      if let Some(rect) = layout.get_pixels(&cells).intersect(&bounds) {
        held
          .copy_from(&RgbaImage::new(rect.width, rect.height), rect.x, rect.y)
          .map_invalid_err()?;
      }
    }

    let mut ground: RgbaImage = SpriteSheet::create(rects)?;

    ground
      .copy_from(&Self::fit(held, width, height)?, 0, 0)
      .map_invalid_err()?;

    Ok(ground)
  }

  fn fit(image: RgbaImage, width: u32, height: u32) -> XrfResult<RgbaImage> {
    if image.dimensions() == (width, height) {
      return Ok(image);
    }

    ImageFit::fit_to_bounds(
      image,
      width,
      height,
      ImageAlpha::Coverage,
      Path::new("an icon of the sheet"),
    )
  }
}
