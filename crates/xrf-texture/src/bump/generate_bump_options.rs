use std::path::PathBuf;

use xray_thm::ThmBumpChunk;
use xrf_dds::{DdsMipFilter, Quality};
use xrf_image::RgbaImage;
use xrf_job::JobHandle;

use crate::bump::generate_bump_format::GenerateBumpFormat;
use crate::bump::generate_bump_gloss::GenerateBumpGloss;

/// Inputs of a bump pair.
///
/// The SDK reads one source, with the height in its colour and the gloss in its alpha
/// ([`GenerateBumpGloss::HeightAlpha`]). A constant or a separate mask serves a source without gloss.
pub struct GenerateBumpOptions {
  /// Receiver of progress and source of cancellation, or [`JobHandle::inert`] when nobody watches.
  pub job: JobHandle,
  /// Path of the bump without an extension, written as `<bump>.dds` and `<bump>#.dds`.
  ///
  /// [`crate::GenerateBumpProcessor::bump_of`] gives a texture's own bump.
  pub bump: PathBuf,
  /// Relief of the surface.
  ///
  /// Normals read the average of its colour channels, as `AverageRGBToAlpha` stores it. The stored height reads its red
  /// channel, as `DXTCompressBump` does.
  pub height: RgbaImage,
  pub gloss: GenerateBumpGloss,
  /// Normals that replace the derived ones, for a descriptor naming an external normal map; the same size as the
  /// height, as in the SDK.
  pub normal_map: Option<RgbaImage>,
  /// `bump_virtual_height` of the descriptor, which nothing reads at runtime.
  pub virtual_height: f32,
  /// Kernel both halves are reduced with; the SDK always uses a box, `STextureParams`'s default.
  pub mip_filter: DdsMipFilter,
  /// Format of both halves; the SDK always writes [`GenerateBumpFormat::Bc3`], and a descriptor cannot name another.
  pub format: GenerateBumpFormat,
  pub quality: Quality,
}

impl GenerateBumpOptions {
  /// Virtual height of a new SDK descriptor, and the divisor of the height rescale.
  pub const DEFAULT_VIRTUAL_HEIGHT: f32 = ThmBumpChunk::DEFAULT_VIRTUAL_HEIGHT;

  /// Constant gloss above the warning threshold, for a surface without a mask.
  pub const DEFAULT_GLOSS: f32 = 0.5;
}
