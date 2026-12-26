/// Compile steps that can be turned off one at a time, to bisect a difference in a capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphCompileOptions {
  /// Whether passes whose effects nothing reads are dropped.
  pub is_culling: bool,
  /// Whether transients whose lifetimes do not overlap share one texture or buffer.
  pub is_pooling: bool,
  /// Whether consecutive raster passes into the same attachments share one render pass.
  pub is_merging: bool,
  /// Whether each encode group gets its own encoder rather than one for the whole frame.
  pub is_grouping: bool,
}

impl Default for GraphCompileOptions {
  fn default() -> Self {
    Self {
      is_culling: true,
      is_pooling: true,
      is_merging: true,
      is_grouping: true,
    }
  }
}

impl GraphCompileOptions {
  /// Creates options with every step off: all declared passes run unmerged, with separate transients, in one encoder.
  pub fn serial() -> Self {
    Self {
      is_culling: false,
      is_pooling: false,
      is_merging: false,
      is_grouping: false,
    }
  }
}
