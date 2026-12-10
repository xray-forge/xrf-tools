/// Where a device lets the timer write its stamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StampPlace {
  /// Between passes, in the encoder: a pass costs the gap its stamp ends, so copies and structure builds are timed too.
  BetweenPasses,
  /// Only where a render or compute pass begins and ends, as on Apple's GPUs: the passes recorded straight into an
  /// encoder go untimed.
  PassEnds,
}

impl StampPlace {
  /// Where a device with `features` writes stamps, between passes where it can; `None` where it writes none.
  pub(crate) fn of(features: wgpu::Features) -> Option<Self> {
    if !features.contains(wgpu::Features::TIMESTAMP_QUERY) {
      None
    } else if features.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS) {
      Some(Self::BetweenPasses)
    } else {
      Some(Self::PassEnds)
    }
  }

  /// Stamps an encode group of `passes` passes writes at most, each render pass of merged ones counted once.
  pub(crate) fn count_stamps(self, passes: u32) -> u32 {
    match self {
      Self::BetweenPasses => 1 + passes,
      Self::PassEnds => 2 * passes,
    }
  }
}
