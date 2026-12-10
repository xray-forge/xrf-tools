use std::path::{Path, PathBuf};
use std::time::Instant;

use image::{DynamicImage, GenericImage, RgbaImage};
use xrf_collections::HashMap;
use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_texture::{ImageFileReader, ImageFileWriter, ImageFit};
use xrf_vfs::XrayLogicalPath;

use crate::equipment::{
  EXTENSIONS_DIRECTORY, EquipmentSpritePackOptions, EquipmentSpritePackResult, InventorySpriteDescriptor,
  LTX_PATH_EXTENSION_MARKER, LTX_PATH_EXTENSION_MARKER_PREFIX, LTX_PATH_GAMEDATA_MARKER,
  LTX_PATH_GAMEDATA_MARKER_PREFIX, RESOURCES_DIRECTORY, TEXTURES_DIRECTORY,
};
use crate::report::{SpriteListener, SpriteNotice};
use crate::sheet::{SpriteRect, SpriteSheet};

pub struct EquipmentSpritePacker {}

impl EquipmentSpritePacker {
  /// Draws every declared icon into one sheet and writes it, unless cancelled first, handing each notice to
  /// the options' listener as it is met.
  pub fn pack_sprites(options: EquipmentSpritePackOptions) -> XrfResult<EquipmentSpritePackResult> {
    let listener: Option<SpriteListener> = options.listener.clone();
    let mut on_notice = |notice: SpriteNotice| {
      if let Some(listener) = &listener {
        listener(&notice);
      }
    };
    let started_at: Instant = Instant::now();

    let mut count: u32 = 0;
    let mut outcome: xrf_job::JobOutcome = xrf_job::JobOutcome::Completed;
    let mut skipped_sections: Vec<&str> = Vec::new();
    let mut image: RgbaImage = SpriteSheet::create(
      InventorySpriteDescriptor::new_list_from_ltx(&options.ltx)
        .iter()
        .map(InventorySpriteDescriptor::get_rect),
    )?;

    // Variants such as `_nimble`, `_snag` and the `pri_a15_` quest copies inherit their base weapon's
    // grid position, so several sections legitimately share one slot with inheritance.
    let mut occupied_slots: HashMap<(u32, u32), (String, Vec<u8>)> = HashMap::new();

    let packing: xrf_job::JobScope = options.job.enter(
      crate::job_phases::SPRITE_PHASE_PACK_EQUIPMENT,
      Some(options.ltx.len() as u64),
    );

    for (section_name, section) in &options.ltx {
      // Between sections: the sheet is one image written once at the end, so stopping here leaves nothing on disk
      // rather than a half-drawn sprite atlas.
      if options.job.is_cancelled() {
        outcome = xrf_job::JobOutcome::Cancelled;

        break;
      }

      packing.advance();

      let Some(sprite_descriptor) = InventorySpriteDescriptor::new_optional_from_section(section_name, section) else {
        continue;
      };

      options.job.set_detail(Some(section_name.to_owned()));

      let Some(sprite) = Self::read_sprite(&options, &sprite_descriptor, &mut on_notice)? else {
        skipped_sections.push(section_name);
        continue;
      };

      let rect: SpriteRect = sprite_descriptor.get_rect();

      Self::claim_slot(
        &mut on_notice,
        &mut occupied_slots,
        (sprite_descriptor.x, sprite_descriptor.y),
        &sprite_descriptor.section,
        &sprite,
      );

      image.copy_from(&sprite, rect.x, rect.y).map_invalid_err()?;
      count += 1;
    }

    options.job.set_detail(None);

    // Cancellation during the last icon has no next iteration to observe it.
    if options.job.is_cancelled() {
      outcome = xrf_job::JobOutcome::Cancelled;
    }

    if outcome == xrf_job::JobOutcome::Completed {
      Self::ensure_icons_were_read(&options, count, &skipped_sections)?;

      if let Some(replaced) = ImageFileWriter::compare_replaced_dds(
        &options.output_path,
        image.width(),
        image.height(),
        ImageFileWriter::UI_MIPMAP_LEVELS,
      ) {
        on_notice(SpriteNotice::SheetReshaped {
          path: options.output_path.clone(),
          width: image.width(),
          height: image.height(),
          mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
          replaced,
        });
      }

      // The write is the publication boundary; once started, finish it even if cancellation arrives.
      if options.job.is_cancelled() {
        outcome = xrf_job::JobOutcome::Cancelled;
      } else {
        ImageFileWriter::write_dds(
          &options.output_path,
          &image,
          options.dds_compression_format,
          ImageFileWriter::UI_MIPMAPS,
        )?;
      }
    }

    Ok(EquipmentSpritePackResult {
      outcome,
      duration: started_at.elapsed(),
      saved_at: options.output_path.clone(),
      saved_width: image.width(),
      saved_height: image.height(),
      packed_count: count,
      skipped_count: skipped_sections.len() as u32,
    })
  }

  /// Claims a grid slot, noticing when it already holds different art, which means one section's icon is being
  /// discarded.
  ///
  /// Sharing a slot is normal and harmless while the art matches, so only a genuine difference is
  /// reported. Without this, updating a weapon's icon and forgetting its variants looks like it worked:
  /// the pack succeeds, the count is unchanged, and the variant packed later quietly wins.
  fn claim_slot(
    on_notice: &mut impl FnMut(SpriteNotice),
    occupied_slots: &mut HashMap<(u32, u32), (String, Vec<u8>)>,
    slot: (u32, u32),
    section: &str,
    sprite: &DynamicImage,
  ) {
    let bytes: Vec<u8> = sprite.to_rgba8().into_raw();

    match occupied_slots.get(&slot) {
      Some((previous_section, previous_bytes)) if previous_bytes != &bytes => {
        on_notice(SpriteNotice::SlotConflict {
          x: slot.0,
          y: slot.1,
          previous: previous_section.clone(),
          section: String::from(section),
        });
      }
      _ => {}
    }

    occupied_slots.insert(slot, (String::from(section), bytes));
  }

  /// Refuses a strict run any of whose sections has no icon, naming each one, and any run that read none: writing
  /// that sheet would blank the one already there.
  fn ensure_icons_were_read(
    options: &EquipmentSpritePackOptions,
    packed_count: u32,
    skipped_sections: &[&str],
  ) -> XrfResult {
    if skipped_sections.is_empty() || (!options.is_strict && packed_count > 0) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "Expected an icon to exist for each of the {} sections declaring inv_grid_* fields, found none for: {}",
      skipped_sections.len(),
      skipped_sections.join(", ")
    )))
  }

  /// Reads one section's icon, or notices why it could not and answers none; only resolving its path can fail.
  fn read_sprite(
    options: &EquipmentSpritePackOptions,
    sprite: &InventorySpriteDescriptor,
    on_notice: &mut impl FnMut(SpriteNotice),
  ) -> XrfResult<Option<DynamicImage>> {
    let rect: SpriteRect = sprite.get_rect();
    let sprite_path: PathBuf = Self::read_sprite_path(options, sprite)?;

    match Self::read_sprite_from_path(&sprite_path, rect.w, rect.h) {
      Ok(icon) => Ok(Some(icon)),
      Err(error) => {
        on_notice(SpriteNotice::IconUnreadable {
          path: sprite_path,
          section: sprite.section.clone(),
          reason: error.to_string(),
        });

        Ok(None)
      }
    }
  }

  /// Read rescaled png or dds icon to inject into one large equipment file.
  pub fn read_sprite_from_path(path: &Path, width: u32, height: u32) -> XrfResult<DynamicImage> {
    let image: DynamicImage = if XrayExtension::Png.matches_path(path) {
      ImageFileReader::decode(path).map_invalid_err()?
    } else {
      DdsFile::read_from_path(path)?.decode_rgba(0)?.into()
    };

    ImageFit::fit_to_bounds(image, width, height, path)
  }

  /// Read equipment icon from custom path defined in ltx config directory.
  pub fn read_sprite_path(
    options: &EquipmentSpritePackOptions,
    descriptor: &InventorySpriteDescriptor,
  ) -> XrfResult<PathBuf> {
    match descriptor.custom_icon.as_deref() {
      None => {
        let png_path: PathBuf = options.source.join(descriptor.to_host_file_name(XrayExtension::Png)?);

        if png_path.exists() {
          Ok(png_path)
        } else {
          Ok(options.source.join(descriptor.to_host_file_name(XrayExtension::Dds)?))
        }
      }
      Some(custom_path) => {
        // Handle custom gamedata source; an extension is found beside the config either way.
        if let Some(gamedata) = &options.gamedata
          && !custom_path.starts_with(LTX_PATH_EXTENSION_MARKER)
        {
          if custom_path.starts_with(LTX_PATH_GAMEDATA_MARKER) {
            Self::resolve_logical_path(
              gamedata,
              Self::strip_marker(custom_path, LTX_PATH_GAMEDATA_MARKER_PREFIX)?,
            )
          } else {
            Self::resolve_logical_path(&gamedata.join(TEXTURES_DIRECTORY), custom_path)
          }
          // Handle ~ path for xrf / system.ltx
        } else if custom_path.starts_with(LTX_PATH_GAMEDATA_MARKER) {
          Self::resolve_logical_path(
            &Self::get_config_directory(options, custom_path)?
              .join("..")
              .join("..")
              .join(RESOURCES_DIRECTORY),
            Self::strip_marker(custom_path, LTX_PATH_GAMEDATA_MARKER_PREFIX)?,
          )
          // Handle relative path for xrf / system.ltx extensions
        } else if custom_path.starts_with(LTX_PATH_EXTENSION_MARKER) {
          Self::resolve_logical_path(
            &Self::get_config_directory(options, custom_path)?
              .join("..")
              .join(EXTENSIONS_DIRECTORY),
            Self::strip_marker(custom_path, LTX_PATH_EXTENSION_MARKER_PREFIX)?,
          )
          // Handle relative path for xrf / system.ltx
        } else {
          Self::resolve_logical_path(
            &Self::get_config_directory(options, custom_path)?
              .join("..")
              .join("..")
              .join(RESOURCES_DIRECTORY)
              .join(TEXTURES_DIRECTORY),
            custom_path,
          )
        }
      }
    }
  }

  /// The path a marker leads, which must follow the marker's separator.
  fn strip_marker<'a>(custom_path: &'a str, prefix: &str) -> XrfResult<&'a str> {
    custom_path.strip_prefix(prefix).ok_or_else(|| {
      XrfError::invalid(format!(
        "Icon path '{custom_path}' names its root without the '{prefix}' that has to start it"
      ))
    })
  }

  /// The directory the config was read from, which an icon path without a gamedata root resolves against.
  fn get_config_directory<'a>(options: &'a EquipmentSpritePackOptions, custom_path: &str) -> XrfResult<&'a Path> {
    options.ltx.directory.as_deref().ok_or_else(|| {
      XrfError::invalid(format!(
        "Icon path '{custom_path}' is relative to the config, which was not read from a directory"
      ))
    })
  }

  /// Resolves an X-Ray path below a trusted host root without letting engine separators leak into host I/O.
  fn resolve_logical_path(root: &Path, logical_path: &str) -> XrfResult<PathBuf> {
    Ok(root.join(XrayLogicalPath::new(logical_path)?.to_host_relative_path()))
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

    let icon: DynamicImage =
      EquipmentSpritePacker::read_sprite_from_path(&path, 4, 4).expect("expect the icon to be decoded");

    assert_eq!((icon.width(), icon.height()), (4, 4));
  }
}
