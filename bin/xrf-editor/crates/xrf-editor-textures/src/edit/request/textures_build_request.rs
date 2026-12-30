use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xray_texture_build::{BuildThmTextureNormalMap, BuildThmTextureRecipe};
use xray_thm::ThmFile;
use xrf_editor_core::TauriResult;
use xrf_editor_core::jobs::JobResource;
use xrf_fs::format_path;
use xrf_image::ImageFileReader;
use xrf_texture::TextureEncodingQuality;

use crate::describe::TextureFiles;
use crate::edit::TextureDescriptorForm;

/// Request to rebuild a texture from an image.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesBuildRequest {
  /// Path of the `.dds` to write, beside the descriptor.
  pub destination: String,
  /// Path of the image to encode. A bump descriptor reads the height from its colour and the gloss from its alpha.
  pub source: String,
  /// Descriptor that configures the build, with the editor's unsaved edits.
  pub descriptor: TextureDescriptorForm,
  /// Path of the external normal map a bump descriptor names, with its own `.thm` beside it; absent for any other
  /// descriptor.
  pub normal_map: Option<String>,
  pub quality: TextureEncodingQuality,
}

impl TexturesBuildRequest {
  /// Returns the files this build writes, as write claims, including a bump descriptor's companion.
  ///
  /// A descriptor the build refuses claims only the texture.
  pub(crate) fn to_resources(&self) -> Vec<JobResource> {
    let destination: PathBuf = self.to_destination();

    BuildThmTextureRecipe::of(&self.descriptor.to_descriptor(Some(ThmFile::new_texture())))
      .map_or_else(
        |_| vec![destination.clone()],
        |described| described.recipe.get_written_paths(&destination),
      )
      .iter()
      .map(JobResource::file)
      .collect()
  }

  /// Returns the path of the `.dds` this build writes.
  pub(crate) fn to_destination(&self) -> PathBuf {
    PathBuf::from(&self.destination)
  }

  /// Reads the external normal map and its descriptor, if the request names one.
  ///
  /// # Errors
  ///
  /// Returns an error when the map or its descriptor cannot be read.
  pub(crate) fn to_normal_map(&self) -> TauriResult<Option<BuildThmTextureNormalMap>> {
    let Some(path) = &self.normal_map else {
      return Ok(None);
    };
    let files: TextureFiles = TextureFiles::of(Path::new(path));

    Ok(Some(BuildThmTextureNormalMap {
      descriptor: ThmFile::read_from_path(&files.descriptor).map_err(|error| {
        format!(
          "Cannot read the descriptor of normal map {}: {error}",
          format_path(&files.descriptor)
        )
      })?,
      image: ImageFileReader::read_rgba(&files.texture)?,
    }))
  }
}
