use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::build::{BuildTextureOptions, BuildTextureProcessor, BuildTextureRecipe, BuildTextureResult};
use crate::descriptor::build_thm_texture_normal_map::BuildThmTextureNormalMap;
use crate::descriptor::build_thm_texture_options::BuildThmTextureOptions;
use crate::descriptor::build_thm_texture_recipe::BuildThmTextureRecipe;
use crate::descriptor::build_thm_texture_result::BuildThmTextureResult;
use crate::output::TextureFileWriter;

/// Builder of a texture from a source image, as its descriptor says.
///
/// The descriptor decides the layout, the format, the mip chain and the meaning of the source's alpha. Nothing is taken
/// from the file being replaced.
pub struct BuildThmTextureProcessor {}

impl BuildThmTextureProcessor {
  /// Builds the texture and passes each output file to `writer`: the texture, or a bump pair.
  ///
  /// The result lists the descriptor's fields that were not applied, as [`crate::BuildThmTextureOmission`].
  ///
  /// # Errors
  ///
  /// Returns an error when [`BuildThmTextureRecipe::of`] refuses the descriptor, the normal map is missing, unexpected
  /// or refused, or [`BuildTextureProcessor::build_into`] fails.
  pub fn build_into(
    options: BuildThmTextureOptions,
    writer: &mut dyn TextureFileWriter,
  ) -> XrfResult<BuildThmTextureResult> {
    let BuildThmTextureRecipe {
      recipe,
      normal_map_name,
      omissions,
    } = BuildThmTextureRecipe::of(&options.descriptor)?;
    let normal_map: Option<RgbaImage> = Self::resolve_normal_map(
      &recipe,
      normal_map_name.as_deref(),
      options.normal_map,
      options.source.dimensions(),
    )?;
    let texture: BuildTextureResult = BuildTextureProcessor::build_into(
      BuildTextureOptions {
        destination: options.destination,
        source: options.source,
        recipe,
        normal_map,
        quality: options.quality,
      },
      writer,
    )?;

    Ok(BuildThmTextureResult { texture, omissions })
  }

  /// Returns the pixels of the external normal map for a source of `size`.
  ///
  /// The map must be given exactly when the descriptor names one.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is named and not given, given and not named, or refused by
  /// [`BuildThmTextureNormalMap::accept`].
  fn resolve_normal_map(
    recipe: &BuildTextureRecipe,
    name: Option<&str>,
    normal_map: Option<BuildThmTextureNormalMap>,
    size: (u32, u32),
  ) -> XrfResult<Option<RgbaImage>> {
    match (name, normal_map) {
      (Some(name), Some(normal_map)) => normal_map.accept(name, size).map(Some),
      (Some(name), None) => Err(XrfError::invalid(format!(
        "The bump descriptor names the external normal map '{name}', which this build was not given"
      ))),
      (None, Some(_)) => Err(XrfError::invalid(match recipe {
        BuildTextureRecipe::BumpPair(_) => {
          "This build was given an external normal map the bump descriptor does not name"
        }
        BuildTextureRecipe::Texture(_) => {
          "Only a bump descriptor takes an external normal map, and this build was given one for another"
        }
      })),
      (None, None) => Ok(None),
    }
  }
}
