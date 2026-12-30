use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_dds::DdsMipFilter;
use xrf_editor_core::TauriResult;
use xrf_editor_core::jobs::JobResource;
use xrf_image::ImageFileReader;
use xrf_job::JobHandle;
use xrf_texture::{GenerateBumpFormat, GenerateBumpOptions, GenerateBumpProcessor, TextureEncodingQuality};

use crate::edit::request::TextureBumpGloss;

/// Request to generate a bump pair from a height map.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesMakeBumpRequest {
  /// Path of the texture the pair belongs to, without the `_bump` suffix or an extension.
  pub destination: String,
  /// Path of the height map, averaged across its colour channels.
  pub height: String,
  pub gloss: TextureBumpGloss,
  /// Path of a normal map of the same size, used instead of deriving normals from the height.
  pub normal_map: Option<String>,
  /// Descriptor's `bump_virtual_height`; the SDK's default when absent.
  pub virtual_height: Option<f32>,
  /// SDK name of the mip filter kernel; a box filter when absent.
  pub mip_filter: Option<String>,
  /// Format of both halves. The error plane is measured against it.
  pub format: GenerateBumpFormat,
  pub quality: TextureEncodingQuality,
}

impl TexturesMakeBumpRequest {
  /// Returns the mip filter kernel, a box when none is named.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is not one of the fourteen kernels.
  pub(crate) fn to_mip_filter(&self) -> TauriResult<DdsMipFilter> {
    match self.mip_filter.as_deref() {
      None => Ok(DdsMipFilter::Box),
      Some(label) => DdsMipFilter::from_label(label).ok_or_else(|| format!("Unexpected mip filter '{label}'")),
    }
  }

  /// Returns the path of the `_bump` file of the destination texture.
  pub(crate) fn to_bump(&self) -> PathBuf {
    GenerateBumpProcessor::bump_of(Path::new(&self.destination))
  }

  /// Returns both files of the pair as write claims, without reading any image.
  pub(crate) fn to_resources(&self) -> Vec<JobResource> {
    GenerateBumpProcessor::pair_paths(&self.to_bump())
      .iter()
      .map(JobResource::file)
      .collect()
  }

  /// Reads the images of the request and builds the options of the generation `job` runs.
  ///
  /// # Errors
  ///
  /// Returns an error when an image cannot be read, or [`TextureBumpGloss::to_gloss`] refuses the gloss.
  pub(crate) fn to_options(&self, job: JobHandle, mip_filter: DdsMipFilter) -> TauriResult<GenerateBumpOptions> {
    Ok(GenerateBumpOptions {
      job,
      bump: self.to_bump(),
      height: ImageFileReader::read_rgba(&self.height)?,
      gloss: self.gloss.to_gloss()?,
      normal_map: match &self.normal_map {
        Some(path) => Some(ImageFileReader::read_rgba(path)?),
        None => None,
      },
      virtual_height: self
        .virtual_height
        .unwrap_or(GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT),
      mip_filter,
      format: self.format,
      quality: self.quality.to_quality(),
    })
  }
}
