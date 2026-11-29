use serde::{Deserialize, Serialize};

/// A section of the graphics panel a frame read answers, named as the panel names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameFrameSection {
  /// The frame times over the seconds asked: count, median, p99 and worst.
  Times,
  /// The render thread's phases, its own work and the GPU's a frame.
  Phases,
  /// What each encode group cost the render thread.
  Groups,
  /// What each pass cost on the GPU, while passes are timed.
  Passes,
  /// The sizes drawn, rendered and resolved at, the antialiasing, DLSS, ray queries, backend and adapter.
  Sizes,
  /// The level's lights, particles, static draws and other drawables against their capacity.
  Counts,
  /// What the renderer holds of the GPU's memory.
  Memory,
  /// What the frame graph made of its latest frame.
  Graph,
}

impl GameFrameSection {
  /// What a frame read answers where it names no sections: every one but the encode groups and the render graph, the
  /// two longest.
  pub const DEFAULT: [Self; 6] = [
    Self::Times,
    Self::Phases,
    Self::Passes,
    Self::Sizes,
    Self::Counts,
    Self::Memory,
  ];
}
