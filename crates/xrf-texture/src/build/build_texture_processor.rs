use std::path::PathBuf;

use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, Quality};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_job::JobHandle;

use crate::build::build_texture_options::BuildTextureOptions;
use crate::build::build_texture_result::BuildTextureResult;
use crate::build::recipe::build_texture_bump_pair::BuildTextureBumpPair;
use crate::build::recipe::build_texture_layout::BuildTextureLayout;
use crate::build::recipe::build_texture_recipe::BuildTextureRecipe;
use crate::build::recipe::build_texture_settings::BuildTextureSettings;
use crate::bump::{GenerateBumpGloss, GenerateBumpOptions, GenerateBumpProcessor, GenerateBumpResult};
use crate::output::TextureFileWriter;

/// Builder of a texture, or a bump pair, from a source image and a recipe.
///
/// The recipe decides everything. Nothing is taken from the file being replaced.
pub struct BuildTextureProcessor {}

impl BuildTextureProcessor {
  /// Builds the recipe and passes each output file to `writer`: the texture, or a bump pair.
  ///
  /// [`crate::TextureDiskWriter`] puts them at their paths once it is published.
  ///
  /// # Errors
  ///
  /// Returns an error when the source does not fit the recipe's layout and mips, a normal map is given for a single
  /// texture or differs in size from the source, or `writer` refuses a file.
  pub fn build_into(options: BuildTextureOptions, writer: &mut dyn TextureFileWriter) -> XrfResult<BuildTextureResult> {
    let BuildTextureOptions {
      destination,
      source,
      recipe,
      normal_map,
      quality,
    } = options;

    match recipe {
      BuildTextureRecipe::Texture(settings) => {
        if normal_map.is_some() {
          return Err(XrfError::invalid(
            "Only a bump pair takes a normal map, and this build was given one for a single texture",
          ));
        }

        Self::build_texture(destination, source, &settings, quality, writer)
      }
      BuildTextureRecipe::BumpPair(pair) => {
        let (width, height): (u32, u32) = source.dimensions();
        let generated: GenerateBumpResult = GenerateBumpProcessor::generate_into(
          &GenerateBumpOptions {
            job: JobHandle::inert(),
            bump: BuildTextureBumpPair::bump_of(&destination),
            height: source,
            gloss: GenerateBumpGloss::HeightAlpha,
            normal_map,
            virtual_height: pair.virtual_height,
            mip_filter: pair.mip_filter,
            format: pair.format,
            quality,
          },
          writer,
        )?;

        Ok(BuildTextureResult {
          destination: generated.bump.clone(),
          width,
          height,
          mipmap_levels: generated.mipmap_levels,
          bump: Some(generated),
        })
      }
    }
  }

  /// Builds one texture as `settings` say.
  ///
  /// # Errors
  ///
  /// Returns an error when the source does not fit the layout and mips, or `writer` refuses the file.
  fn build_texture(
    destination: PathBuf,
    source: RgbaImage,
    settings: &BuildTextureSettings,
    quality: Quality,
    writer: &mut dyn TextureFileWriter,
  ) -> XrfResult<BuildTextureResult> {
    let (width, height): (u32, u32) = source.dimensions();
    let faces: Vec<DdsMipChain> = settings
      .layout
      .split(source)?
      .into_iter()
      .map(|face| settings.mipmaps.build(face))
      .collect::<XrfResult<_>>()?;
    let mipmap_levels: u32 = u32::try_from(faces[0].levels().len())
      .map_err(|_| XrfError::invalid("Built texture has more levels than the format can carry"))?;
    let encoding: DdsEncoding = settings.get_encoding(quality);
    let encoded: DdsFile = match settings.layout {
      BuildTextureLayout::CubeStrip => encoding.encode_cube(&faces)?,
      BuildTextureLayout::Planar => encoding.encode(&faces[0])?,
    };

    writer.write(&destination, &encoded)?;

    Ok(BuildTextureResult {
      destination,
      width,
      height,
      mipmap_levels,
      bump: None,
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_dds::{D3DFormat, DdsFile, DdsFormat, DdsMetadata, DdsMipFilter, DxgiFormat, ImageFormat, Quality};
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};

  use super::BuildTextureProcessor;
  use crate::build::build_texture_options::BuildTextureOptions;
  use crate::build::build_texture_result::BuildTextureResult;
  use crate::build::recipe::build_texture_bump_pair::BuildTextureBumpPair;
  use crate::build::recipe::build_texture_fade::BuildTextureFade;
  use crate::build::recipe::build_texture_layout::BuildTextureLayout;
  use crate::build::recipe::build_texture_mipmaps::BuildTextureMipmaps;
  use crate::build::recipe::build_texture_recipe::BuildTextureRecipe;
  use crate::build::recipe::build_texture_settings::BuildTextureSettings;
  use crate::bump::{GenerateBumpFormat, GenerateBumpOptions};
  use crate::output::TextureFileWriter;

  /// Writer that keeps what each file is.
  #[derive(Default)]
  struct RecordingWriter {
    written: Vec<(PathBuf, DdsMetadata)>,
  }

  impl TextureFileWriter for RecordingWriter {
    fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult {
      self.written.push((path.to_path_buf(), file.metadata()));

      Ok(())
    }
  }

  fn options(recipe: BuildTextureRecipe, width: u32, height: u32) -> BuildTextureOptions {
    BuildTextureOptions {
      destination: PathBuf::from("stone.dds"),
      source: RgbaImage::from_pixel(width, height, Rgba([128, 128, 128, 0x40])),
      recipe,
      normal_map: None,
      quality: Quality::Fast,
    }
  }

  fn texture(layout: BuildTextureLayout) -> BuildTextureRecipe {
    BuildTextureRecipe::Texture(BuildTextureSettings {
      layout,
      format: ImageFormat::BC3RgbaUnorm,
      is_cut_out: false,
      mipmaps: BuildTextureMipmaps::Filtered {
        filter: DdsMipFilter::Box,
        fade: BuildTextureFade::NONE,
      },
    })
  }

  fn normals(size: u32) -> RgbaImage {
    RgbaImage::from_pixel(size, size, Rgba([128, 128, 255, 255]))
  }

  #[test]
  fn builds_one_texture_in_the_format_and_chain_of_its_settings() -> XrfResult {
    let mut writer: RecordingWriter = RecordingWriter::default();
    let built: BuildTextureResult =
      BuildTextureProcessor::build_into(options(texture(BuildTextureLayout::Planar), 16, 16), &mut writer)?;
    let [(path, metadata)] = writer.written.as_slice() else {
      panic!("one file, got {:?}", writer.written);
    };

    assert_eq!((built.width, built.height, built.mipmap_levels), (16, 16, 5));
    assert_eq!((path, &built.bump), (&built.destination, &None));
    assert_eq!(metadata.mipmap_levels, 5);
    assert_eq!(metadata.format, DdsFormat::D3d(D3DFormat::DXT5));

    Ok(())
  }

  #[test]
  fn builds_a_cube_and_reports_the_strip_it_came_from() -> XrfResult {
    let mut writer: RecordingWriter = RecordingWriter::default();
    let built: BuildTextureResult =
      BuildTextureProcessor::build_into(options(texture(BuildTextureLayout::CubeStrip), 48, 8), &mut writer)?;
    let metadata: &DdsMetadata = &writer.written[0].1;

    assert_eq!((built.width, built.height), (48, 8));
    assert!(metadata.is_cubemap);
    assert_eq!((metadata.width, metadata.height), (8, 8));

    Ok(())
  }

  #[test]
  fn builds_a_bump_pair_in_its_own_format_with_the_given_normals() -> XrfResult {
    let mut writer: RecordingWriter = RecordingWriter::default();
    let mut pair: BuildTextureOptions = options(
      BuildTextureRecipe::BumpPair(BuildTextureBumpPair {
        virtual_height: GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT,
        mip_filter: DdsMipFilter::Box,
        format: GenerateBumpFormat::Bc7,
      }),
      16,
      16,
    );

    pair.normal_map = Some(normals(16));

    let built: BuildTextureResult = BuildTextureProcessor::build_into(pair, &mut writer)?;

    assert!(built.bump.is_some());
    assert_eq!(
      writer
        .written
        .iter()
        .map(|(path, metadata)| (path.to_str().expect("a plain path"), metadata.format))
        .collect::<Vec<_>>(),
      ["stone.dds", "stone#.dds"].map(|path| (path, DdsFormat::Dxgi(DxgiFormat::BC7_UNorm)))
    );

    Ok(())
  }

  #[test]
  fn refuses_normals_for_a_single_texture() {
    let mut writer: RecordingWriter = RecordingWriter::default();
    let mut single: BuildTextureOptions = options(texture(BuildTextureLayout::Planar), 16, 16);

    single.normal_map = Some(normals(16));

    assert!(BuildTextureProcessor::build_into(single, &mut writer).is_err());
    assert!(writer.written.is_empty());
  }
}
