use std::time::Duration;

use serde::Serialize;
use xrf_dds::{DdsEncodeAttempt, DdsRenderer};
use xrf_texture::TextureEncodingFormat;

use crate::encoding::TextureRendererSupport;

/// Size and quality loss of one candidate format, measured against the original texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureEncodingReport {
  pub format: TextureEncodingFormat,
  /// Format name with the SDK's DXT name.
  pub label: String,
  /// File size in bytes, header included.
  pub file_bytes: u64,
  /// Size in GPU memory in bytes: the whole mip chain without the header.
  pub gpu_bytes: u64,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub encode_duration: Duration,
  /// Peak signal-to-noise ratio in decibels, absent when nothing was lost.
  pub psnr: Option<f64>,
  /// Root mean square error per channel, in eight-bit units.
  pub channel_rmse: [f64; 4],
  /// Support of the format across the renderers, as a sentence for a badge.
  pub support_summary: String,
  pub compatibility: Vec<TextureRendererSupport>,
  /// Whether the encode is still held and can be saved; the content store may have released it within its budget.
  pub is_kept: bool,
}

impl TextureEncodingReport {
  /// Creates the report of an encode attempt, marked as kept.
  pub(crate) fn of(attempt: &DdsEncodeAttempt) -> Self {
    Self {
      format: TextureEncodingFormat::of(attempt.candidate),
      label: attempt.candidate.label().to_owned(),
      file_bytes: attempt.file_bytes,
      gpu_bytes: attempt.gpu_bytes,
      encode_duration: attempt.encode_duration,
      psnr: attempt.difference.psnr,
      channel_rmse: attempt.difference.channel_rmse,
      support_summary: attempt.candidate.support_summary(),
      compatibility: DdsRenderer::ALL
        .into_iter()
        .map(|renderer| TextureRendererSupport {
          renderer: renderer.label().to_owned(),
          support: attempt.candidate.support(renderer).into(),
        })
        .collect(),
      is_kept: true,
    }
  }
}
