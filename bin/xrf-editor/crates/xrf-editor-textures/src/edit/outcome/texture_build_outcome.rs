use serde::Serialize;
use xray_texture_build::{BuildThmTextureOptions, BuildThmTextureProcessor, BuildThmTextureResult};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_fs::format_portable_path;
use xrf_job::{JobHandle, JobOutcome};
use xrf_texture::GenerateBumpResult;

use crate::edit::{TextureBuildOmissionReport, TextureStagedWriter};

/// Result of a texture rebuild.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureBuildOutcome {
  /// Whether the texture was written, or the run was cancelled before it started.
  pub outcome: JobOutcome,
  pub destination: String,
  /// Path of the `#` half with compression error and height; present only for a bump descriptor.
  pub companion: Option<String>,
  /// Mean gloss of the pair, in `0..=1`; present only for a bump descriptor.
  pub gloss_power: Option<f32>,
  /// Whether the gloss is too low for a visible specular response.
  pub is_gloss_too_dark: bool,
  /// Source width; the descriptor's own size is updated from it.
  pub width: u32,
  pub height: u32,
  /// Mip levels written, counting the base.
  pub mipmap_levels: u32,
  /// Descriptor settings the build did not apply.
  pub omissions: Vec<TextureBuildOmissionReport>,
}

impl TextureBuildOutcome {
  /// Builds the texture and publishes it through `assets`, a bump pair as one write, unless `job` is cancelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture cannot be encoded, staged or published.
  pub(crate) fn build(job: &JobHandle, options: BuildThmTextureOptions, assets: &AssetMountState) -> TauriResult<Self> {
    // Checked before the encode: the build stages what it encodes, so a later check would report a stop for a run
    // already publishing.
    if job.is_cancelled() {
      return Ok(Self {
        outcome: JobOutcome::Cancelled,
        destination: format_portable_path(&options.destination),
        companion: None,
        gloss_power: None,
        is_gloss_too_dark: false,
        width: 0,
        height: 0,
        mipmap_levels: 0,
        omissions: Vec::new(),
      });
    }

    let mut writer: TextureStagedWriter = TextureStagedWriter::default();
    let BuildThmTextureResult {
      texture: built,
      omissions,
    } = BuildThmTextureProcessor::build_into(options, &mut writer)?;

    writer.publish(assets)?;

    log::info!(
      "Built texture {}x{} with {} levels, {} recipe fields left out",
      built.width,
      built.height,
      built.mipmap_levels,
      omissions.len()
    );

    Ok(Self {
      outcome: JobOutcome::Completed,
      destination: format_portable_path(&built.destination),
      companion: built.bump.as_ref().map(|pair| format_portable_path(&pair.companion)),
      gloss_power: built.bump.as_ref().map(|pair| pair.gloss_power),
      is_gloss_too_dark: built.bump.as_ref().is_some_and(GenerateBumpResult::is_gloss_too_dark),
      width: built.width,
      height: built.height,
      mipmap_levels: built.mipmap_levels,
      omissions: omissions
        .iter()
        .map(|omission| TextureBuildOmissionReport {
          field: omission.field().to_owned(),
          reason: omission.reason().to_owned(),
        })
        .collect(),
    })
  }
}
