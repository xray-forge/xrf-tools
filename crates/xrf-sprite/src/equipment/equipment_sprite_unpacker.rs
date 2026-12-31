use std::path::Path;

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::{HostDestination, StagedTree, WrittenFiles};
use xrf_item::ItemIconSheet;
use xrf_job::JobScope;
use xrf_ltx::Ltx;
use xrf_math::Rect;

use crate::equipment::{EquipmentSprite, EquipmentSpriteUnpackOptions};
use crate::job_phases::SPRITE_PHASE_UNPACK_EQUIPMENT;
use crate::report::SpriteNotice;
use crate::sheet::SpriteCutter;

pub struct EquipmentSpriteUnpacker {}

impl EquipmentSpriteUnpacker {
  /// Cuts every declared icon out of the sheet into a file named by its section, and returns how many it wrote.
  ///
  /// Skipped icons go to the options' listener. No file changes until every icon is cut.
  ///
  /// # Errors
  ///
  /// Returns an error when the config has no usable cell size, a section is not a file name, an icon already exists
  /// unforced, or an icon cannot be encoded or written.
  pub fn unpack_sprites(options: EquipmentSpriteUnpackOptions) -> XrfResult<u32> {
    let mut count: u32 = 0;
    let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_declared_list_from_ltx(&options.ltx);
    let sheet: ItemIconSheet = ItemIconSheet::read(&options.ltx)?;

    // Every name is checked before the first icon is written, so a refused one leaves no partial output.
    Self::ensure_free(&options.ltx, &options.output_path, options.is_forced)?;

    let outputs: StagedTree = StagedTree::open(&HostDestination::new(&options.output_path, options.link_policy))?;
    let cutter: SpriteCutter<'_> = SpriteCutter {
      sheet: &options.source,
      outputs: &outputs,
      format: options.dds_compression_format,
    };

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

  /// Refuses an unforced run when an icon it writes is already below `output_path`. [`Self::unpack_sprites`] checks
  /// this too; a caller asks first to be refused before it decodes the sheet.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming the icons found, or an error when a section is not a file name or the
  /// directory cannot be listed.
  pub fn ensure_free(ltx: &Ltx, output_path: &Path, is_forced: bool) -> XrfResult {
    let mut written: WrittenFiles = WrittenFiles::new(output_path);

    for sprite in EquipmentSprite::new_declared_list_from_ltx(ltx) {
      written = written.with_file(sprite.to_host_file_name(XrayExtension::Dds)?.as_str());
    }

    written.ensure_free(is_forced)
  }

  /// Cuts one icon out of `rect` and returns whether it did; one outside the sheet is skipped with a notice.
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
