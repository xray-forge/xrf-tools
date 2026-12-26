/// Places where a device lets the timer write its stamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StampPlace {
  /// In the encoder between passes, so copies and acceleration structure builds are timed too.
  BetweenPasses,
  /// Only at the ends of render and compute passes, as on Apple's GPUs; encoder passes go untimed.
  PassEnds,
}

impl StampPlace {
  /// Returns the place a device with `features` supports, preferring [`Self::BetweenPasses`], or `None` without
  /// timestamps.
  pub(crate) fn of(features: wgpu::Features) -> Option<Self> {
    if !features.contains(wgpu::Features::TIMESTAMP_QUERY) {
      None
    } else if features.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
      Some(Self::BetweenPasses)
    } else {
      Some(Self::PassEnds)
    }
  }

  /// Returns the most stamps an encode group of `passes` timed passes writes, a merged render pass counting as one.
  pub(crate) fn count_stamps(self, passes: u32) -> u32 {
    match self {
      Self::BetweenPasses => 1 + passes,
      Self::PassEnds => 2 * passes,
    }
  }
}
