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

/// An icon drawn into a slot and the section it belongs to.
struct DrawnIcon<'a> {
  section: &'a str,
  icon: RgbaImage,
}

impl EquipmentSpritePacker {
  /// Draws every declared icon into one sheet and writes it, unless cancelled first, handing each notice to
  /// the options' listener as it is met.
  ///
  /// # Errors
  ///
  /// Returns an error when the config declares no usable cell size, when no icon is declared or none can be read, when
  /// one cannot in strict mode, when the sheet would be too large, or when it cannot be written.
  pub fn pack_sprites(options: EquipmentSpritePackOptions) -> XrfResult<EquipmentSpritePackResult> {
    let started_at: Instant = Instant::now();
    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);
    let sheet: ItemIconSheet = ItemIconSheet::read(&options.ltx)?;
    let mut image: RgbaImage = SpriteSheet::create(sprites.iter().map(|sprite| sheet.get_pixels(&sprite.cells)))?;
    let mut packed_count: u32 = 0;
    let mut skipped: Vec<&str> = Vec::new();
    // Variants such as `_nimble`, `_snag` and the `pri_a15_` quest copies inherit their base weapon's
    // grid position, so several sections legitimately share one slot with inheritance.
    let mut drawn: HashMap<(u32, u32), DrawnIcon<'_>> = HashMap::new();

    let packing: JobScope = options
      .job
      .enter(SPRITE_PHASE_PACK_EQUIPMENT, Some(sprites.len() as u64));

    for sprite in &sprites {
      // Between sections: the sheet is one image written once at the end, so stopping here leaves nothing on disk
      // rather than a half-drawn sprite atlas.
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

  /// Writes the sheet drawn, unless the run was cancelled, and answers which. The write is the boundary: once started,
  /// it finishes even if cancellation arrives.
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

    // The notice is a listener's chance to stop before the sheet it describes is replaced.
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

  /// Claims a sprite's slot, noticing when it already holds different art, which means one section's icon is being
  /// discarded.
  ///
  /// Sharing a slot is normal and harmless while the art matches, so only a genuine difference is
  /// reported. Without this, updating a weapon's icon and forgetting its variants looks like it worked:
  /// the pack succeeds, the count is unchanged, and the variant packed later quietly wins.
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

  /// Refuses a strict run any of whose sections has no icon, naming each one, and any run that read none: writing
  /// that sheet would blank the one already there.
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

  /// Reads one section's icon, fitted into `rect`, or notices why it could not and answers none; only resolving its
  /// path can fail.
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

  /// The reader picked its decoder with a byte-exact `Path::extension` comparison, so an icon the author saved as
  /// `.PNG` went to the DDS reader, which fails on the first four bytes - and a failed icon is only a warning, so the
  /// sprite sheet came out silently missing it.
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
