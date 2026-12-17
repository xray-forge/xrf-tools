use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::{HostDestination, StagedBatch};
use xrf_item::ItemIconSheet;
use xrf_job::JobScope;
use xrf_math::Rect;

use crate::equipment::{EquipmentSprite, EquipmentSpriteUnpackOptions};
use crate::job_phases::SPRITE_PHASE_UNPACK_EQUIPMENT;
use crate::report::SpriteNotice;
use crate::sheet::SpriteCutter;

pub struct EquipmentSpriteUnpacker {}

impl EquipmentSpriteUnpacker {
  /// Cuts every declared icon out of the sheet into a file named by its section, answering how many it wrote and
  /// handing each one it passed over to the options' listener. No file changes until every icon is cut.
  ///
  /// # Errors
  ///
  /// Returns an error when the config declares no usable cell size, when a section is no file name, or when an icon
  /// cannot be encoded or written.
  pub fn unpack_sprites(options: EquipmentSpriteUnpackOptions) -> XrfResult<u32> {
    let mut count: u32 = 0;
    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);
    let sheet: ItemIconSheet = ItemIconSheet::read(&options.ltx)?;

    // Every name is checked before the first icon is written, so a refused one leaves no partial output behind.
    for sprite in &sprites {
      sprite.to_host_file_name(XrayExtension::Dds)?;
    }

    let destination: HostDestination = HostDestination::new(&options.output_path, options.link_policy);
    let outputs: StagedBatch = StagedBatch::default();
    let cutter: SpriteCutter<'_> = SpriteCutter {
      sheet: &options.source,
      destination: &destination,
      outputs: &outputs,
      format: options.dds_compression_format,
    };

    destination.create_root()?;

    let unpacking: JobScope = options
      .job
      .enter(SPRITE_PHASE_UNPACK_EQUIPMENT, Some(sprites.len() as u64));

    for sprite in &sprites {
      options.job.set_detail(Some(sprite.section.clone()));

      if Self::unpack_sprite(&options, &cutter, sprite, sheet.get_pixels(&sprite.cells))? {
        count += 1;
      }

      unpacking.advance();
    }

    options.job.set_detail(None);
    outputs.publish()?;

    Ok(count)
  }

  /// Cuts one icon out of `rect` of the sheet, answering whether it did; one outside the sheet is noticed and skipped.
  fn unpack_sprite(
    options: &EquipmentSpriteUnpackOptions,
    cutter: &SpriteCutter<'_>,
    sprite: &EquipmentSprite,
    rect: Rect<u32>,
  ) -> XrfResult<bool> {
    if !cutter.holds(rect) {
      SpriteNotice::IconOutsideSheet {
        section: sprite.section.clone(),
      }
      .hand_to(options.listener.as_ref());

      return Ok(false);
    }

    // todo: Respect custom icon path from LTX file here (sprite.custom_icon).
    cutter.cut(rect, &sprite.to_host_file_name(XrayExtension::Dds)?.into())?;

    Ok(true)
  }
}
