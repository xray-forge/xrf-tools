/// Stages of the upscale pass, one per pipeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UpscaleStage {
  /// EASU's upscale of a frame smaller than the viewport.
  Easu,
  /// RCAS's sharpening of an upscaled frame.
  Rcas,
  /// Area-averaged downscale of a frame larger than the viewport.
  Downsample,
}

impl UpscaleStage {
  pub(crate) const ALL: [Self; 3] = [Self::Easu, Self::Rcas, Self::Downsample];
  pub(crate) const COUNT: usize = Self::ALL.len();

  /// Returns the stage's index, which is also its pipeline's.
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the stage's pass name in the frame graph.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Easu => "upscale",
      Self::Rcas => "sharpen",
      Self::Downsample => "downsample",
    }
  }

  /// Returns the stage's fragment entry point in `frame/upscale.wgsl`.
  pub(crate) const fn get_entry(self) -> &'static str {
    match self {
      Self::Easu => "fs_easu",
      Self::Rcas => "fs_rcas",
      Self::Downsample => "fs_downsample",
    }
  }
}
