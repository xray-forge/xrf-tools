use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;

/// Stage of the reflection denoiser, a fragment entry point of `frame/reflections.wgsl`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReflectionStage {
  Reproject,
  Average,
  Prefilter,
  Resolve,
  Upscale,
  Guide,
}

impl ReflectionStage {
  /// Returns the stage's entry point.
  pub(crate) const fn get_entry(self) -> &'static str {
    match self {
      Self::Reproject => "fs_reproject",
      Self::Average => "fs_average",
      Self::Prefilter => "fs_prefilter",
      Self::Resolve => "fs_resolve",
      Self::Upscale => "fs_upscale",
      Self::Guide => "fs_guide",
    }
  }

  /// Returns the tile mask the stage is tested against, at the size of its targets.
  pub(crate) const fn get_mask(self) -> DenoiserTileMask {
    match self {
      Self::Reproject | Self::Prefilter | Self::Resolve | Self::Guide => DenoiserTileMask::Traced,
      Self::Average => DenoiserTileMask::Average,
      Self::Upscale => DenoiserTileMask::Frame,
    }
  }
}
