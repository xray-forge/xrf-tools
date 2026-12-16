use serde::{Deserialize, Serialize};

/// Graphics panel section a frame read answers, named as the panel names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GameFrameSection {
  /// Frame times over the requested seconds: count, median, p99 and worst.
  Times,
  /// Render thread phases, its own work and GPU work per frame.
  Phases,
  /// Render thread cost per encode group.
  Groups,
  /// GPU cost per pass, while passes are timed.
  Passes,
  /// Draw, render and resolve sizes, antialiasing, DLSS, ray queries, backend and adapter.
  Sizes,
  /// Level lights, particles, static draws and other drawables against capacity.
  Counts,
  /// GPU memory held by the renderer.
  Memory,
  /// Frame graph of the latest frame.
  Graph,
  /// Present intervals over the requested seconds, oldest first, as `times` sums them.
  Intervals,
}

impl GameFrameSection {
  /// Sections read when none are named: all but the three longest, encode groups, render graph and frame intervals.
  pub(crate) const DEFAULT: [Self; 6] = [
    Self::Times,
    Self::Phases,
    Self::Passes,
    Self::Sizes,
    Self::Counts,
    Self::Memory,
  ];
}
