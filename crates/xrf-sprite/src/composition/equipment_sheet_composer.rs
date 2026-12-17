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

/// Composes an inventory sheet from the pictures a tree's items are shown by, laid out as its configs say.
///
/// A slot nothing better is had for, and whatever no item claims, keeps what the sheet the tree holds shows there.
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
    let ground: Arc<RgbaImage> = Arc::new(self.create_ground(slots)?);

    Ok(EquipmentSheet {
      density: self.density,
      ground,
      entries: self.compose_entries(slots, find_model, draw)?,
    })
  }

  /// Composes the entries of `slots` alone, for a sheet of this density that takes them in place of those it has.
  ///
  /// # Errors
  ///
  /// As [`Self::compose`].
  pub fn compose_entries(
    &mut self,
    slots: &[EquipmentSheetSlot<'_>],
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<Vec<EquipmentSheetEntry>> {
    let mut entries: Vec<EquipmentSheetEntry> = Vec::with_capacity(slots.len());
    let working: JobScope = self.job.enter(SPRITE_PHASE_COMPOSE_EQUIPMENT, Some(slots.len() as u64));

    for slot in slots {
      self.job.check_cancelled()?;
      entries.push(self.compose_entry(slot, find_model, draw)?);
      working.advance();
    }

    Ok(entries)
  }

  fn compose_entry(
    &mut self,
    slot: &EquipmentSheetSlot<'_>,
    find_model: &dyn Fn(&Item) -> Option<XrayLogicalPath>,
    draw: &mut dyn FnMut(&Item) -> XrfResult<RgbaImage>,
  ) -> XrfResult<EquipmentSheetEntry> {
    let reason: SlotKeptReason = match slot.choose(find_model) {
      SlotChoice::Item { item, unlike } => {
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
              unlike: Self::list_sections(&unlike),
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
    let held: RgbaImage = self.pictures.read_slot(&slot.cells)?;
    let is_blank: bool = held.pixels().all(|pixel| pixel[3] == 0);

    self.create_entry(slot, SheetSlotContent::Kept { reason, is_blank }, held)
  }

  /// The entry of `slot` showing `image`, fitted into its cells.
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
        sections: Self::list_sections(&slot.items),
        content,
      },
    })
  }

  fn list_sections(items: &[&Item]) -> Vec<String> {
    items.iter().map(|item| item.section.clone()).collect()
  }

  /// The sheet the tree holds with every one of `slots` emptied, on a canvas holding them all; nothing on it where the
  /// tree has none.
  fn create_ground(&mut self, slots: &[EquipmentSheetSlot<'_>]) -> XrfResult<RgbaImage> {
    let density: u32 = self.density;
    let layout: ItemIconSheet = self.pictures.get_layout();
    let mut rects: Vec<Rect<u32>> = slots.iter().map(|slot| slot.cells.scaled(density)).collect();

    if !self.pictures.has_sheet()? {
      return SpriteSheet::create(rects);
    }

    let mut held: RgbaImage = self.pictures.read_sheet()?.clone();
    let scale = |side: u32| side.saturating_mul(density).div_ceil(layout.cell_size);
    let (width, height): (u32, u32) = (scale(held.width()), scale(held.height()));
    let bounds: Rect<u32> = Rect::new(0, 0, held.width(), held.height());

    rects.push(Rect::new(0, 0, width, height));

    // Before it is scaled, or the edges of a slot would leave some of their colour around it.
    for slot in slots {
      if let Some(rect) = layout.get_pixels(&slot.cells).intersect(&bounds) {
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
