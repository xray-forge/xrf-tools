/// Amounts of rain one frame draws.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainCounts {
  /// Total number of streaks.
  pub streaks: u32,
  /// Number of leading streaks that fall in the near square, the only ones that ring and splash.
  pub near: u32,
  /// Number of indices in the splash model.
  pub splash_indices: u32,
}
