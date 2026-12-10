use std::path::PathBuf;
use std::time::Instant;

use image::{GenericImage, RgbaImage};
use xrf_dds::DdsFile;
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{HostDestination, HostRelativePath, format_path};
use xrf_texture::ImageFileWriter;

use crate::description::{
  DescriptionSpriteOptions, DescriptionSpriteResult, TextureFileDescriptor, XmlDescriptionCollection,
};
use crate::report::{SpriteListener, SpriteNotice};
use crate::sheet::SpriteSheet;

pub struct DescriptionSpritePacker {}

impl DescriptionSpritePacker {
  /// Packs the sheets the description declares, every one or those `options` names, and answers what was written,
  /// handing whatever it passed over or noticed to the options' listener as it is met.
  pub fn pack_xml_descriptions(options: &DescriptionSpriteOptions) -> XrfResult<DescriptionSpriteResult> {
    let listener: Option<SpriteListener> = options.listener.clone();
    let mut on_notice = |notice: SpriteNotice| {
      if let Some(listener) = &listener {
        listener(&notice);
      }
    };
    let started_at: Instant = Instant::now();
    let description: XmlDescriptionCollection = XmlDescriptionCollection::get_descriptions(options, &mut on_notice)?;
    let mut result: DescriptionSpriteResult = DescriptionSpriteResult::default();

    let selected: Vec<&TextureFileDescriptor> = description.select_files(options)?;

    // Every name and size is checked before the first sheet is written, so a refused one leaves no partial output
    // behind.
    for file in &selected {
      file.to_sprite_paths()?;
      SpriteSheet::measure(file.list_rects())?;
    }

    let packing: xrf_job::JobScope = options.job.enter(
      crate::job_phases::SPRITE_PHASE_PACK_DESCRIPTIONS,
      Some(selected.len() as u64),
    );

    for file in selected {
      packing.advance();
      options.job.set_detail(Some(file.name.clone()));

      result = result.merged(Self::pack_xml_description(options, file, &mut on_notice)?);
    }

    options.job.set_detail(None);

    Ok(DescriptionSpriteResult {
      duration: started_at.elapsed(),
      ..result
    })
  }

  /// Packs one described sheet, answering how many of its sprites were placed and how many could not be read; one none
  /// of whose sprites could be read is passed over, since writing it would blank the sheet already there.
  pub(crate) fn pack_xml_description(
    options: &DescriptionSpriteOptions,
    file: &TextureFileDescriptor,
    on_notice: &mut impl FnMut(SpriteNotice),
  ) -> XrfResult<DescriptionSpriteResult> {
    let relative_path: HostRelativePath = file.to_host_relative_path()?;
    let sprite_paths: Vec<HostRelativePath> = file.to_sprite_paths()?;
    let full_name: PathBuf = options
      .base
      .join(relative_path.with_extension(XrayExtension::Dds.as_str()));

    let mut result: RgbaImage = SpriteSheet::create(file.list_rects())?;
    let mut placed: u32 = 0;
    let mut skipped: u32 = 0;

    for (texture, texture_relative_path) in file.sprites.iter().zip(&sprite_paths) {
      let texture_path: PathBuf = options.base.join(texture_relative_path);

      match DdsFile::read_from_path(&texture_path).and_then(|dds| dds.decode_rgba(0)) {
        Ok(texture_dds) => {
          XrfError::ensure_equal(texture_dds.width(), texture.w, "DDS texture width")?;
          XrfError::ensure_equal(texture_dds.height(), texture.h, "DDS texture height")?;

          result.copy_from(&texture_dds, texture.x, texture.y).map_invalid_err()?;

          placed += 1;
        }
        Err(error) => {
          if options.is_strict {
            return Err(XrfError::invalid(format!(
              "Failed to read texture dds {} for {} ({}): {}",
              texture.id,
              file.name,
              format_path(&full_name),
              error
            )));
          }

          on_notice(SpriteNotice::SpriteUnreadable {
            id: texture.id.clone(),
            file: file.name.clone(),
            sheet: full_name.clone(),
            reason: error.to_string(),
          });

          skipped += 1;
        }
      }
    }

    if placed == 0 {
      on_notice(SpriteNotice::SheetWithoutSprites {
        name: file.name.clone(),
      });

      return Ok(DescriptionSpriteResult::skipped(skipped));
    }

    let (width, height): (u32, u32) = result.dimensions();
    let sheets: HostDestination = HostDestination::new(&options.output_path, options.link_policy);

    sheets.create_root()?;

    let destination: PathBuf = sheets.prepare_file(&relative_path.with_extension(XrayExtension::Dds.as_str()))?;

    if let Some(replaced) =
      ImageFileWriter::compare_replaced_dds(&destination, width, height, ImageFileWriter::UI_MIPMAP_LEVELS)
    {
      on_notice(SpriteNotice::SheetReshaped {
        path: destination.clone(),
        width,
        height,
        mipmap_levels: ImageFileWriter::UI_MIPMAP_LEVELS,
        replaced,
      });
    }

    ImageFileWriter::write_dds(
      &destination,
      &result,
      options.dds_compression_format,
      ImageFileWriter::UI_MIPMAPS,
    )?;

    Ok(DescriptionSpriteResult::written(placed, skipped))
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use image::{Rgba, RgbaImage};
  use xrf_dds::{DdsFile, DdsMipmaps, ImageFormat};
  use xrf_testing::GeneratedResources;
  use xrf_texture::ImageFileWriter;

  use super::DescriptionSpritePacker;
  use crate::description::{DescriptionSpriteOptions, DescriptionSpriteResult};
  use crate::report::{SpriteNotice, SpriteNoticeRecorder};

  const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
  const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

  fn write_sprite(path: &Path, side: u32, colour: Rgba<u8>) {
    fs::create_dir_all(path.parent().expect("a sheet folder")).expect("sheet folder");
    ImageFileWriter::write_dds(
      path,
      &RgbaImage::from_pixel(side, side, colour),
      ImageFormat::BC3RgbaUnorm,
      DdsMipmaps::Disabled,
    )
    .expect("sprite");
  }

  /// A run over `files`, the content of a description, reading sprites under `base` and writing sheets under `out`.
  fn options_for(name: &str, files: &str) -> DescriptionSpriteOptions {
    let root: PathBuf = GeneratedResources::create_dir(&format!("description-pack/{name}")).expect("test root");

    fs::write(root.join("description.xml"), format!("<w>{files}</w>")).expect("description");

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

    let before: Vec<u8> = fs::read(&sheet).expect("the sheet");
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
    assert_eq!(fs::read(&sheet).expect("the sheet"), before);
    assert!(matches!(
      recorder.list_notices().as_slice(),
      [SpriteNotice::SpriteUnreadable { .. }, SpriteNotice::SheetWithoutSprites { name }] if name == "sheet"
    ));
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
