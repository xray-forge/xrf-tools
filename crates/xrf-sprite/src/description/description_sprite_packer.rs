use std::io::Write;
use std::path::PathBuf;

use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_fs::{HostDestination, HostRelativePath, StagedTree, WrittenFiles, format_path};
use xrf_image::{GenericImage, RgbaImage};
use xrf_texture::ImageFileWriter;

use crate::description::{
  DescriptionSpriteOptions, DescriptionSpriteResult, DescriptionSpriteRun, TextureFileDescriptor,
};
use crate::job_phases::SPRITE_PHASE_PACK_DESCRIPTIONS;
use crate::report::SpriteNotice;
use crate::sheet::SpriteSheet;

pub struct DescriptionSpritePacker {}

impl DescriptionSpritePacker {
  /// Packs every sheet the description declares, or those `options` names, and returns what was written.
  ///
  /// Notices go to the options' listener in selection order once every sheet is done.
  ///
  /// # Errors
  ///
  /// Returns an error when a description, a name or a sheet's size is refused, or a sheet already exists unforced, all
  /// before the first sheet is written; when a sprite is not of the described size, or cannot be read in strict mode;
  /// or when a sheet cannot be written.
  pub fn pack_xml_descriptions(options: &DescriptionSpriteOptions) -> XrfResult<DescriptionSpriteResult> {
    DescriptionSpriteRun::run(
      options,
      SPRITE_PHASE_PACK_DESCRIPTIONS,
      |selected| {
        let mut written: WrittenFiles = WrittenFiles::new(&options.output_path);

        for file in selected {
          file.to_sprite_paths()?;
          SpriteSheet::measure(file.list_rects())?;
          written = written.with_file(&file.to_sheet_path()?.to_string());
        }

        written.ensure_free(options.is_forced)
      },
      |file, outputs, notices| Self::pack_xml_description(options, file, outputs, notices),
    )
  }

  /// Packs one described sheet and counts its placed and unreadable sprites.
  ///
  /// A sheet none of whose sprites can be read is skipped, since writing it would blank the existing one.
  fn pack_xml_description(
    options: &DescriptionSpriteOptions,
    file: &TextureFileDescriptor,
    outputs: &StagedTree,
    notices: &mut Vec<SpriteNotice>,
  ) -> XrfResult<DescriptionSpriteResult> {
    let sheet_path: HostRelativePath = file.to_sheet_path()?;
    let sprite_paths: Vec<HostRelativePath> = file.to_sprite_paths()?;

    let mut result: RgbaImage = SpriteSheet::create(file.list_rects())?;
    let mut placed: u32 = 0;
    let mut skipped: u32 = 0;

    for (texture, texture_relative_path) in file.sprites.iter().zip(&sprite_paths) {
      let texture_path: PathBuf = options.base.join(texture_relative_path);

      match DdsFile::read_from_path(&texture_path).and_then(|dds| dds.decode_rgba(0)) {
        Ok(texture_dds) => {
          XrfError::ensure_equal(
            texture_dds.dimensions(),
            (texture.rect.width, texture.rect.height),
            &format!("Size of sprite {}", format_path(&texture_path)),
          )?;

          result
            .copy_from(&texture_dds, texture.rect.x, texture.rect.y)
            .map_invalid_err()?;

          placed += 1;
        }
        Err(error) => {
          if options.is_strict {
            return Err(XrfError::invalid(format!(
              "Failed to read sprite {} of {}: {error}",
              format_path(&texture_path),
              file.name
            )));
          }

          notices.push(SpriteNotice::SpriteUnreadable {
            path: texture_path,
            sheet: file.name.clone(),
            reason: error.to_string(),
          });

          skipped += 1;
        }
      }
    }

    if placed == 0 {
      notices.push(SpriteNotice::SheetWithoutSprites {
        name: file.name.clone(),
      });

      return Ok(DescriptionSpriteResult::skipped(skipped));
    }

    let (width, height): (u32, u32) = result.dimensions();
    let destination: PathBuf =
      HostDestination::new(&options.output_path, options.link_policy).resolve_file(&sheet_path)?;

    if let Some(replaced) =
      ImageFileWriter::compare_replaced_dds(&destination, width, height, ImageFileWriter::UI_MIPMAP_LEVELS)
    {
      notices.push(SpriteNotice::SheetReshaped {
        path: destination.clone(),
        width,
        height,
        mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
        replaced,
      });
    }

    let sheet: DdsFile =
      ImageFileWriter::encode_dds(&result, options.dds_compression_format, ImageFileWriter::UI_MIPMAPS)?;

    let bytes: Vec<u8> = sheet.write_to_bytes()?;

    outputs.write_file(&sheet_path, |file| Ok(file.write_all(&bytes)?))?;

    Ok(DescriptionSpriteResult::written(placed, skipped))
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_dds::{DdsFile, DdsMipmaps, ImageFormat};
  use xrf_image::{Rgba, RgbaImage};
  use xrf_testing::GeneratedResources;
  use xrf_texture::ImageFileWriter;

  use super::DescriptionSpritePacker;
  use crate::description::{DescriptionSpriteOptions, DescriptionSpriteResult};
  use crate::report::{SpriteNotice, SpriteNoticeRecorder};

  const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
  const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

  fn write_sprite(path: &Path, side: u32, colour: Rgba<u8>) {
    xrf_fs::create_dir_all(path.parent().expect("a sheet directory")).expect("sheet directory");
    ImageFileWriter::write_dds(
      path,
      &RgbaImage::from_pixel(side, side, colour),
      ImageFormat::BC3RgbaUnorm,
      DdsMipmaps::Disabled,
    )
    .expect("sprite");
  }

  fn options_for(name: &str, files: &str) -> DescriptionSpriteOptions {
    let root: PathBuf = GeneratedResources::create_dir(&format!("description-pack/{name}")).expect("test root");

    xrf_fs::write(root.join("description.xml"), format!("<w>{files}</w>")).expect("description");

    DescriptionSpriteOptions {
      listener: None,
      job: Default::default(),
      description: root.join("description.xml"),
      base: root.join("base"),
      output_path: root.join("out"),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      files: Vec::new(),
      is_strict: false,
      link_policy: Default::default(),
      is_forced: false,
    }
  }

  #[test]
  fn places_each_sprite_where_its_description_says() {
    let options: DescriptionSpriteOptions = options_for(
      "placed",
      "<file name=\"ui\\sheet\">\
       <texture id=\"red\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" />\
       <texture id=\"green\" x=\"8\" y=\"0\" width=\"4\" height=\"4\" /></file>",
    );

    write_sprite(&options.base.join("ui/sheet/red.dds"), 4, RED);
    write_sprite(&options.base.join("ui/sheet/green.dds"), 4, GREEN);

    let result: DescriptionSpriteResult = DescriptionSpritePacker::pack_xml_descriptions(&options).expect("pack");
    let sheet: RgbaImage = DdsFile::read_from_path(options.output_path.join("ui/sheet.dds"))
      .and_then(|dds| dds.decode_rgba(0))
      .expect("the packed sheet");

    assert_eq!((result.files, result.sprites, result.skipped_sprites), (1, 2, 0));
    assert_eq!(sheet.dimensions(), (12, 4));
    assert_eq!((*sheet.get_pixel(0, 0), *sheet.get_pixel(8, 3)), (RED, GREEN));
    assert_eq!(sheet.get_pixel(5, 0).0[3], 0);
  }

  #[test]
  fn leaves_a_sheet_alone_when_none_of_its_sprites_can_be_read() {
    let mut options: DescriptionSpriteOptions = options_for(
      "unreadable",
      "<file name=\"sheet\"><texture id=\"missing\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" /></file>",
    );
    let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();
    let sheet: PathBuf = options.output_path.join("sheet.dds");

    write_sprite(&sheet, 8, RED);
    options.listener = recorder.new_listener();
    options.is_forced = true;

    let before: Vec<u8> = xrf_fs::read(&sheet).expect("the sheet");
    let result: DescriptionSpriteResult = DescriptionSpritePacker::pack_xml_descriptions(&options).expect("pack");

    assert_eq!(
      (
        result.files,
        result.skipped_files,
        result.sprites,
        result.skipped_sprites
      ),
      (0, 1, 0, 1)
    );
    assert_eq!(xrf_fs::read(&sheet).expect("the sheet"), before);
    assert!(matches!(
      recorder.list_notices().as_slice(),
      [SpriteNotice::SpriteUnreadable { .. }, SpriteNotice::SheetWithoutSprites { name }] if name == "sheet"
    ));
  }

  #[test]
  fn replaces_an_existing_sheet_only_when_forced() {
    let mut options: DescriptionSpriteOptions = options_for(
      "existing",
      "<file name=\"new\"><texture id=\"red\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" /></file>\
       <file name=\"old\"><texture id=\"red\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" /></file>",
    );
    let old: PathBuf = options.output_path.join("old.dds");

    write_sprite(&options.base.join("new/red.dds"), 4, RED);
    write_sprite(&options.base.join("old/red.dds"), 4, RED);
    write_sprite(&old, 4, GREEN);

    let before: Vec<u8> = xrf_fs::read(&old).expect("the earlier sheet");
    let error: String = DescriptionSpritePacker::pack_xml_descriptions(&options)
      .expect_err("an earlier sheet is refused")
      .to_string();

    assert!(error.contains("(old.dds)"), "{error}");
    assert_eq!(xrf_fs::read(&old).expect("the earlier sheet"), before);
    assert!(!options.output_path.join("new.dds").exists());

    options.is_forced = true;

    assert_eq!(
      DescriptionSpritePacker::pack_xml_descriptions(&options)
        .expect("forced, it writes over")
        .files,
      2
    );
  }

  #[test]
  fn answers_the_first_failure_in_the_order_described() {
    let files: String = (0..8)
      .map(|index| {
        format!("<file name=\"sheet_{index}\"><texture id=\"red\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" /></file>")
      })
      .collect();
    let options: DescriptionSpriteOptions = DescriptionSpriteOptions {
      is_strict: true,
      ..options_for("first-failure", &files)
    };

    // Only the first two can be read, so six sheets fail on as many workers.
    for index in 0..2 {
      write_sprite(&options.base.join(format!("sheet_{index}/red.dds")), 4, RED);
    }

    assert!(
      DescriptionSpritePacker::pack_xml_descriptions(&options)
        .expect_err("a strict run refuses an unreadable sprite")
        .to_string()
        .contains("sheet_2")
    );
  }

  #[test]
  fn refuses_a_sheet_too_large_before_writing_any() {
    let options: DescriptionSpriteOptions = options_for(
      "too-large",
      "<file name=\"small\"><texture id=\"red\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" /></file>\
       <file name=\"large\"><texture id=\"red\" x=\"4294967000\" y=\"0\" width=\"4\" height=\"4\" /></file>",
    );

    write_sprite(&options.base.join("small/red.dds"), 4, RED);

    assert!(DescriptionSpritePacker::pack_xml_descriptions(&options).is_err());
    assert!(!options.output_path.exists());
  }
}
