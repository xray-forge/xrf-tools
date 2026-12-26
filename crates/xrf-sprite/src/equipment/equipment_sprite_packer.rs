use std::path::{Path, PathBuf};
use std::time::Instant;

use image::{GenericImage, RgbaImage};
use xrf_collections::HashMap;
use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_item::ItemIconSheet;
use xrf_job::{JobOutcome, JobScope};
use xrf_math::Rect;
use xrf_texture::{ImageAlpha, ImageFileReader, ImageFileWriter, ImageFit};

use crate::equipment::{EquipmentIconPath, EquipmentSprite, EquipmentSpritePackOptions, EquipmentSpritePackResult};
use crate::job_phases::SPRITE_PHASE_PACK_EQUIPMENT;
use crate::report::SpriteNotice;
use crate::sheet::SpriteSheet;

pub struct EquipmentSpritePacker {}

/// Icon drawn into a slot, with its section.
struct DrawnIcon<'a> {
  section: &'a str,
  icon: RgbaImage,
}

impl EquipmentSpritePacker {
  /// Draws every declared icon into one sheet and writes it, unless cancelled first.
  ///
  /// Each notice goes to the options' listener as it occurs.
  ///
  /// # Errors
  ///
  /// Returns an error when the config has no usable cell size, no icon is declared or readable, one is unreadable in
  /// strict mode, the sheet would be too large, or it cannot be written.
  pub fn pack_sprites(options: EquipmentSpritePackOptions) -> XrfResult<EquipmentSpritePackResult> {
    let started_at: Instant = Instant::now();
    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);
    let sheet: ItemIconSheet = ItemIconSheet::read(&options.ltx)?;
    let mut image: RgbaImage = SpriteSheet::create(sprites.iter().map(|sprite| sheet.get_pixels(&sprite.cells)))?;
    let mut packed_count: u32 = 0;
    let mut skipped: Vec<&str> = Vec::new();
    // `_nimble`, `_snag` and `pri_a15_` variants inherit their base weapon's grid position, so sections may share a
    // slot.
    let mut drawn: HashMap<(u32, u32), DrawnIcon<'_>> = HashMap::new();

    let packing: JobScope = options
      .job
      .enter(SPRITE_PHASE_PACK_EQUIPMENT, Some(sprites.len() as u64));

    for sprite in &sprites {
      // The sheet is written once at the end, so stopping here leaves nothing half drawn on disk.
      if options.job.is_cancelled() {
        break;
      }

      options.job.set_detail(Some(sprite.section.clone()));

      let rect: Rect<u32> = sheet.get_pixels(&sprite.cells);

      if let Some(icon) = Self::read_icon(&options, sprite, rect)? {
        image.copy_from(&icon, rect.x, rect.y).map_invalid_err()?;
        Self::claim_slot(&options, &mut drawn, sprite, icon);
        packed_count += 1;
      } else {
        skipped.push(&sprite.section);
      }

      packing.advance();
    }

    options.job.set_detail(None);

    Ok(EquipmentSpritePackResult {
      outcome: Self::publish(&options, &image, packed_count, &skipped)?,
      duration: started_at.elapsed(),
      saved_at: options.output_path.clone(),
      saved_width: image.width(),
      saved_height: image.height(),
      packed_count,
      skipped_count: skipped.len() as u32,
    })
  }

  /// Writes the sheet unless the run was cancelled, and returns the outcome. A write that has started always finishes.
  fn publish(
    options: &EquipmentSpritePackOptions,
    image: &RgbaImage,
    packed_count: u32,
    skipped: &[&str],
  ) -> XrfResult<JobOutcome> {
    if options.job.is_cancelled() {
      return Ok(JobOutcome::Cancelled);
    }

    Self::ensure_icons_were_read(options, packed_count, skipped)?;

    if let Some(replaced) = ImageFileWriter::compare_replaced_dds(
      &options.output_path,
      image.width(),
      image.height(),
      ImageFileWriter::UI_MIPMAP_LEVELS,
    ) {
      SpriteNotice::SheetReshaped {
        path: options.output_path.clone(),
        width: image.width(),
        height: image.height(),
        mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
        replaced,
      }
      .hand_to(options.listener.as_ref());
    }

    // A listener may cancel on the notice, before the existing sheet is replaced.
    if options.job.is_cancelled() {
      return Ok(JobOutcome::Cancelled);
    }

    ImageFileWriter::write_dds(
      &options.output_path,
      image,
      options.dds_compression_format,
      ImageFileWriter::UI_MIPMAPS,
    )?;

    Ok(JobOutcome::Completed)
  }

  /// Claims a sprite's slot, with a notice when it already holds different art.
  ///
  /// The icon packed last wins, so a variant left with the old art would otherwise silently replace its updated base.
  fn claim_slot<'a>(
    options: &EquipmentSpritePackOptions,
    drawn: &mut HashMap<(u32, u32), DrawnIcon<'a>>,
    sprite: &'a EquipmentSprite,
    icon: RgbaImage,
  ) {
    let claimed: DrawnIcon<'_> = DrawnIcon {
      section: &sprite.section,
      icon,
    };

    if let Some(previous) = drawn.get(&(sprite.cells.x, sprite.cells.y))
      && previous.icon.as_raw() != claimed.icon.as_raw()
    {
      SpriteNotice::SlotConflict {
        x: sprite.cells.x,
        y: sprite.cells.y,
        previous: String::from(previous.section),
        section: sprite.section.clone(),
      }
      .hand_to(options.listener.as_ref());
    }

    drawn.insert((sprite.cells.x, sprite.cells.y), claimed);
  }

  /// Fails a strict run with unreadable icons, naming each section, and any run that read none, which would blank the
  /// existing sheet.
  fn ensure_icons_were_read(options: &EquipmentSpritePackOptions, packed_count: u32, skipped: &[&str]) -> XrfResult {
    if skipped.is_empty() || (!options.is_strict && packed_count > 0) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "Expected an icon to exist for each of the {} sections declaring inv_grid_* fields, found none for: {}",
      skipped.len(),
      skipped.join(", ")
    )))
  }

  /// Reads one section's icon, fitted into `rect`, or returns `None` with a notice; only resolving its path can fail.
  fn read_icon(
    options: &EquipmentSpritePackOptions,
    sprite: &EquipmentSprite,
    rect: Rect<u32>,
  ) -> XrfResult<Option<RgbaImage>> {
    let path: PathBuf = EquipmentIconPath::resolve(options, sprite)?;

    match Self::read_icon_from_path(&path, rect.width, rect.height) {
      Ok(icon) => Ok(Some(icon)),
      Err(error) => {
        SpriteNotice::IconUnreadable {
          path,
          section: sprite.section.clone(),
          reason: error.to_string(),
        }
        .hand_to(options.listener.as_ref());

        Ok(None)
      }
    }
  }

  /// Reads a PNG or DDS icon fitted into `width` by `height` pixels.
  fn read_icon_from_path(path: &Path, width: u32, height: u32) -> XrfResult<RgbaImage> {
    let image: RgbaImage = if XrayExtension::Png.matches_path(path) {
      ImageFileReader::decode(path).map_invalid_err()?.into_rgba8()
    } else {
      DdsFile::read_from_path(path)?.decode_rgba(0)?
    };

    ImageFit::fit_to_bounds(image, width, height, ImageAlpha::Coverage, path)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use image::{DynamicImage, RgbaImage};
  use xrf_testing::GeneratedResources;

  use super::EquipmentSpritePacker;

  #[test]
  fn decodes_a_png_icon_named_in_upper_case() {
    let path: PathBuf =
      GeneratedResources::write("equipment/icon-case/WPN_AK74.PNG", []).expect("expect a scratch icon");

    DynamicImage::from(RgbaImage::new(8, 8))
      .save(&path)
      .expect("expect the icon to be written as a PNG");

    let icon: RgbaImage =
      EquipmentSpritePacker::read_icon_from_path(&path, 4, 4).expect("expect the icon to be decoded");

    assert_eq!((icon.width(), icon.height()), (4, 4));
  }
}
